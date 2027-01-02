//! Cuts text into the word pieces the language model knows, as SentencePiece does.

use std::collections::HashMap;

use unicode_normalization::UnicodeNormalization;

/// Pieces with a meaning of their own: start, end and "not known".
pub const START: u32 = 0;
pub const END: u32 = 2;
const UNKNOWN: u32 = 3;
/// What an unknown letter costs more than the rarest piece.
const PENALTY: f32 = 10.0;

/// One field of a protobuf message.
pub enum Field<'a> {
    Number(u64),
    Bytes(&'a [u8]),
    Float(f32),
}

/// Reads a number of 7 bits per byte.
pub fn number(data: &mut &[u8]) -> Option<u64> {
    let mut value = 0;
    for shift in (0..64).step_by(7) {
        let (first, rest) = data.split_first()?;
        *data = rest;
        value |= u64::from(first & 127) << shift;
        if *first < 128 {
            return Some(value);
        }
    }
    None
}

/// The next field of a protobuf message, with its number. None at the end or if it is damaged.
pub fn field<'a>(data: &mut &'a [u8]) -> Option<(u64, Field<'a>)> {
    let key = number(data)?;
    let size = match key & 7 {
        0 => return Some((key >> 3, Field::Number(number(data)?))),
        1 => 8,
        2 => usize::try_from(number(data)?).ok()?,
        5 => 4,
        _ => return None,
    };
    let (bytes, rest) = data.split_at_checked(size)?;
    *data = rest;
    let value = if key & 7 == 5 { Field::Float(f32::from_le_bytes(bytes.try_into().ok()?)) } else { Field::Bytes(bytes) };
    Some((key >> 3, value))
}

pub struct Pieces {
    /// Each piece with its number in the model and how likely it is.
    known: HashMap<Box<str>, (u32, f32)>,
    /// Bytes of the longest piece.
    longest: usize,
    unknown: f32,
}

impl Pieces {
    pub fn read(mut data: &[u8]) -> Option<Self> {
        let mut pieces = Self { known: HashMap::new(), longest: 0, unknown: 0.0 };
        let mut at = 0;
        while !data.is_empty() {
            let (1, Field::Bytes(mut piece)) = field(&mut data)? else { continue };
            let (mut text, mut score, mut kind) = ("", 0.0, 1);
            while !piece.is_empty() {
                match field(&mut piece)? {
                    (1, Field::Bytes(bytes)) => text = std::str::from_utf8(bytes).ok()?,
                    (2, Field::Float(value)) => score = value,
                    (3, Field::Number(value)) => kind = value,
                    _ => {}
                }
            }
            // The others are marks such as the start of a text.
            if kind == 1 && !text.is_empty() {
                pieces.longest = pieces.longest.max(text.len());
                pieces.unknown = pieces.unknown.min(score);
                // The model has one more mark at its start than the list.
                pieces.known.insert(text.into(), (at + 1, score));
            }
            at += 1;
        }
        pieces.unknown -= PENALTY;
        (!pieces.known.is_empty()).then_some(pieces)
    }

    /// The numbers of the most likely pieces of the text.
    pub fn cut(&self, text: &str) -> Vec<u32> {
        let clean: String = text.chars().filter(|c| !c.is_control() || c.is_whitespace()).map(|c| if c == '\u{200b}' { ' ' } else { c }).nfkc().collect();
        let mut line = String::with_capacity(clean.len() + 8);
        for word in clean.split_whitespace() {
            line.push('\u{2581}');
            line.push_str(word);
        }
        // For each byte, the best way to get there: its score, where its last piece starts, and that piece.
        let mut best = vec![(f32::NEG_INFINITY, 0, UNKNOWN); line.len() + 1];
        best[0].0 = 0.0;
        for (at, letter) in line.char_indices() {
            let here = best[at].0;
            let next = at + letter.len_utf8();
            let mut alone = false;
            for end in (next..=(at + self.longest).min(line.len())).filter(|e| line.is_char_boundary(*e)) {
                if let Some((id, score)) = self.known.get(&line[at..end]) {
                    alone |= end == next;
                    if here + score > best[end].0 {
                        best[end] = (here + score, at, *id);
                    }
                }
            }
            if !alone && here + self.unknown > best[next].0 {
                best[next] = (here + self.unknown, at, UNKNOWN);
            }
        }
        let mut found = Vec::new();
        let mut at = line.len();
        while at > 0 {
            let (_, start, id) = best[at];
            // Unknown letters in a row count as one piece.
            if id != UNKNOWN || found.last() != Some(&UNKNOWN) {
                found.push(id);
            }
            at = start;
        }
        found.reverse();
        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A list of pieces as SentencePiece writes it.
    fn list(pieces: &[(&str, f32, u8)]) -> Vec<u8> {
        let mut out = Vec::new();
        for (text, score, kind) in pieces {
            let mut piece = vec![10, text.len() as u8];
            piece.extend(text.as_bytes());
            piece.push(21);
            piece.extend(score.to_le_bytes());
            piece.extend([24, *kind]);
            out.extend([10, piece.len() as u8]);
            out.extend(piece);
        }
        out
    }

    #[test]
    fn the_most_likely_pieces_win() {
        let data = list(&[("<unk>", 0.0, 2), ("<s>", 0.0, 3), ("</s>", 0.0, 3), ("\u{2581}disk", -3.0, 1), ("\u{2581}", -2.0, 1), ("d", -4.0, 1), ("s", -2.5, 1)]);
        let p = Pieces::read(&data).unwrap();
        assert_eq!(p.cut("disk"), [4]);
        assert_eq!(p.cut("  disks \n d"), [4, 7, 5, 6]);
        // A full-width letter reads as the plain one, and unknown letters become one piece.
        assert_eq!(p.cut("ｄ"), [5, 6]);
        assert_eq!(p.cut("日本"), [5, 3]);
        assert!(p.cut(" \n").is_empty());
    }

    #[test]
    fn a_damaged_list_is_refused() {
        let data = list(&[("\u{2581}disk", -3.0, 1)]);
        assert!(Pieces::read(&data[..data.len() - 3]).is_none());
        assert!(Pieces::read(&[]).is_none());
        assert!(Pieces::read(&[255; 30]).is_none());
    }
}
