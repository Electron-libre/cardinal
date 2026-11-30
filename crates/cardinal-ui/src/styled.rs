//! A line of a panel being written, with the roles of its words (SUS-1).

use std::ops::Range;

use ratatui::text::Line;

use crate::theme::Role;

/// A line being written, with the roles of its words.
#[derive(Default)]
pub struct Styled {
    pub text: String,
    pub marks: Vec<(Range<usize>, Role)>,
    /// Whether it heads a section of the queue (SUQ-5).
    pub heading: bool,
}

impl Styled {
    pub fn plain(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            ..Self::default()
        }
    }

    /// The whole of `text` in `role`.
    pub fn all(text: impl Into<String>, role: Role) -> Self {
        let mut line = Self::default();
        line.mark(&text.into(), role);
        line
    }

    pub fn push(&mut self, text: &str) {
        self.text.push_str(text);
    }

    /// `text` appended in `role`.
    pub fn mark(&mut self, text: &str, role: Role) {
        let start = self.text.len();
        self.text.push_str(text);
        self.marks.push((start..self.text.len(), role));
    }

    /// `other` appended, its words in their role.
    pub fn append(&mut self, other: Self) {
        let start = self.text.len();
        self.text.push_str(&other.text);
        self.marks.extend(
            other
                .marks
                .into_iter()
                .map(|(r, role)| (r.start + start..r.end + start, role)),
        );
    }

    /// Spaces appended up to the display column `column`.
    pub fn pad(&mut self, column: usize) {
        let width = Line::raw(self.text.as_str()).width();
        self.push(&" ".repeat(column.saturating_sub(width)));
    }
}
