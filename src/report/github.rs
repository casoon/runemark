//! GitHub Actions workflow commands for the findings of a report.
//!
//! GitHub turns `::error`, `::warning` and `::notice` lines on a job's output into
//! annotations on the run and, when they name a file and line, on the pull request
//! diff. This renderer is explicit and opt-in: nothing in the terminal rendering
//! emits these lines, so pipe and CI output of a report stays as deterministic as
//! before.

use super::model::{Finding, Report};
use crate::color::{Tone, sanitize_visible_text};
use crate::location::Location;
use std::io::Write;

/// Options for [`Report::write_github_annotations`].
///
/// ```
/// use runemark::AnnotationOptions;
///
/// let options = AnnotationOptions::new().with_groups(true);
/// assert!(options.groups());
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct AnnotationOptions {
    groups: bool,
}

impl AnnotationOptions {
    /// Creates options that emit the annotations alone.
    pub const fn new() -> Self {
        Self { groups: false }
    }

    /// Wraps the findings of each [`FindingGroup`](crate::FindingGroup) in
    /// `::group::` and `::endgroup::`, so the log folds them under the group title.
    /// A group without findings emits nothing.
    pub fn with_groups(mut self, groups: bool) -> Self {
        self.groups = groups;
        self
    }

    /// Returns whether finding groups are wrapped in `::group::` lines.
    pub const fn groups(self) -> bool {
        self.groups
    }
}

impl Report {
    /// Writes one workflow command per finding to `writer`.
    ///
    /// - [`Tone::Error`] becomes `::error`, [`Tone::Warning`] `::warning`, every other
    ///   tone `::notice`.
    /// - A file location becomes `file=`, `line=` and `col=`; the column is only
    ///   written together with a line. Any other location has no annotation property
    ///   and is appended to the message in parentheses.
    /// - The rule id becomes `title=`; a remedy follows the message on a second line.
    /// - Every finding the report holds is written, whatever its
    ///   [`DetailLevel`](crate::DetailLevel): a sample limit or `total_count` is a
    ///   terminal-layout concern. GitHub shows only the first annotations of a step,
    ///   so report the findings that matter most first.
    ///
    /// Text is escaped as the workflow command syntax requires (`%` and line breaks, and
    /// additionally `:` and `,` inside properties), and control characters are
    /// neutralised as in terminal output, so a finding cannot inject another command.
    pub fn write_github_annotations(
        &self,
        options: AnnotationOptions,
        writer: &mut (impl Write + ?Sized),
    ) -> std::io::Result<()> {
        for group in &self.groups {
            if group.findings.is_empty() {
                continue;
            }
            if options.groups {
                writeln!(writer, "::group::{}", escape_data(&group.title, true))?;
            }
            for finding in &group.findings {
                write_annotation(finding, writer)?;
            }
            if options.groups {
                writeln!(writer, "::endgroup::")?;
            }
        }
        Ok(())
    }

    /// Renders the workflow commands into a String. See
    /// [`Report::write_github_annotations`].
    pub fn render_github_annotations(&self, options: AnnotationOptions) -> String {
        crate::internal::collect_to_string(|buf| self.write_github_annotations(options, buf))
    }
}

fn write_annotation(finding: &Finding, writer: &mut (impl Write + ?Sized)) -> std::io::Result<()> {
    let command = match finding.tone {
        Tone::Error => "error",
        Tone::Warning => "warning",
        _ => "notice",
    };

    let mut properties = Vec::new();
    let mut message = finding.message.clone();
    match &finding.location {
        Some(Location::File { path, line, column }) => {
            properties.push(format!(
                "file={}",
                escape_property(&path.display().to_string())
            ));
            if let Some(line) = line {
                properties.push(format!("line={line}"));
                if let Some(column) = column {
                    properties.push(format!("col={column}"));
                }
            }
        }
        Some(other) => message.push_str(&format!(" ({})", other.to_plain_string())),
        None => {}
    }
    if let Some(rule_id) = &finding.rule_id {
        properties.push(format!("title={}", escape_property(rule_id)));
    }
    if let Some(remedy) = &finding.remedy {
        message.push_str(&format!("\nRemedy: {remedy}"));
    }

    write!(writer, "::{command}")?;
    if !properties.is_empty() {
        write!(writer, " {}", properties.join(","))?;
    }
    writeln!(writer, "::{}", escape_data(&message, false))
}

/// Escapes a message or group title: `%` and line breaks (`\r\n` and `\r` count as one `\n`). With `single_line`, a
/// newline becomes a space instead, for text that has to stay on one log line.
fn escape_data(text: &str, single_line: bool) -> String {
    // A carriage return is a line break here, not a control character to show as `^M`.
    let text = text.replace("\r\n", "\n").replace('\r', "\n");
    let text = sanitize_visible_text(&text);
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '%' => out.push_str("%25"),
            '\n' if single_line => out.push(' '),
            '\n' => out.push_str("%0A"),
            ch => out.push(ch),
        }
    }
    out
}

/// Escapes a property value: everything `escape_data` does, plus `:` and `,`.
fn escape_property(text: &str) -> String {
    escape_data(text, false)
        .replace(':', "%3A")
        .replace(',', "%2C")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{FindingGroup, Verdict};

    fn report(findings: Vec<Finding>) -> Report {
        let mut group = FindingGroup::new("G");
        for finding in findings {
            group = group.add_finding(finding);
        }
        Report::new("T", Verdict::Failed).add_group(group)
    }

    fn render(findings: Vec<Finding>) -> String {
        report(findings).render_github_annotations(AnnotationOptions::new())
    }

    #[test]
    fn tones_map_to_commands() {
        let out = render(vec![
            Finding::new(Tone::Error, "e"),
            Finding::new(Tone::Warning, "w"),
            Finding::new(Tone::Info, "i"),
            Finding::new(Tone::Success, "s"),
            Finding::new(Tone::Muted, "m"),
        ]);
        assert_eq!(
            out,
            "::error::e\n::warning::w\n::notice::i\n::notice::s\n::notice::m\n"
        );
    }

    #[test]
    fn a_column_needs_a_line() {
        let finding = |location| Finding::new(Tone::Error, "m").with_location(location);
        let out = render(vec![
            finding(Location::file("a.rs")),
            finding(Location::file_line("a.rs", 3)),
            finding(Location::file_line_col("a.rs", 3, 7)),
        ]);
        assert_eq!(
            out,
            "::error file=a.rs::m\n::error file=a.rs,line=3::m\n::error file=a.rs,line=3,col=7::m\n"
        );
    }

    #[test]
    fn other_locations_move_into_the_message() {
        let out = render(vec![
            Finding::new(Tone::Warning, "Slow")
                .with_location(Location::Url("https://a.test/".into())),
            Finding::new(Tone::Warning, "Bad")
                .with_location(Location::Selector("main > h1".into())),
        ]);
        assert_eq!(
            out,
            "::warning::Slow (https://a.test/)\n::warning::Bad (`main > h1`)\n"
        );
    }

    #[test]
    fn rule_id_and_remedy() {
        let out = render(vec![
            Finding::new(Tone::Error, "m")
                .with_rule_id("sec/a,b")
                .with_remedy("Fix it"),
        ]);
        assert_eq!(out, "::error title=sec/a%2Cb::m%0ARemedy: Fix it\n");
    }

    #[test]
    fn properties_escape_colon_and_comma_but_data_keeps_them() {
        let out = render(vec![
            Finding::new(Tone::Error, "a:b, 100%\r\nnext")
                .with_location(Location::file_line("C:/x,y.rs", 1)),
        ]);
        assert_eq!(
            out,
            "::error file=C%3A/x%2Cy.rs,line=1::a:b, 100%25%0Anext\n"
        );
    }

    #[test]
    fn a_finding_cannot_inject_a_command() {
        let out = render(vec![Finding::new(Tone::Info, "x\n::error::forged\x1b[31m")]);
        assert_eq!(out, "::notice::x%0A::error::forged^[[31m\n");
        assert_eq!(out.lines().count(), 1);
    }

    #[test]
    fn groups_are_opt_in_and_empty_groups_vanish() {
        let report = Report::new("T", Verdict::Failed)
            .add_group(FindingGroup::new("Empty"))
            .add_group(FindingGroup::new("Sec\nurity").add_finding(Finding::new(Tone::Error, "e")));
        assert_eq!(
            report.render_github_annotations(AnnotationOptions::new()),
            "::error::e\n"
        );
        assert_eq!(
            report.render_github_annotations(AnnotationOptions::new().with_groups(true)),
            "::group::Sec urity\n::error::e\n::endgroup::\n"
        );
    }

    #[test]
    fn a_report_without_findings_writes_nothing() {
        assert_eq!(
            Report::new("T", Verdict::Passed).render_github_annotations(AnnotationOptions::new()),
            ""
        );
    }
}
