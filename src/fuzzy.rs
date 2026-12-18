//! Loose matching of typed letters against names, for the command palette and quick open.

/// Bonus for a letter at the start of a word, and for one right after the last match.
const WORD_START: u32 = 10;
const IN_A_ROW: u32 = 8;
/// Bonus for a name that starts with the typed letters, so an exact name beats a scattered match.
const PREFIX: u32 = 100;

/// Score of a name for the typed letters, or None if they are not all in it, in order. Case and spaces are ignored.
pub fn score(query: &str, name: &str) -> Option<u32> {
    let wanted: Vec<char> = query.chars().filter(|c| !c.is_whitespace()).flat_map(char::to_lowercase).collect();
    let mut total = 0;
    let mut next = 0;
    let mut last_matched = false;
    let mut prev: Option<char> = None;
    for c in name.chars() {
        let hit = wanted.get(next).is_some_and(|w| c.to_lowercase().next() == Some(*w));
        if hit {
            total += 1;
            if prev.is_none_or(|p| !p.is_alphanumeric()) {
                total += WORD_START;
            }
            if last_matched {
                total += IN_A_ROW;
            }
            next += 1;
        }
        last_matched = hit;
        prev = Some(c);
    }
    let typed: String = wanted.iter().collect();
    let head: String = name.chars().filter(|c| !c.is_whitespace()).flat_map(char::to_lowercase).take(wanted.len()).collect();
    if !typed.is_empty() && head == typed {
        total += PREFIX;
    }
    (next == wanted.len()).then_some(total)
}

/// Indexes of the items that match, best first; equal scores keep the list order.
pub fn rank<T>(query: &str, items: &[T], name: impl Fn(&T) -> String) -> Vec<usize> {
    let mut hits: Vec<(usize, u32)> = items.iter().enumerate().filter_map(|(i, item)| score(query, &name(item)).map(|s| (i, s))).collect();
    hits.sort_by_key(|(_, s)| std::cmp::Reverse(*s));
    hits.into_iter().map(|(i, _)| i).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters_must_come_in_order() {
        assert_eq!(score("ba", "abc"), None);
        assert_eq!(score("xyz", "Redact secrets"), None);
        assert!(score("RdSc", "Redact secrets").is_some());
    }

    #[test]
    fn empty_query_matches_everything() {
        assert_eq!(score("", "Save"), Some(0));
        assert_eq!(score("  ", "Save"), Some(0));
    }

    #[test]
    fn name_that_starts_with_the_query_wins() {
        assert!(score("copy", "Copy") > score("copy", "Format: Code block python"));
        assert!(score("save", "Save") > score("save", "Format: Code block sql, very long"));
    }

    #[test]
    fn word_starts_win() {
        assert!(score("ln", "Line numbers") > score("ln", "Kiln"));
    }

    #[test]
    fn letters_in_a_row_win() {
        assert!(score("save", "Save") > score("save", "Select all values"));
    }

    #[test]
    fn rank_drops_misses_and_keeps_order_on_ties() {
        let names = ["Run command…", "Redact secrets", "Delete line", "Duplicate line", "Save"];
        assert_eq!(rank("rdsc", &names, |n| n.to_string()), [1]);
        assert_eq!(rank("dl", &names, |n| n.to_string()), [2, 3]);
        assert_eq!(rank("dup", &names, |n| n.to_string()), [3]);
        assert_eq!(rank("", &names, |n| n.to_string()), [0, 1, 2, 3, 4]);
    }
}
