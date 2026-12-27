//! The runemark renderers in the browser, for the playground on the project site.
//!
//! One function, [`render`]: it takes the same plain-object inputs and options as the
//! `@casoon/runemark` Node package, as JSON text, and returns the rendered string
//! with ANSI sequences. The conversion mirrors `bindings/node`, and
//! `tests/parity.rs` renders every `tests/fixtures/node-parity` fixture through it,
//! so the two cannot drift apart unnoticed.

use runemark::{
    Align, Badge, Cell, ColorMode, Column, Confidence, Console, DetailLevel, DiffBlock, ErrorBlock,
    FileAction, FileChange, Finding, FindingGroup, KeyValues, Location, Metric, NextStep,
    RenderOptions, Report, ScopeNote, SourceExcerpt, SymbolTheme, Table, Tone, Trend, Verdict,
    Vocabulary,
};
use serde::Deserialize;
use serde_json::Value;
use wasm_bindgen::prelude::*;

/// Renders `input` (JSON) as `kind` with `options` (JSON, may be empty).
///
/// `kind` is one of `report`, `error`, `diff`, `table`, `keyValues` or `rule`.
/// Errors carry the same wording as the Node package where there is a counterpart.
#[wasm_bindgen]
pub fn render(kind: &str, input: &str, options: &str) -> Result<String, JsError> {
    render_json(kind, input, options).map_err(|message| JsError::new(&message))
}

/// [`render`] without the JavaScript error type, so it runs in native tests.
pub fn render_json(kind: &str, input: &str, options: &str) -> Result<String, String> {
    let options: Options = if options.trim().is_empty() {
        Options::default()
    } else {
        parse(options, "options")?
    };
    let console = options.console()?;
    match kind {
        "report" => {
            let report = report_from(parse(input, "report input")?)?;
            let layout = match options.width {
                Some(width) => RenderOptions::new().with_width(width as usize),
                None => RenderOptions::default(),
            };
            Ok(report.render_with_options(console, layout))
        }
        "error" => {
            let layout = match options.width {
                Some(width) => RenderOptions::new().with_width(width as usize),
                None => RenderOptions::default(),
            };
            Ok(error_from(parse(input, "error input")?)?.render_with_options(console, layout))
        }
        "diff" => Ok(diff_from(parse(input, "diff input")?)?.render(console)),
        "table" => Ok(table_from(parse(input, "table input")?)?.render(console)),
        "keyValues" => Ok(key_values_from(parse(input, "key-values input")?)?.render(console)),
        "rule" => {
            let rule: RuleInput = parse(input, "rule input")?;
            Ok(console.rule(rule.width as usize))
        }
        other => Err(format!("invalid kind: {other}")),
    }
}

fn parse<'a, T: Deserialize<'a>>(text: &'a str, what: &str) -> Result<T, String> {
    serde_json::from_str(text).map_err(|error| format!("invalid {what}: {error}"))
}

fn invalid(kind: &str, value: &str) -> String {
    format!("invalid {kind}: {value}")
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct Options {
    color: Option<String>,
    symbols: Option<String>,
    is_terminal: Option<bool>,
    hyperlinks: Option<bool>,
    width: Option<u32>,
}

impl Options {
    /// `auto` has no terminal to ask in a browser, so it follows `isTerminal`, which
    /// defaults to false.
    fn console(&self) -> Result<Console, String> {
        let mode = match self.color.as_deref().unwrap_or("auto") {
            "auto" => ColorMode::Auto,
            "always" => ColorMode::Always,
            "never" => ColorMode::Never,
            value => return Err(invalid("color mode", value)),
        };
        let mut console = Console::new(mode, self.is_terminal.unwrap_or(false));
        if let Some(hyperlinks) = self.hyperlinks {
            console = console.with_hyperlinks(hyperlinks);
        }
        match self.symbols.as_deref() {
            None => Ok(console),
            Some("unicode") => Ok(console.with_theme(SymbolTheme::Unicode)),
            Some("ascii") => Ok(console.with_theme(SymbolTheme::Ascii)),
            Some(value) => Err(invalid("symbol theme", value)),
        }
    }
}

fn tone(value: &str) -> Result<Tone, String> {
    match value {
        "title" => Ok(Tone::Title),
        "muted" => Ok(Tone::Muted),
        "info" => Ok(Tone::Info),
        "success" => Ok(Tone::Success),
        "warning" => Ok(Tone::Warning),
        "error" => Ok(Tone::Error),
        _ => Err(invalid("tone", value)),
    }
}

fn verdict(value: &str) -> Result<Verdict, String> {
    match value {
        "passed" => Ok(Verdict::Passed),
        "warning" => Ok(Verdict::Warning),
        "failed" => Ok(Verdict::Failed),
        "action-required" => Ok(Verdict::ActionRequired),
        "skipped" => Ok(Verdict::Skipped),
        "info" => Ok(Verdict::Info),
        _ => Err(invalid("verdict", value)),
    }
}

#[derive(Deserialize)]
struct RuleInput {
    width: u32,
}

#[derive(Deserialize)]
struct BadgeInput {
    label: String,
    tone: Option<String>,
}

fn badge(input: BadgeInput) -> Result<Badge, String> {
    Ok(Badge::new(
        input.label,
        tone(input.tone.as_deref().unwrap_or("info"))?,
    ))
}

// --- report ---------------------------------------------------------------------------

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ReportInput {
    schema_version: Option<u32>,
    title: String,
    verdict: String,
    metrics: Option<Vec<MetricInput>>,
    groups: Option<Vec<GroupInput>>,
    next_steps: Option<Vec<NextStepInput>>,
    scope_notes: Option<Vec<ScopeNoteInput>>,
    vocabulary: Option<Vec<VocabularyInput>>,
    top_issues_threshold: Option<Value>,
    details_hint: Option<Value>,
    labels: Option<LabelsInput>,
    detail_level: Option<String>,
    max_compact_samples: Option<u32>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct LabelsInput {
    next_steps: Option<String>,
    top_issues: Option<String>,
    more_findings: Option<String>,
    omitted_findings: Option<String>,
    remedy: Option<String>,
}

#[derive(Deserialize)]
struct MetricInput {
    key: String,
    value: String,
    verdict: Option<String>,
    tone: Option<String>,
    trend: Option<String>,
    delta: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct GroupInput {
    title: String,
    findings: Option<Vec<FindingInput>>,
    total_count: Option<u32>,
    advisory: Option<bool>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FindingInput {
    message: String,
    tone: Option<String>,
    location: Option<LocationInput>,
    rule_id: Option<String>,
    remedy: Option<String>,
    confidence: Option<String>,
    badge: Option<BadgeInput>,
}

#[derive(Deserialize)]
struct LocationInput {
    kind: String,
    value: String,
    line: Option<u32>,
    column: Option<u32>,
}

#[derive(Deserialize)]
struct NextStepInput {
    text: String,
    command: Option<String>,
}

#[derive(Deserialize)]
struct ScopeNoteInput {
    heading: String,
    items: Vec<String>,
}

#[derive(Deserialize)]
struct VocabularyInput {
    kind: String,
    value: Option<Value>,
}

fn report_from(input: ReportInput) -> Result<Report, String> {
    if input.schema_version.unwrap_or(1) != 1 {
        return Err("unsupported ReportInput schemaVersion; expected 1".into());
    }
    let detail_level = match input.detail_level.as_deref().unwrap_or("compact") {
        "compact" => DetailLevel::Compact,
        "detailed" => DetailLevel::Detailed,
        value => return Err(invalid("detail level", value)),
    };
    let mut report =
        Report::new(input.title, verdict(&input.verdict)?).with_detail_level(detail_level);
    if let Some(samples) = input.max_compact_samples {
        report.max_compact_samples = samples as usize;
    }
    for metric in input.metrics.unwrap_or_default() {
        let mut output = Metric::new(metric.key, metric.value);
        if let Some(value) = metric.verdict {
            output = output.with_verdict(verdict(&value)?);
        }
        if let Some(value) = metric.tone {
            output = output.with_tone(tone(&value)?);
        }
        output.trend = match metric.trend.as_deref() {
            None => None,
            Some("positive") => Some(Trend::Positive),
            Some("negative") => Some(Trend::Negative),
            Some("neutral") => Some(Trend::Neutral),
            Some(value) => return Err(invalid("metric trend", value)),
        };
        output.delta = metric.delta;
        report = report.add_metric(output);
    }
    for group in input.groups.unwrap_or_default() {
        report = report.add_group(group_from(group)?);
    }
    for step in input.next_steps.unwrap_or_default() {
        let mut output = NextStep::new(step.text);
        if let Some(command) = step.command {
            output = output.with_command(command);
        }
        report = report.add_next_step(output);
    }
    for note in input.scope_notes.unwrap_or_default() {
        report = report.add_scope_note(ScopeNote::new(note.heading, note.items));
    }
    for vocabulary in input.vocabulary.unwrap_or_default() {
        report = report.add_vocabulary(vocabulary_from(vocabulary)?);
    }
    match input.top_issues_threshold {
        None => {}
        Some(Value::Bool(false)) => report.top_issues_threshold = None,
        Some(Value::Number(number)) => match number.as_u64().and_then(|n| u32::try_from(n).ok()) {
            Some(threshold) => report.top_issues_threshold = Some(threshold as usize),
            None => {
                return Err(format!(
                    "invalid topIssuesThreshold: {number}; expected an integer from 0 to {}",
                    u32::MAX
                ));
            }
        },
        Some(other) => {
            return Err(format!(
                "invalid topIssuesThreshold: {other}; expected a number or false"
            ));
        }
    }
    match input.details_hint {
        None => {}
        Some(Value::Bool(false)) => report = report.with_details_hint(None),
        Some(Value::String(hint)) => report = report.with_details_hint(Some(hint)),
        Some(other) => {
            return Err(format!(
                "invalid detailsHint: {other}; expected a string or false"
            ));
        }
    }
    if let Some(input) = input.labels {
        let labels = &mut report.labels;
        for (label, text) in [
            (&mut labels.next_steps, input.next_steps),
            (&mut labels.top_issues, input.top_issues),
            (&mut labels.more_findings, input.more_findings),
            (&mut labels.omitted_findings, input.omitted_findings),
            (&mut labels.remedy, input.remedy),
        ] {
            if let Some(text) = text {
                *label = text;
            }
        }
    }
    Ok(report)
}

fn vocabulary_from(input: VocabularyInput) -> Result<Vocabulary, String> {
    let wrong_value = |expected: &str| format!("vocabulary kind {} needs {expected}", input.kind);
    match (input.kind.as_str(), input.value.as_ref()) {
        ("dry-run", None) => Ok(Vocabulary::DryRun),
        ("dry-run", Some(_)) => Err(wrong_value("no value")),
        ("empty-state", Some(Value::String(text))) => Ok(Vocabulary::EmptyState(text.clone())),
        ("empty-state", _) => Err(wrong_value("a string value")),
        ("baseline", Some(Value::String(text))) => Ok(Vocabulary::Baseline(text.clone())),
        ("baseline", _) => Err(wrong_value("a string value")),
        ("truncated", Some(Value::Number(count))) => count
            .as_u64()
            .and_then(|n| u32::try_from(n).ok())
            .map(|n| Vocabulary::Truncated(n as usize))
            .ok_or_else(|| {
                format!(
                    "invalid vocabulary value: {count}; expected an integer from 0 to {}",
                    u32::MAX
                )
            }),
        ("truncated", _) => Err(wrong_value("a number value")),
        (kind, _) => Err(invalid("vocabulary kind", kind)),
    }
}

fn group_from(input: GroupInput) -> Result<FindingGroup, String> {
    let mut group = FindingGroup::new(input.title).with_advisory(input.advisory.unwrap_or(false));
    if let Some(total) = input.total_count {
        group = group.with_total_count(total as usize);
    }
    for finding in input.findings.unwrap_or_default() {
        group = group.add_finding(finding_from(finding)?);
    }
    Ok(group)
}

fn finding_from(input: FindingInput) -> Result<Finding, String> {
    let mut finding = Finding::new(
        tone(input.tone.as_deref().unwrap_or("warning"))?,
        input.message,
    );
    if let Some(location) = input.location {
        finding = finding.with_location(location_from(location)?);
    }
    if let Some(rule_id) = input.rule_id {
        finding = finding.with_rule_id(rule_id);
    }
    if let Some(remedy) = input.remedy {
        finding = finding.with_remedy(remedy);
    }
    if let Some(confidence) = input.confidence {
        finding = finding.with_confidence(match confidence.as_str() {
            "high" => Confidence::High,
            "medium" => Confidence::Medium,
            "low" => Confidence::Low,
            value => return Err(invalid("confidence", value)),
        });
    }
    if let Some(input) = input.badge {
        finding = finding.with_badge(badge(input)?);
    }
    Ok(finding)
}

fn location_from(input: LocationInput) -> Result<Location, String> {
    if input.column.is_some() && input.line.is_none() {
        return Err("location.column requires location.line".into());
    }
    match input.kind.as_str() {
        "file" => match (input.line, input.column) {
            (Some(line), Some(column)) => Ok(Location::file_line_col(
                input.value,
                line as usize,
                column as usize,
            )),
            (Some(line), None) => Ok(Location::file_line(input.value, line as usize)),
            (None, _) => Ok(Location::file(input.value)),
        },
        "url" => Ok(Location::Url(input.value)),
        "selector" => Ok(Location::Selector(input.value)),
        "artifact" => Ok(Location::Artifact(input.value.into())),
        value => Err(invalid("location kind", value)),
    }
}

// --- error, diff -------------------------------------------------------------------------

#[derive(Deserialize)]
struct ErrorInput {
    heading: String,
    explanation: Option<String>,
    source: Option<SourceInput>,
    remedy: Option<String>,
    commands: Option<Vec<String>>,
}

#[derive(Deserialize)]
struct SourceInput {
    line: u32,
    text: String,
    column: Option<u32>,
    length: Option<u32>,
    note: Option<String>,
}

fn source_from(input: SourceInput) -> Result<SourceExcerpt, String> {
    let mut excerpt = SourceExcerpt::new(input.line as usize, input.text);
    match (input.column, input.length) {
        (Some(column), length) => {
            excerpt =
                excerpt.with_span(column as usize, length.map_or(1, |length| length as usize));
        }
        (None, Some(_)) => return Err("source.length requires source.column".to_string()),
        (None, None) => {}
    }
    if let Some(note) = input.note {
        excerpt = excerpt.with_note(note);
    }
    Ok(excerpt)
}

fn error_from(input: ErrorInput) -> Result<ErrorBlock, String> {
    let mut block = ErrorBlock::new(input.heading);
    if let Some(explanation) = input.explanation {
        block = block.with_explanation(explanation);
    }
    if let Some(source) = input.source {
        block = block.with_source(source_from(source)?);
    }
    if let Some(remedy) = input.remedy {
        block = block.with_remedy(remedy);
    }
    for command in input.commands.unwrap_or_default() {
        block = block.add_command(command);
    }
    Ok(block)
}

#[derive(Deserialize)]
struct DiffInput {
    changes: Vec<ChangeInput>,
}

#[derive(Deserialize)]
struct ChangeInput {
    action: String,
    path: String,
    delta: Option<String>,
}

fn diff_from(input: DiffInput) -> Result<DiffBlock, String> {
    let mut block = DiffBlock::new();
    for change in input.changes {
        let action = match change.action.as_str() {
            "added" => FileAction::Added,
            "modified" => FileAction::Modified,
            "deleted" => FileAction::Deleted,
            "renamed" => FileAction::Renamed,
            value => return Err(invalid("file action", value)),
        };
        let mut file_change = FileChange::new(action, change.path);
        if let Some(delta) = change.delta {
            file_change = file_change.with_delta(delta);
        }
        block = block.add_change(file_change);
    }
    Ok(block)
}

// --- table, key-values --------------------------------------------------------------------

#[derive(Deserialize)]
struct TableInput {
    columns: Option<Vec<ColumnInput>>,
    rows: Vec<Vec<CellInput>>,
}

#[derive(Deserialize)]
struct ColumnInput {
    title: Option<String>,
    align: Option<String>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum CellInput {
    Text(String),
    Cell {
        text: String,
        tone: Option<String>,
        badge: Option<BadgeInput>,
    },
}

fn table_from(input: TableInput) -> Result<Table, String> {
    let mut table = Table::new();
    for column in input.columns.unwrap_or_default() {
        let align = match column.align.as_deref() {
            None | Some("left") => Align::Left,
            Some("right") => Align::Right,
            Some(value) => return Err(invalid("align", value)),
        };
        let mut declared = Column::new().with_align(align);
        if let Some(title) = column.title {
            declared = declared.with_title(title);
        }
        table = table.add_column(declared);
    }
    for row in input.rows {
        let mut cells = Vec::with_capacity(row.len());
        for cell in row {
            cells.push(match cell {
                CellInput::Text(text) => Cell::new(text),
                CellInput::Cell {
                    text,
                    tone: cell_tone,
                    badge: cell_badge,
                } => {
                    let mut cell = Cell::new(text);
                    if let Some(value) = cell_tone {
                        cell = cell.with_tone(tone(&value)?);
                    }
                    if let Some(input) = cell_badge {
                        cell = cell.with_badge(badge(input)?);
                    }
                    cell
                }
            });
        }
        table = table.add_row(cells);
    }
    Ok(table)
}

#[derive(Deserialize)]
struct KeyValuesInput {
    entries: Vec<EntryInput>,
}

#[derive(Deserialize)]
struct EntryInput {
    key: String,
    value: String,
    tone: Option<String>,
}

fn key_values_from(input: KeyValuesInput) -> Result<KeyValues, String> {
    let mut pairs = KeyValues::new();
    for entry in input.entries {
        pairs = match entry.tone {
            Some(value) => pairs.add_toned(entry.key, tone(&value)?, entry.value),
            None => pairs.add(entry.key, entry.value),
        };
    }
    Ok(pairs)
}
