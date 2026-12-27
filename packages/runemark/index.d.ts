export type ColorMode = 'auto' | 'always' | 'never'
export type SymbolTheme = 'unicode' | 'ascii'
export type Tone = 'title' | 'muted' | 'info' | 'success' | 'warning' | 'error'
export type Verdict = 'passed' | 'warning' | 'failed' | 'action-required' | 'skipped' | 'info'
export type DetailLevel = 'compact' | 'detailed'
export type ProgressMode = 'auto' | 'always' | 'never'

export interface ConsoleOptions {
  color?: ColorMode
  symbols?: SymbolTheme
  /** Overrides the terminal check that `color: 'auto'` makes. Wins over `stream`. */
  isTerminal?: boolean
  /**
   * The stream the output will be written to; `color: 'auto'` checks whether
   * that stream is a terminal. Defaults to `'stdout'`. Pass `'stderr'` for
   * text you write with `process.stderr.write`.
   */
  stream?: 'stdout' | 'stderr'
  /**
   * Emit OSC 8 terminal hyperlinks for `url` and `file` locations, independent
   * of colour. Unset follows the colour decision: links appear exactly where
   * styling does. `true` with `color: 'never'` gives links without colour,
   * `false` gives colour without links.
   */
  hyperlinks?: boolean
}

export interface RenderOptions extends ConsoleOptions {
  /** Columns available for layout. An integer from 0 to 4294967295; 0 means unconstrained. */
  width?: number
}

export interface LocationInput {
  kind: 'file' | 'url' | 'selector' | 'artifact'
  value: string
  /** Integer from 0 to 4294967295; only `kind: 'file'` renders it. Other values throw. */
  line?: number
  /** Integer from 0 to 4294967295; needs `line`, otherwise the input throws. */
  column?: number
}

export interface BadgeInput {
  label: string
  /** Defaults to `'info'`. */
  tone?: Tone
}

export interface FindingInput {
  message: string
  /** Defaults to `'warning'`. */
  tone?: Tone
  location?: LocationInput
  ruleId?: string
  remedy?: string
  confidence?: 'high' | 'medium' | 'low'
  badge?: BadgeInput
}

export interface FindingGroupInput {
  title: string
  findings?: FindingInput[]
  /** Findings in the whole group, when `findings` is only a sample. Integer from 0 to 4294967295. */
  totalCount?: number
  advisory?: boolean
}

export interface MetricInput {
  key: string
  value: string
  /**
   * Renders this verdict's symbol in front of the metric. Without it a tone is
   * the only signal, and a tone is nothing in a pipe or under NO_COLOR — a
   * failing metric read exactly like a passing one. The verdict also supplies
   * the tone where none is set; an explicit `tone` still wins.
   */
  verdict?: Verdict
  tone?: Tone
  /**
   * Colours the `delta` text. An unknown value throws. Without a `delta` a
   * valid trend is accepted and renders nothing; with a `delta` and no trend,
   * `'neutral'` applies.
   */
  trend?: 'positive' | 'negative' | 'neutral'
  /** Shown in parentheses after the value, for example `+3%`. */
  delta?: string
}

export interface NextStepInput {
  text: string
  command?: string
}

/** A note under the verdict line, rendered as `heading: item, item`. */
export interface ScopeNoteInput {
  heading: string
  items: string[]
}

/**
 * A status note under the verdict line. `kind` selects the variant; `value` is
 * required exactly where shown and rejected on `'dry-run'`.
 */
export type VocabularyInput =
  | { kind: 'dry-run' }
  | { kind: 'empty-state'; value: string }
  | { kind: 'baseline'; value: string }
  /** Integer from 0 to 4294967295. */
  | { kind: 'truncated'; value: number }

/**
 * The fixed headings and lines of a report, for output in another language. A
 * missing label keeps its English default. Status notes, confidence levels and
 * the `[advisory]` suffix are not covered.
 */
export interface ReportLabelsInput {
  /** Defaults to `'Next steps:'`. */
  nextSteps?: string
  /** Defaults to `'Top issue rules:'`. */
  topIssues?: string
  /** `{count}` is replaced by the number. Defaults to `'... {count} more finding(s)'`. */
  moreFindings?: string
  /**
   * `{count}` is replaced by the number. Defaults to
   * `'... {count} finding(s) not included in the report data'`.
   */
  omittedFindings?: string
  /** Defaults to `'Remedy:'`. */
  remedy?: string
}

/** Versioned plain-object contract consumed by the native binding. */
export interface ReportInput {
  schemaVersion?: 1
  title: string
  verdict: Verdict
  metrics?: MetricInput[]
  groups?: FindingGroupInput[]
  nextSteps?: NextStepInput[]
  scopeNotes?: ScopeNoteInput[]
  vocabulary?: VocabularyInput[]
  /**
   * Finding count from which a summary of the most frequent rules is shown.
   * An integer from 0 to 4294967295; `false` turns the summary off. Defaults
   * to 20.
   */
  topIssuesThreshold?: number | false
  /**
   * Hint in parentheses after the compact "... N more finding(s)" line. A
   * string replaces it, `false` drops the parenthetical. Defaults to
   * `'use --details to view all'`.
   */
  detailsHint?: string | false
  /** Replaces the fixed English headings and lines. */
  labels?: ReportLabelsInput
  detailLevel?: DetailLevel
  /** Findings shown per group at the compact level. Integer from 0 to 4294967295; defaults to 3. */
  maxCompactSamples?: number
}

export interface SourceExcerptInput {
  /** The line number shown in the gutter. An integer from 0 to 4294967295. */
  line: number
  /** The text of that line. Control characters are neutralised and a tab becomes a space. */
  text: string
  /**
   * The first underlined character, counted from 1 (0 counts as 1). An integer from 0 to
   * 4294967295. Without it the line has no underline.
   */
  column?: number
  /** How many characters are underlined, at least one caret is drawn. Defaults to 1; needs `column`. */
  length?: number
  /** A short message after the carets; without a `column` it stands alone under the line. */
  note?: string
}

export interface ErrorBlockInput {
  heading: string
  explanation?: string
  /** One source line with a caret underline, between the explanation and the remedy. */
  source?: SourceExcerptInput
  remedy?: string
  commands?: string[]
}

export interface DiffInput {
  changes: Array<{
    action: 'added' | 'modified' | 'deleted' | 'renamed'
    path: string
    delta?: string
  }>
}

export interface ColumnInput {
  /** Heading above the column, shown muted. The header row appears once any column has one. */
  title?: string
  /** Alignment of the heading and the cells. Defaults to `'left'`. */
  align?: 'left' | 'right'
}

export interface CellInput {
  text: string
  /** Paints the text; plain text when unset. */
  tone?: Tone
  /** Drawn after the text as `[label]`. The badge tone defaults to `'info'`. */
  badge?: BadgeInput
}

export interface TableInput {
  /**
   * Layout of the columns, left to right. A column that is not declared is
   * left-aligned and has no title, so a table of plain text needs none.
   */
  columns?: ColumnInput[]
  /** Each cell is plain text or a `CellInput`. A short row leaves its remaining cells empty. */
  rows: Array<Array<string | CellInput>>
}

export interface KeyValueInput {
  key: string
  value: string
  /** Paints the value; keys are always muted. */
  tone?: Tone
}

export interface KeyValuesInput {
  entries: KeyValueInput[]
}

/** Progress always writes to stderr, so it takes no `stream` option. */
export interface ProgressOptions extends Omit<ConsoleOptions, 'stream' | 'hyperlinks'> {
  mode?: ProgressMode
}

export interface Writable {
  write(text: string): unknown
}

export class RunemarkConsole {
  constructor(options?: ConsoleOptions)
  render(tone: Tone, message: string): string
  renderVerdict(verdict: Verdict, message: string): string
  /**
   * A muted horizontal rule `width` columns wide, without a trailing newline:
   * `─` with `symbols: 'unicode'`, `-` otherwise. `width` is an integer from 0
   * to 4294967295; anything else throws. 0 renders an empty string.
   */
  rule(width: number): string
  title(message: string): string
  muted(message: string): string
  info(message: string): string
  success(message: string): string
  warning(message: string): string
  error(message: string): string
  write(tone: Tone, message: string, stream?: Writable): void
  writeInfo(message: string, stream?: Writable): void
  writeSuccess(message: string, stream?: Writable): void
  writeWarning(message: string, stream?: Writable): void
  writeError(message: string, stream?: Writable): void
  /** Writes `rule(width)` and a newline. */
  writeRule(width: number, stream?: Writable): void
}

export interface AnnotationOptions {
  /** Wraps the findings of each group in `::group::` and `::endgroup::`. Defaults to `false`. */
  groups?: boolean
}

export class RunemarkReport {
  constructor(input: ReportInput)
  render(options?: RenderOptions): string
  /**
   * The findings as GitHub Actions `::error`, `::warning` and `::notice` commands, one per
   * finding. Opt-in: `render` never emits them. Takes no colour or width options; the output
   * never carries ANSI codes.
   */
  renderGithubAnnotations(options?: AnnotationOptions): string
}

export class RunemarkProgress {
  constructor(options?: ProgressOptions)
  /** `total` and `position` are integers from 0 to 4294967295; anything else throws. */
  start(total: number, message: string): void
  advance(position: number, message: string): void
  notice(tone: Tone, message: string): void
  finish(verdict: Verdict, message: string): void
}

/**
 * Named steps one after the other, such as build, test and deploy. Writes to stderr, with the
 * same `mode` and options as `RunemarkProgress`: a live step in a terminal, two lines per step in
 * a pipe or CI, nothing for `mode: 'never'`.
 */
export class RunemarkTasks {
  constructor(options?: ProgressOptions)
  /** Starts a step. Call `finish` before the next `begin`. */
  begin(label: string): void
  /** Closes the current step; a non-empty `detail` follows the label in parentheses. */
  finish(verdict: Verdict, detail?: string): void
  notice(tone: Tone, message: string): void
}

export const Verdict: Readonly<{
  Passed: 'passed'
  Warning: 'warning'
  Failed: 'failed'
  ActionRequired: 'action-required'
  Skipped: 'skipped'
  Info: 'info'
}>

export const Tone: Readonly<{
  Title: 'title'
  Muted: 'muted'
  Info: 'info'
  Success: 'success'
  Warning: 'warning'
  Error: 'error'
}>

export function renderStatus(verdict: Verdict, message: string, options?: ConsoleOptions): string
export function renderReport(input: ReportInput, options?: RenderOptions): string
export function renderGithubAnnotations(
  input: ReportInput,
  options?: AnnotationOptions,
): string
/** `options.width` cuts a long source line to a window around the underlined span. */
export function renderError(input: ErrorBlockInput, options?: RenderOptions): string
export function renderDiff(input: DiffInput, options?: ConsoleOptions): string
export function renderTable(input: TableInput, options?: ConsoleOptions): string
export function renderKeyValues(input: KeyValuesInput, options?: ConsoleOptions): string
export function createProgress(options?: ProgressOptions): RunemarkProgress
export function createTasks(options?: ProgressOptions): RunemarkTasks
