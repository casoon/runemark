import {
  type AnnotationOptions,
  type BadgeInput,
  type CellInput,
  type ColumnInput,
  type ColorMode,
  type ConsoleOptions,
  type DetailLevel,
  type DiffInput,
  type ErrorBlockInput,
  type FindingGroupInput,
  type FindingInput,
  type KeyValuesInput,
  type LocationInput,
  type MetricInput,
  type NextStepInput,
  type ProgressMode,
  type ProgressOptions,
  type RenderOptions,
  type ReportInput,
  RunemarkConsole,
  RunemarkProgress,
  RunemarkReport,
  RunemarkTasks,
  type ScopeNoteInput,
  type SourceExcerptInput,
  type SymbolTheme,
  type TableInput,
  Tone,
  type Tone as ToneType,
  Verdict,
  type Verdict as VerdictType,
  type VocabularyInput,
  type Writable,
  createProgress,
  createTasks,
  renderDiff,
  renderError,
  renderGithubAnnotations,
  renderKeyValues,
  renderReport,
  renderStatus,
  renderTable,
} from '../..'

// 1. Types & Enums
const colorMode: ColorMode = 'auto'
const symbolTheme: SymbolTheme = 'unicode'
const progressMode: ProgressMode = 'always'
const detailLevel: DetailLevel = 'compact'
const tone: ToneType = Tone.Info
const verdict: VerdictType = Verdict.Passed

// 2. ConsoleOptions & RenderOptions
const consoleOpts: ConsoleOptions = {
  color: colorMode,
  symbols: symbolTheme,
  isTerminal: true,
  stream: 'stderr',
}

const renderOpts: RenderOptions = {
  ...consoleOpts,
  width: 80,
}

// 3. RunemarkConsole
const console = new RunemarkConsole(consoleOpts)
const painted: string = console.render(tone, 'message')
const verdictRendered: string = console.renderVerdict(verdict, 'all good')
const titleStr: string = console.title('Title')
const mutedStr: string = console.muted('Muted')
const infoStr: string = console.info('Info')
const successStr: string = console.success('Success')
const warningStr: string = console.warning('Warning')
const errorStr: string = console.error('Error')

const mockStream: Writable = {
  write: (_text: string) => true,
}
console.write(tone, 'msg', mockStream)
console.writeInfo('info', mockStream)
console.writeSuccess('success', mockStream)
console.writeWarning('warning', mockStream)
console.writeError('error', mockStream)

// 4. ReportInput and RunemarkReport
const location: LocationInput = {
  kind: 'file',
  value: 'src/lib.rs',
  line: 42,
  column: 10,
}

const badge: BadgeInput = {
  label: 'auto-fix',
  tone: Tone.Success,
}

const finding: FindingInput = {
  message: 'Unexpected token',
  tone: Tone.Warning,
  location,
  ruleId: 'syntax/token',
  remedy: 'Remove token',
  confidence: 'high',
  badge,
}

const group: FindingGroupInput = {
  title: 'Parser findings',
  findings: [finding],
  totalCount: 1,
  advisory: false,
}

const metric: MetricInput = {
  key: 'Coverage',
  value: '95%',
  tone: Tone.Success,
  trend: 'positive',
  delta: '+2%',
}

const nextStep: NextStepInput = {
  text: 'Run formatter',
  command: 'cargo fmt',
}

const scopeNote: ScopeNoteInput = { heading: 'Scope', items: ['src only'] }

const vocabulary: VocabularyInput[] = [
  { kind: 'dry-run' },
  { kind: 'empty-state', value: 'Nothing to report' },
  { kind: 'baseline', value: 'main' },
  { kind: 'truncated', value: 50 },
]

const reportInput: ReportInput = {
  schemaVersion: 1,
  title: 'Audit report',
  verdict: Verdict.Warning,
  metrics: [metric],
  groups: [group],
  nextSteps: [nextStep],
  scopeNotes: [scopeNote],
  vocabulary,
  topIssuesThreshold: 20,
  labels: { nextSteps: 'Weiter:', moreFindings: '... {count} weitere' },
  detailLevel,
  maxCompactSamples: 3,
}

const report = new RunemarkReport(reportInput)
const renderedReport: string = report.render(renderOpts)
const annotationOpts: AnnotationOptions = { groups: true }
const annotations: string = report.renderGithubAnnotations(annotationOpts)
const annotationsNoOptions: string = renderGithubAnnotations(reportInput)

// 5. Progress
const progressOpts: ProgressOptions = {
  mode: progressMode,
  isTerminal: false,
}
const progress = new RunemarkProgress(progressOpts)
progress.start(10, 'Processing')
progress.advance(5, 'Halfway')
progress.notice(Tone.Info, 'Still working')
progress.finish(Verdict.Passed, 'Done')

const progressCreated = createProgress(progressOpts)
progressCreated.start(1, 'Task')

const tasks: RunemarkTasks = createTasks(progressOpts)
tasks.begin('Build')
tasks.finish(Verdict.Passed, '3 crates')
tasks.begin('Test')
tasks.notice(Tone.Warning, 'Flaky')
tasks.finish(Verdict.Failed)

// 6. Stateless helpers
const statusOut: string = renderStatus(verdict, 'Ready', consoleOpts)
const reportOut: string = renderReport(reportInput, renderOpts)

const errorInput: ErrorBlockInput = {
  heading: 'Build failed',
  explanation: 'Missing dependency',
  remedy: 'Run install',
  commands: ['npm install'],
}
const errorOut: string = renderError(errorInput, consoleOpts)

const sourceInput: SourceExcerptInput = {
  line: 12,
  text: 'retries = "three"',
  column: 11,
  length: 7,
  note: 'expected an integer',
}
const sourceOut: string = renderError({ heading: 'Invalid config', source: sourceInput }, renderOpts)
const sourceMinimal: SourceExcerptInput = { line: 1, text: 'x' }

const diffInput: DiffInput = {
  changes: [
    { action: 'added', path: 'new.txt' },
    { action: 'modified', path: 'main.rs', delta: '+1 -1' },
    { action: 'deleted', path: 'old.txt' },
    { action: 'renamed', path: 'src/renamed.rs' },
  ],
}
const diffOut: string = renderDiff(diffInput, consoleOpts)

const column: ColumnInput = { title: 'Size', align: 'right' }
const cell: CellInput = { text: 'locked', tone: 'warning', badge: { label: 'new' } }
const tableInput: TableInput = {
  columns: [{ title: 'Name' }, column],
  rows: [['a.txt', '1 KB'], ['b.txt', cell], [cell]],
}
const tableOut: string = renderTable(tableInput, consoleOpts)
const tableNoColumns: string = renderTable({ rows: [['x']] })

const keyValuesInput: KeyValuesInput = {
  entries: [{ key: 'Title', value: 'Plan' }, { key: 'State', value: 'ok', tone: Tone.Success }],
}
const keyValuesOut: string = renderKeyValues(keyValuesInput, consoleOpts)

const ruleOut: string = console.rule(40)
console.writeRule(40)
console.writeRule(40, { write: () => true })

void [
  painted,
  tableOut,
  tableNoColumns,
  keyValuesOut,
  ruleOut,
  verdictRendered,
  titleStr,
  mutedStr,
  infoStr,
  successStr,
  warningStr,
  errorStr,
  renderedReport,
  statusOut,
  reportOut,
  errorOut,
  diffOut,
]
