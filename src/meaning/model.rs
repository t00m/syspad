//! Runs the language model multilingual-e5-small (MIT licence, by intfloat) on this computer.
//! It turns a text into numbers, so that texts with a similar meaning get similar numbers.

use std::collections::HashMap;
use std::ops::Range;
use std::path::Path;

use super::words::{self, field, number, Field, Pieces};

/// Numbers per text.
pub const SIZE: usize = 384;
const LAYERS: usize = 12;
const HEADS: usize = 12;
const HEAD: usize = SIZE / HEADS;
const INNER: usize = 1536;
/// Most pieces of a text the model reads.
const LENGTH: usize = 512;

/// A table of weights with the constants added to its result.
struct Dense {
    from: usize,
    to: usize,
    weights: Vec<f32>,
    bias: Vec<f32>,
}

struct Norm {
    weight: Vec<f32>,
    bias: Vec<f32>,
}

struct Layer {
    query: Dense,
    key: Dense,
    value: Dense,
    output: Dense,
    output_norm: Norm,
    wide: Dense,
    narrow: Dense,
    narrow_norm: Norm,
}

/// One row of bytes per word piece, or per place in the text.
struct Rows {
    bytes: Vec<u8>,
    scale: f32,
    zero: f32,
}

impl Rows {
    fn add(&self, row: usize, to: &mut [f32]) {
        let bytes = self.bytes.as_chunks::<SIZE>().0.get(row).map_or(&[][..], |r| r);
        for (to, b) in to.iter_mut().zip(bytes) {
            *to += (f32::from(*b) - self.zero) * self.scale;
        }
    }
}

pub struct Model {
    pieces: Pieces,
    words: Rows,
    places: Rows,
    kinds: Rows,
    norm: Norm,
    layers: Vec<Layer>,
}

/// A table in the file.
#[derive(Default)]
struct Tensor<'a> {
    raw: &'a [u8],
    floats: Vec<f32>,
    ints: Vec<u64>,
}

fn floats(bytes: &[u8]) -> Vec<f32> {
    bytes.as_chunks().0.iter().map(|b| f32::from_le_bytes(*b)).collect()
}

fn tensor(mut data: &[u8]) -> Option<(String, Tensor<'_>)> {
    let (mut name, mut t) = (String::new(), Tensor::default());
    while !data.is_empty() {
        match field(&mut data)? {
            (4, Field::Bytes(b)) => t.floats.extend(floats(b)),
            (4, Field::Float(f)) => t.floats.push(f),
            (5, Field::Bytes(mut b)) => {
                while !b.is_empty() {
                    t.ints.push(number(&mut b)?);
                }
            }
            (5, Field::Number(n)) => t.ints.push(n),
            (8, Field::Bytes(b)) => name = String::from_utf8(b.to_vec()).ok()?,
            (9, Field::Bytes(b)) => t.raw = b,
            _ => {}
        }
    }
    Some((name, t))
}

/// The fields with this number of a protobuf message.
fn all(mut data: &[u8], wanted: u64) -> Option<Vec<&[u8]>> {
    let mut found = Vec::new();
    while !data.is_empty() {
        if let (n, Field::Bytes(b)) = field(&mut data)?
            && n == wanted
        {
            found.push(b);
        }
    }
    Some(found)
}

struct File<'a> {
    tables: HashMap<String, Tensor<'a>>,
    /// Names of the big tables, in the order the model uses them.
    order: std::vec::IntoIter<String>,
}

impl File<'_> {
    fn floats(&self, name: &str, size: usize) -> Option<Vec<f32>> {
        let t = self.tables.get(name)?;
        let all = if t.raw.is_empty() { t.floats.clone() } else { floats(t.raw) };
        (all.len() == size).then_some(all)
    }

    fn rows(&self, name: &str) -> Option<Rows> {
        let bytes = self.tables.get(&format!("{name}_quantized"))?.raw.to_vec();
        let scale = self.floats(&format!("{name}_scale"), 1)?[0];
        let zero = *self.tables.get(&format!("{name}_zero_point"))?.ints.first()? as f32;
        (!bytes.is_empty() && bytes.len().is_multiple_of(SIZE)).then_some(Rows { bytes, scale, zero })
    }

    fn norm(&self, name: &str) -> Option<Norm> {
        Some(Norm { weight: self.floats(&format!("{name}.weight"), SIZE)?, bias: self.floats(&format!("{name}.bias"), SIZE)? })
    }

    /// The next big table. Each of its columns has its own scale.
    fn dense(&mut self, name: &str, from: usize, to: usize) -> Option<Dense> {
        let table = self.order.next()?;
        let raw = self.tables.get(&table)?.raw;
        let scale = self.floats(&table.replace("_quantized", "_scale"), to)?;
        if raw.len() != from * to {
            return None;
        }
        let weights = raw.iter().zip(scale.iter().cycle()).map(|(b, s)| f32::from(b.cast_signed()) * s).collect();
        Some(Dense { from, to, weights, bias: self.floats(&format!("{name}.bias"), to)? })
    }

    fn layer(&mut self, n: usize) -> Option<Layer> {
        let name = |part: &str| format!("encoder.layer.{n}.{part}");
        Some(Layer {
            query: self.dense(&name("attention.self.query"), SIZE, SIZE)?,
            key: self.dense(&name("attention.self.key"), SIZE, SIZE)?,
            value: self.dense(&name("attention.self.value"), SIZE, SIZE)?,
            output: self.dense(&name("attention.output.dense"), SIZE, SIZE)?,
            output_norm: self.norm(&name("attention.output.LayerNorm"))?,
            wide: self.dense(&name("intermediate.dense"), SIZE, INNER)?,
            narrow: self.dense(&name("output.dense"), INNER, SIZE)?,
            narrow_norm: self.norm(&name("output.LayerNorm"))?,
        })
    }
}

/// A table inside a slice: where it starts, and the steps to its next row and its next column.
struct Part<'a>(&'a [f32], usize, usize);

/// The bytes a table of this shape reaches.
fn reach(rows: usize, columns: usize, row: usize, column: usize) -> Range<usize> {
    0..(rows.saturating_sub(1) * row + columns.saturating_sub(1) * column + 1)
}

/// `to` = `scale` * `a` * `b`, where `a` has `m` rows and `k` columns, and `b` has `k` rows and `n` columns.
fn multiply((m, k, n): (usize, usize, usize), scale: f32, a: Part, b: Part, to: &mut [f32], row: usize) {
    if m == 0 || k == 0 || n == 0 {
        return;
    }
    // Past these lines every place the library reads or writes is inside its slice.
    let (from_a, from_b) = (&a.0[reach(m, k, a.1, a.2)], &b.0[reach(k, n, b.1, b.2)]);
    let to = &mut to[reach(m, n, row, 1)];
    assert!(row >= n, "rows would overlap");
    let step = |n: usize| n.cast_signed();
    unsafe {
        matrixmultiply::sgemm(
            m, k, n, scale,
            from_a.as_ptr(), step(a.1), step(a.2),
            from_b.as_ptr(), step(b.1), step(b.2),
            0.0, to.as_mut_ptr(), step(row), 1,
        );
    }
}

impl Dense {
    fn run(&self, x: &[f32]) -> Vec<f32> {
        let rows = x.len() / self.from;
        let mut out = vec![0.0; rows * self.to];
        multiply((rows, self.from, self.to), 1.0, Part(x, self.from, 1), Part(&self.weights, self.to, 1), &mut out, self.to);
        for row in out.chunks_exact_mut(self.to) {
            row.iter_mut().zip(&self.bias).for_each(|(v, b)| *v += b);
        }
        out
    }
}

impl Norm {
    fn run(&self, x: &mut [f32]) {
        for row in x.as_chunks_mut::<SIZE>().0 {
            let mean = row.iter().sum::<f32>() / SIZE as f32;
            let spread = (row.iter().map(|v| (v - mean) * (v - mean)).sum::<f32>() / SIZE as f32 + 1e-12).sqrt();
            for ((v, w), b) in row.iter_mut().zip(&self.weight).zip(&self.bias) {
                *v = (*v - mean) / spread * w + b;
            }
        }
    }
}

/// The GELU function, with the error function after Abramowitz and Stegun, 7.1.26.
fn gelu(x: f32) -> f32 {
    let a = x.abs() / std::f32::consts::SQRT_2;
    let t = 1.0 / (1.0 + 0.327_591_1 * a);
    let tail = t * (0.254_829_6 + t * (-0.284_496_74 + t * (1.421_413_7 + t * (-1.453_152 + t * 1.061_405_4)))) * (-a * a).exp();
    let erf = if x < 0.0 { tail - 1.0 } else { 1.0 - tail };
    0.5 * x * (1.0 + erf)
}

fn softmax(row: &mut [f32]) {
    let top = row.iter().copied().fold(f32::MIN, f32::max);
    row.iter_mut().for_each(|v| *v = (*v - top).exp());
    let sum: f32 = row.iter().sum();
    row.iter_mut().for_each(|v| *v /= sum);
}

impl Layer {
    fn run(&self, x: &mut [f32]) {
        let n = x.len() / SIZE;
        let (query, key, value) = (self.query.run(x), self.key.run(x), self.value.run(x));
        let mut mixed = vec![0.0; x.len()];
        let mut care = vec![0.0; n * n];
        for head in (0..SIZE).step_by(HEAD) {
            // How much each piece looks at each other one.
            multiply((n, HEAD, n), 1.0 / (HEAD as f32).sqrt(), Part(&query[head..], SIZE, 1), Part(&key[head..], 1, SIZE), &mut care, n);
            care.chunks_exact_mut(n).for_each(softmax);
            multiply((n, n, HEAD), 1.0, Part(&care, n, 1), Part(&value[head..], SIZE, 1), &mut mixed[head..], SIZE);
        }
        x.iter_mut().zip(self.output.run(&mixed)).for_each(|(v, o)| *v += o);
        self.output_norm.run(x);
        let mut wide = self.wide.run(x);
        wide.iter_mut().for_each(|v| *v = gelu(*v));
        x.iter_mut().zip(self.narrow.run(&wide)).for_each(|(v, o)| *v += o);
        self.narrow_norm.run(x);
    }
}

impl Model {
    /// Reads the files of the model. None if they are not what they should be.
    pub fn load(model: &Path, pieces: &Path) -> std::io::Result<Option<Model>> {
        let pieces = Pieces::read(&std::fs::read(pieces)?);
        let data = std::fs::read(model)?;
        Ok(pieces.and_then(|pieces| Self::read(&data, pieces)))
    }

    fn read(data: &[u8], pieces: Pieces) -> Option<Model> {
        let graph = *all(data, 7)?.first()?;
        let tables: Vec<_> = all(graph, 5)?.into_iter().map(tensor).collect::<Option<_>>()?;
        let big = |name: &&String| name.contains("MatMul") && name.ends_with("_quantized");
        let order: Vec<String> = tables.iter().map(|(name, _)| name).filter(big).cloned().collect();
        let mut file = File { tables: tables.into_iter().collect(), order: order.into_iter() };
        Some(Model {
            pieces,
            words: file.rows("embeddings.word_embeddings.weight")?,
            places: file.rows("embeddings.position_embeddings.weight")?,
            kinds: file.rows("embeddings.token_type_embeddings.weight")?,
            norm: file.norm("embeddings.LayerNorm")?,
            layers: (0..LAYERS).map(|n| file.layer(n)).collect::<Option<_>>()?,
        })
    }

    /// The meaning of a text, as numbers whose squares add up to one.
    pub fn meaning(&self, text: &str) -> Vec<f32> {
        let mut ids = self.pieces.cut(text);
        ids.truncate(LENGTH - 2);
        ids.insert(0, words::START);
        ids.push(words::END);
        let mut x = vec![0.0; ids.len() * SIZE];
        for (at, (id, row)) in ids.iter().zip(x.as_chunks_mut::<SIZE>().0).enumerate() {
            self.words.add(*id as usize, row);
            self.places.add(at, row);
            self.kinds.add(0, row);
        }
        self.norm.run(&mut x);
        self.layers.iter().for_each(|l| l.run(&mut x));
        let mut sum = vec![0.0; SIZE];
        for row in x.as_chunks::<SIZE>().0 {
            sum.iter_mut().zip(row).for_each(|(s, v)| *s += v);
        }
        let length = sum.iter().map(|v| v * v).sum::<f32>().sqrt().max(f32::MIN_POSITIVE);
        sum.iter_mut().for_each(|v| *v /= length);
        sum
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gelu_is_close_to_the_real_one() {
        for (x, want) in [(0.0, 0.0), (1.0, 0.841_345), (-1.0, -0.158_655), (3.0, 2.995_95), (-9.0, 0.0)] {
            assert!((gelu(x) - want).abs() < 1e-4, "{x}");
        }
    }

    #[test]
    fn tables_multiply_with_steps() {
        let a = [1.0, 2.0, 9.0, 3.0, 4.0, 9.0];
        let b = [1.0, 0.0, 0.0, 1.0];
        let mut to = [7.0; 5];
        multiply((2, 2, 2), 2.0, Part(&a, 3, 1), Part(&b, 1, 2), &mut to, 3);
        assert_eq!(to, [2.0, 4.0, 7.0, 6.0, 8.0]);
    }

    #[test]
    #[should_panic]
    fn a_table_outside_its_slice_is_refused() {
        multiply((2, 2, 2), 1.0, Part(&[0.0; 3], 2, 1), Part(&[0.0; 4], 2, 1), &mut [0.0; 4], 2);
    }

    /// Needs the real files: SYSPAD_MODEL is their folder, with a `check.json` of texts, their pieces and their numbers from another runtime.
    #[test]
    #[ignore]
    fn meanings_match_the_reference() {
        let dir = std::path::PathBuf::from(std::env::var_os("SYSPAD_MODEL").unwrap());
        let start = std::time::Instant::now();
        let model = Model::load(&dir.join(super::super::files::MODEL.name), &dir.join(super::super::files::WORDS.name)).unwrap().unwrap();
        println!("loaded in {:?}", start.elapsed());
        let checks: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(dir.join("check.json")).unwrap()).unwrap();
        for check in checks.as_array().unwrap() {
            let text = check["text"].as_str().unwrap();
            let ids: Vec<u64> = check["ids"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap()).collect();
            assert_eq!(model.pieces.cut(text).iter().map(|i| u64::from(*i)).collect::<Vec<_>>(), ids, "{text:?}");
            let start = std::time::Instant::now();
            let got = model.meaning(text);
            let alike: f32 = got.iter().zip(check["meaning"].as_array().unwrap()).map(|(a, b)| a * b.as_f64().unwrap() as f32).sum();
            println!("{alike:.4} {} pieces {:?}", ids.len(), start.elapsed());
            assert!(alike > 0.97, "{text:?}: {alike}");
        }
    }
}
