//! What changed between two texts, line by line.

/// Unchanged lines shown around each change.
const AROUND: usize = 3;
/// Above this many pairs of lines, the changed part shows as all old, then all new.
const PAIRS_MAX: usize = 4_000_000;

#[derive(Clone, Debug, PartialEq)]
pub enum Line {
    Same(String),
    Old(String),
    New(String),
    /// Unchanged lines left out.
    Gap(usize),
}

/// The changes from `old` to `new`, with a few lines around each.
pub fn lines(old: &str, new: &str) -> Vec<Line> {
    shorten(all(old, new))
}

fn all(old: &str, new: &str) -> Vec<Line> {
    let (a, b): (Vec<&str>, Vec<&str>) = (old.lines().collect(), new.lines().collect());
    let start = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    let end = a[start..].iter().rev().zip(b[start..].iter().rev()).take_while(|(x, y)| x == y).count();
    let (mid_a, mid_b) = (&a[start..a.len() - end], &b[start..b.len() - end]);
    let same = |l: &&str| Line::Same(l.to_string());
    let mut out: Vec<Line> = a[..start].iter().map(same).collect();
    middle(mid_a, mid_b, &mut out);
    out.extend(a[a.len() - end..].iter().map(same));
    out
}

/// The longest common lines stay, the rest is old or new.
fn middle(a: &[&str], b: &[&str], out: &mut Vec<Line>) {
    let (n, m) = (a.len(), b.len());
    let (mut i, mut j) = (0, 0);
    if n.saturating_mul(m) <= PAIRS_MAX {
        let wide = m + 1;
        // Cell (i, j): how many lines a[i..] and b[j..] have in common, in order.
        let mut common = vec![0u32; (n + 1) * wide];
        for i in (0..n).rev() {
            for j in (0..m).rev() {
                common[i * wide + j] =
                    if a[i] == b[j] { common[(i + 1) * wide + j + 1] + 1 } else { common[(i + 1) * wide + j].max(common[i * wide + j + 1]) };
            }
        }
        while i < n && j < m {
            if a[i] == b[j] {
                out.push(Line::Same(a[i].to_string()));
                (i, j) = (i + 1, j + 1);
            } else if common[(i + 1) * wide + j] >= common[i * wide + j + 1] {
                out.push(Line::Old(a[i].to_string()));
                i += 1;
            } else {
                out.push(Line::New(b[j].to_string()));
                j += 1;
            }
        }
    }
    out.extend(a[i..].iter().map(|l| Line::Old(l.to_string())));
    out.extend(b[j..].iter().map(|l| Line::New(l.to_string())));
}

/// Replaces long unchanged parts by a gap.
fn shorten(lines: Vec<Line>) -> Vec<Line> {
    let changed: Vec<usize> = lines.iter().enumerate().filter(|(_, l)| !matches!(l, Line::Same(_))).map(|(i, _)| i).collect();
    let mut near = vec![false; lines.len()];
    for i in changed {
        near[i.saturating_sub(AROUND)..(i + AROUND + 1).min(lines.len())].fill(true);
    }
    let mut out = Vec::new();
    for (line, near) in lines.into_iter().zip(near) {
        match out.last_mut() {
            _ if near => out.push(line),
            Some(Line::Gap(n)) => *n += 1,
            _ => out.push(Line::Gap(1)),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn show(old: &str, new: &str) -> String {
        let text = |l: &Line| match l {
            Line::Same(t) => format!(" {t}"),
            Line::Old(t) => format!("-{t}"),
            Line::New(t) => format!("+{t}"),
            Line::Gap(n) => format!("~{n}"),
        };
        lines(old, new).iter().map(text).collect::<Vec<_>>().join("|")
    }

    #[test]
    fn changes_show_with_the_lines_around_them() {
        assert_eq!(show("a\nb\nc\n", "a\nx\nc\ny\n"), " a|-b|+x| c|+y");
        assert_eq!(show("1\n2\n3\n4\n5\n6\n7\n8\n9\n", "1\n2\n3\n4\n5\n6\n7\n8\n9\nnew\n"), "~6| 7| 8| 9|+new");
        assert_eq!(show("", "a\nb"), "+a|+b");
        assert_eq!(show("a\nb", ""), "-a|-b");
        assert_eq!(show("a\na\n", "a\n"), " a|-a");
        assert_eq!(show("same", "same"), "~1");
    }

    #[test]
    fn two_huge_texts_are_not_compared_line_by_line() {
        let text = |c: char| (0..3000).map(|i| format!("{c}{i}\n")).collect::<String>();
        let found = lines(&text('a'), &text('b'));
        assert_eq!(found.len(), 6000);
        assert!(matches!(&found[0], Line::Old(_)) && matches!(&found[5999], Line::New(_)));
    }
}
