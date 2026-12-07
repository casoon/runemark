//! A single source line with a caret underline, for errors that point into text.

use crate::color::{Console, SymbolTheme, Tone};
use crate::internal::single_line;
use std::io::Write;
use unicode_width::UnicodeWidthStr;

/// The narrowest text area an excerpt is cut down to, so a tiny width never leaves
/// room for nothing but ellipses.
const MIN_TEXT_WIDTH: usize = 8;

/// One line of source text, optionally with a caret underline and a note.
///
/// This is deliberately small: one line, one span. It is for the config file, the
/// manifest or the query that failed to parse, not a diagnostic engine. Attach it to
/// an [`ErrorBlock`](crate::ErrorBlock) with [`ErrorBlock::with_source`](crate::ErrorBlock::with_source).
///
/// Columns count characters, starting at 1; the carets line up by display width, so
/// CJK and emoji text is underlined correctly. Control characters in the text are
/// neutralised and a tab becomes a space. A column past the end of the line points
/// just after the last character, which is where "expected a value" belongs.
///
/// ```
/// use runemark::{ColorMode, Console, ErrorBlock, SourceExcerpt};
///
/// let block = ErrorBlock::new("Invalid config").with_source(
///     SourceExcerpt::new(3, "name = 'runemark")
///         .with_span(8, 8)
///         .with_note("missing closing quote"),
/// );
///
/// let console = Console::new(ColorMode::Never, false);
/// assert_eq!(
///     block.render(console),
///     "[FAIL] Invalid config\n\n  3 | name = 'runemark\n    |        ^^^^^^^^ missing closing quote\n",
/// );
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct SourceExcerpt {
    /// The line number shown in the gutter.
    pub line: usize,
    /// The text of that line.
    pub text: String,
    /// The first underlined character, counted from 1.
    pub column: Option<usize>,
    /// How many characters are underlined; at least one caret is always drawn.
    pub len: usize,
    /// A short message after the carets.
    pub note: Option<String>,
}

impl SourceExcerpt {
    /// Creates an excerpt of `text`, shown as line `line`, without an underline.
    pub fn new(line: usize, text: impl Into<String>) -> Self {
        Self {
            line,
            text: text.into(),
            column: None,
            len: 1,
            note: None,
        }
    }

    /// Underlines `len` characters from `column` (counted from 1). A column of 0 counts
    /// as 1.
    pub fn with_span(mut self, column: usize, len: usize) -> Self {
        self.column = Some(column.max(1));
        self.len = len;
        self
    }

    /// Adds a note after the carets. Without a span it stands alone under the line.
    pub fn with_note(mut self, note: impl Into<String>) -> Self {
        self.note = Some(note.into());
        self
    }

    /// Writes the excerpt, indented by two spaces. `width` is the columns available for
    /// the whole line; a longer source line is cut to a window around the span.
    pub(crate) fn write_to(
        &self,
        console: Console,
        width: Option<usize>,
        writer: &mut (impl Write + ?Sized),
    ) -> std::io::Result<()> {
        let theme = console.symbol_theme();
        let (bar, ellipsis) = match theme {
            SymbolTheme::Unicode => ("\u{2502}", "\u{2026}"),
            SymbolTheme::Ascii => ("|", "..."),
        };
        let gutter = self.line.to_string().len();
        let ellipsis_width = ellipsis.width();

        // Each character as it will be shown, with its display width.
        let cells: Vec<(String, usize)> = self
            .text
            .chars()
            .map(|ch| {
                let shown = single_line(&ch.to_string());
                let cell_width = shown.width();
                (shown, cell_width)
            })
            .collect();
        let start = self.column.map(|column| (column - 1).min(cells.len()));

        // Pick the visible window of `cells`.
        let (from, to) = match width {
            Some(width) => {
                let room = width.saturating_sub(2 + gutter + 3).max(MIN_TEXT_WIDTH);
                window(&cells, start.unwrap_or(0), room, ellipsis_width)
            }
            None => (0, cells.len()),
        };
        let cut_left = from > 0;
        let cut_right = to < cells.len();

        write!(writer, "  ")?;
        console.write_paint(Tone::Muted, format!("{:>gutter$} {bar}", self.line), writer)?;
        if cut_left || to > from || cut_right {
            write!(writer, " ")?;
        }
        if cut_left {
            console.write_paint(Tone::Muted, ellipsis, writer)?;
        }
        for (shown, _) in &cells[from..to] {
            write!(writer, "{shown}")?;
        }
        if cut_right {
            console.write_paint(Tone::Muted, ellipsis, writer)?;
        }
        writeln!(writer)?;

        if self.column.is_none() && self.note.is_none() {
            return Ok(());
        }
        write!(writer, "  ")?;
        console.write_paint(Tone::Muted, format!("{:gutter$} {bar}", ""), writer)?;
        if let Some(start) = start {
            let lead = if cut_left { ellipsis_width } else { 0 }
                + cells[from..start].iter().map(|(_, w)| w).sum::<usize>();
            let end = (start + self.len.max(1)).min(to).max(start.min(to));
            let underlined: usize = cells[start.min(to)..end].iter().map(|(_, w)| w).sum();
            write!(writer, " {:lead$}", "")?;
            console.write_paint(Tone::Error, "^".repeat(underlined.max(1)), writer)?;
        }
        if let Some(note) = &self.note {
            write!(writer, " ")?;
            console.write_paint(Tone::Error, single_line(note), writer)?;
        }
        writeln!(writer)
    }
}

/// Chooses `[from, to)` of `cells` to show in `room` columns, keeping the character at
/// `focus` visible with a little context before it, and leaving space for an ellipsis
/// on each side that was cut.
fn window(cells: &[(String, usize)], focus: usize, room: usize, ellipsis: usize) -> (usize, usize) {
    let total: usize = cells.iter().map(|(_, w)| w).sum();
    if total <= room {
        return (0, cells.len());
    }
    // A quarter of the room as context before the focus.
    let mut from = focus.min(cells.len());
    let mut context = 0;
    while from > 0 && context + cells[from - 1].1 <= room / 4 {
        from -= 1;
        context += cells[from].1;
    }
    let budget = room - if from > 0 { ellipsis } else { 0 };
    let mut to = from;
    let mut used = 0;
    while to < cells.len() && used + cells[to].1 <= budget {
        used += cells[to].1;
        to += 1;
    }
    if to < cells.len() {
        // The cut on the right needs its own ellipsis.
        while to > from && used + ellipsis > budget {
            to -= 1;
            used -= cells[to].1;
        }
    }
    // The focus stays visible even when the room is too small for it and the ellipses.
    (from, to.max((focus + 1).min(cells.len())))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::color::ColorMode;

    fn plain() -> Console {
        Console::new(ColorMode::Never, false)
    }

    fn render(excerpt: &SourceExcerpt, console: Console, width: Option<usize>) -> String {
        crate::internal::collect_to_string(|buf| excerpt.write_to(console, width, buf))
    }

    #[test]
    fn a_line_without_a_span_has_no_marker_row() {
        let out = render(&SourceExcerpt::new(7, "key = 1"), plain(), None);
        assert_eq!(out, "  7 | key = 1\n");
    }

    #[test]
    fn the_gutter_is_as_wide_as_the_line_number() {
        let out = render(
            &SourceExcerpt::new(120, "a b").with_span(3, 1),
            plain(),
            None,
        );
        assert_eq!(out, "  120 | a b\n      |   ^\n");
    }

    #[test]
    fn a_note_without_a_span_stands_alone() {
        let out = render(
            &SourceExcerpt::new(1, "x").with_note("unused"),
            plain(),
            None,
        );
        assert_eq!(out, "  1 | x\n    | unused\n");
    }

    #[test]
    fn wide_characters_are_underlined_by_display_width() {
        let out = render(
            &SourceExcerpt::new(1, "a日本b").with_span(2, 2),
            plain(),
            None,
        );
        assert_eq!(out, "  1 | a日本b\n    |  ^^^^\n");
    }

    #[test]
    fn a_column_past_the_end_points_after_the_last_character() {
        let out = render(
            &SourceExcerpt::new(1, "key =").with_span(99, 3),
            plain(),
            None,
        );
        assert_eq!(out, "  1 | key =\n    |      ^\n");
    }

    #[test]
    fn a_zero_length_span_still_draws_one_caret_and_a_zero_column_counts_as_one() {
        let out = render(&SourceExcerpt::new(1, "ab").with_span(0, 0), plain(), None);
        assert_eq!(out, "  1 | ab\n    | ^\n");
    }

    #[test]
    fn control_characters_cannot_escape_and_keep_the_carets_aligned() {
        let out = render(
            &SourceExcerpt::new(1, "a\x1b[31m\tb")
                .with_span(7, 1)
                .with_note("n\x07\nm"),
            plain(),
            None,
        );
        assert!(!out.contains('\x1b') && !out.contains('\x07'));
        // The caret sits under the tab, which became a space after `a^[[31m`.
        assert_eq!(out, "  1 | a^[[31m b\n    |        ^ n^G m\n");
    }

    #[test]
    fn the_unicode_theme_uses_a_box_bar() {
        let console = Console::new(ColorMode::Never, false).with_theme(SymbolTheme::Unicode);
        let out = render(&SourceExcerpt::new(2, "ab").with_span(2, 1), console, None);
        assert_eq!(out, "  2 \u{2502} ab\n    \u{2502}  ^\n");
    }

    #[test]
    fn a_long_line_is_cut_to_a_window_around_the_span() {
        let text = "0123456789".repeat(10);
        let excerpt = SourceExcerpt::new(1, text).with_span(51, 3);
        let out = render(&excerpt, plain(), Some(30));
        let lines: Vec<&str> = out.lines().collect();
        assert!(lines.iter().all(|line| line.chars().count() <= 30), "{out}");
        assert!(
            lines[0].starts_with("  1 | ...") && lines[0].ends_with("..."),
            "{out}"
        );
        // The carets sit under the characters 0, 1 and 2 of the span.
        let caret = lines[1].find('^').unwrap();
        assert_eq!(&lines[0][caret..caret + 3], "012", "{out}");
        assert_eq!(lines[1].matches('^').count(), 3);
    }

    #[test]
    fn a_span_near_the_start_cuts_only_the_right() {
        let excerpt = SourceExcerpt::new(1, "x".repeat(80)).with_span(2, 1);
        let out = render(&excerpt, plain(), Some(24));
        let lines: Vec<&str> = out.lines().collect();
        assert!(lines[0].ends_with("..."));
        assert!(!lines[0].starts_with("  1 | ..."));
        assert_eq!(lines[1], "    |  ^");
    }

    #[test]
    fn a_line_that_fits_is_shown_whole() {
        let excerpt = SourceExcerpt::new(1, "short line").with_span(1, 5);
        assert_eq!(
            render(&excerpt, plain(), Some(40)),
            render(&excerpt, plain(), None)
        );
    }

    #[test]
    fn colour_paints_the_gutter_muted_and_the_carets_as_an_error() {
        let console = Console::new(ColorMode::Always, true).with_theme(SymbolTheme::Ascii);
        let out = render(&SourceExcerpt::new(1, "ab").with_span(1, 1), console, None);
        assert!(out.contains("\x1b[2m1 |\x1b[0m"), "{out:?}");
        assert!(
            out.contains('^') && out.matches("\x1b[").count() >= 4,
            "{out:?}"
        );
    }
}
