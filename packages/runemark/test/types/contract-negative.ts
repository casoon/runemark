import {
  type AnnotationOptions,
  type CellInput,
  type ColorMode,
  type ColumnInput,
  type ConsoleOptions,
  type DetailLevel,
  type DiffInput,
  type FindingInput,
  type KeyValuesInput,
  type LocationInput,
  type MetricInput,
  type ProgressMode,
  type ProgressOptions,
  type ReportInput,
  RunemarkConsole,
  RunemarkProgress,
  RunemarkTasks,
  type SourceExcerptInput,
  type SymbolTheme,
  type TableInput,
  type Tone,
  type Verdict,
  type VocabularyInput,
  renderGithubAnnotations,
} from '../..'

// @ts-expect-error Invalid color mode literal
const _invalidColor: ColorMode = 'rainbow'

// @ts-expect-error Invalid symbol theme literal
const _invalidSymbols: SymbolTheme = 'emoji'

// @ts-expect-error Invalid progress mode literal
const _invalidProgressMode: ProgressMode = 'sometimes'

// @ts-expect-error Invalid detail level literal
const _invalidDetailLevel: DetailLevel = 'extreme'

// @ts-expect-error Invalid tone literal
const _invalidTone: Tone = 'critical'

// @ts-expect-error Invalid verdict literal
const _invalidVerdict: Verdict = 'exceptional'

const _invalidFinding: FindingInput = {
  message: 'bad confidence',
  // @ts-expect-error Invalid confidence literal
  confidence: 'ultra_high',
}

const _invalidMetric: MetricInput = {
  key: 'Errors',
  value: '0',
  // @ts-expect-error Invalid metric trend literal
  trend: 'upward',
}

const _invalidLocation: LocationInput = {
  // @ts-expect-error Invalid location kind literal
  kind: 'database',
  value: 'users',
}

const _invalidDiff: DiffInput = {
  // @ts-expect-error Invalid file action literal
  changes: [{ action: 'copied', path: 'src/lib.rs' }],
}

const _invalidSchemaVersion: ReportInput = {
  // @ts-expect-error Unsupported schemaVersion literal (only 1 allowed)
  schemaVersion: 2,
  title: 'Future',
  verdict: 'passed',
}

// @ts-expect-error Missing required field 'verdict'
const _missingVerdict: ReportInput = {
  title: 'Missing verdict',
}

// @ts-expect-error Missing required field 'title'
const _missingTitle: ReportInput = {
  verdict: 'passed',
}

const _unknownProp: ReportInput = {
  title: 'Extra',
  verdict: 'passed',
  // @ts-expect-error Extra undeclared property 'unknownProp' on ReportInput
  unknownProp: 42,
}

// @ts-expect-error Progress constructor does not accept undeclared option 'total'
new RunemarkProgress({ total: 10 })

// @ts-expect-error Console constructor does not accept unknown options
new RunemarkConsole({ unknown: true })

// @ts-expect-error Progress always writes to stderr and takes no stream option
new RunemarkProgress({ stream: 'stderr' })

// @ts-expect-error Invalid stream literal
new RunemarkConsole({ stream: 'stdin' })

// @ts-expect-error Unknown vocabulary kind
const _invalidVocabularyKind: VocabularyInput = { kind: 'unknown' }

// @ts-expect-error 'baseline' needs a string value
const _missingVocabularyValue: VocabularyInput = { kind: 'baseline' }

// @ts-expect-error 'truncated' takes a number, not a string
const _wrongVocabularyValue: VocabularyInput = { kind: 'truncated', value: '50' }

const _invalidThreshold: ReportInput = {
  title: 'T',
  verdict: 'passed',
  // @ts-expect-error `true` is not a threshold; use a number or false
  topIssuesThreshold: true,
}

// @ts-expect-error Only left and right alignment exist
const _invalidAlign: ColumnInput = { align: 'center' }

// @ts-expect-error A cell needs its text
const _cellWithoutText: CellInput = { tone: 'info' }

// @ts-expect-error A table needs its rows
const _tableWithoutRows: TableInput = { columns: [{ title: 'A' }] }

const _invalidCellTone: TableInput = {
  // @ts-expect-error Unknown tone
  rows: [[{ text: 'a', tone: 'loud' }]],
}

// @ts-expect-error A key-value entry needs its value
const _entryWithoutValue: KeyValuesInput = { entries: [{ key: 'k' }] }

// @ts-expect-error The width of a rule is a number
new RunemarkConsole().rule('40')

// @ts-expect-error A step needs a label
new RunemarkTasks().begin()

// @ts-expect-error Unknown verdict
new RunemarkTasks().finish('great')

// @ts-expect-error A source excerpt needs its text
const _sourceWithoutText: SourceExcerptInput = { line: 1 }

// @ts-expect-error The line number is a number
const _sourceLineString: SourceExcerptInput = { line: '1', text: 'x' }

// @ts-expect-error Annotations have no colour option
renderGithubAnnotations({ title: 'T', verdict: 'passed' }, { color: 'never' })

// @ts-expect-error `groups` is a boolean
const _annotationGroups: AnnotationOptions = { groups: 'yes' }
