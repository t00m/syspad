//! Project picker: typed text plus a highlighted match.

use crate::query::{match_projects, ProjectCount};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PickerState {
    pub input: String,
    pub highlight: Option<usize>,
}

impl PickerState {
    pub fn matches(&self, projects: &[ProjectCount]) -> Vec<String> {
        match_projects(projects, &self.input)
    }

    /// Moves the highlight by delta, clamped to the list, no wrap.
    pub fn move_highlight(&mut self, delta: i32, len: usize) {
        if len == 0 {
            self.highlight = None;
            return;
        }
        let current = self.highlight.map_or(-1, |h| h as i64);
        let next = (current + delta as i64).clamp(0, len as i64 - 1);
        self.highlight = Some(next as usize);
    }

    /// The highlighted match, or the typed text when nothing is highlighted.
    pub fn accept(&self, projects: &[ProjectCount]) -> String {
        self.highlight
            .and_then(|h| self.matches(projects).get(h).cloned())
            .unwrap_or_else(|| self.input.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn projects() -> Vec<ProjectCount> {
        ["infra-backup", "infra-bastion", "ops"]
            .iter()
            .map(|n| ProjectCount { name: n.to_string(), count: 1 })
            .collect()
    }

    #[test]
    fn accept_uses_highlight() {
        let p = PickerState { input: "ba".into(), highlight: Some(1) };
        assert_eq!(p.accept(&projects()), "infra-bastion");
    }

    #[test]
    fn accept_falls_back_to_input() {
        let p = PickerState { input: "newproj".into(), highlight: None };
        assert_eq!(p.accept(&projects()), "newproj");
    }

    #[test]
    fn highlight_is_clamped() {
        let mut p = PickerState::default();
        p.move_highlight(5, 2);
        assert_eq!(p.highlight, Some(1));
        p.move_highlight(-5, 2);
        assert_eq!(p.highlight, Some(0));
    }
}
