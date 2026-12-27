import assert from 'node:assert/strict'
import { spawnSync } from 'node:child_process'
import test from 'node:test'
import { fileURLToPath } from 'node:url'

import {
  RunemarkConsole,
  RunemarkProgress,
  RunemarkReport,
  RunemarkTasks,
  Verdict,
  createProgress,
  createTasks,
  renderDiff,
  renderError,
  renderGithubAnnotations,
  renderKeyValues,
  renderReport,
  renderTable,
} from '../index.cjs'

const plain = { color: 'never', symbols: 'ascii', isTerminal: false }

test('console exposes render and write as separate operations', () => {
  const console = new RunemarkConsole(plain)
  const writes = []
  const stream = { write: (value) => writes.push(value) }

  assert.equal(console.success('Build completed'), 'Build completed')
  console.writeWarning('Review configuration', stream)
  assert.deepEqual(writes, ['Review configuration\n'])
})

test('report accepts a versioned object contract and renders plain output', () => {
  const report = new RunemarkReport({
    schemaVersion: 1,
    title: 'Project analysis',
    verdict: Verdict.Warning,
    metrics: [{ key: 'Issues', value: '1', tone: 'warning' }],
    groups: [{
      title: 'Code quality',
      findings: [{ message: 'src/index.ts contains 1,420 lines', ruleId: 'maintainability/file-size' }],
    }],
  })

  const output = report.render({ ...plain, width: 80 })

  assert.match(output, /^\[WARN\] Project analysis/m)
  assert.match(output, /Issues: 1/)
  assert.match(output, /maintainability\/file-size/)
})

test('report rejects unsupported schema versions at the native boundary', () => {
  assert.throws(
    () => new RunemarkReport({ schemaVersion: 2, title: 'Future report', verdict: Verdict.Info }),
    /unsupported ReportInput schemaVersion/,
  )
})

test('progress can be used without terminal output', () => {
  const progress = new RunemarkProgress({ mode: 'never', ...plain })

  progress.start(2, 'Checking files')
  progress.advance(2, 'Files checked')
  progress.finish(Verdict.Passed, 'Complete')
})

test('progress respects explicit isTerminal override for all combinations', () => {
  for (const isTerminal of [true, false]) {
    for (const mode of ['never', 'always', 'auto']) {
      const p = new RunemarkProgress({ mode, isTerminal, color: 'never' })
      assert.ok(p)
    }
  }
})

test('terminal escape sequences and disallowed URL schemes are safely neutralized', () => {
  const console = new RunemarkConsole({ color: 'never', isTerminal: false })
  const neutralized = console.info('Untrusted: \x1b[31mRed\x1b[0m\x07')
  assert.equal(neutralized, 'Untrusted: ^[[31mRed^[[0m^G')

  const report = new RunemarkReport({
    schemaVersion: 1,
    title: 'Security check',
    verdict: Verdict.Passed,
    groups: [{
      title: 'Links',
      findings: [{
        message: 'Malicious link',
        location: { kind: 'url', value: 'javascript:alert(1)' },
      }],
    }],
  })
  const rendered = report.render({ color: 'always', isTerminal: true })
  assert.ok(!rendered.includes('\x1b]8;;'), 'Must not create OSC 8 link for javascript: scheme')
})

test('hyperlinks is independent of colour and unset keeps the default', () => {
  const report = new RunemarkReport({
    title: 'Links',
    verdict: Verdict.Passed,
    groups: [{
      title: 'Pages',
      findings: [{ message: 'Slow', location: { kind: 'url', value: 'https://example.com/a' } }],
    }],
  })
  const osc8 = /\x1b\]8;;https:\/\/example\.com\/a\x1b\\/
  const colour = { color: 'always', isTerminal: true }

  assert.match(report.render(colour), osc8)
  assert.equal(report.render({ ...colour, hyperlinks: undefined }), report.render(colour))
  assert.doesNotMatch(report.render({ color: 'never', isTerminal: false }), /\x1b\]8;;/)

  const linkOnly = report.render({ color: 'never', isTerminal: false, hyperlinks: true })
  assert.match(linkOnly, osc8)
  assert.ok(!/\x1b\[\d/.test(linkOnly), 'no colour codes when color is never')

  const coloured = report.render({ ...colour, hyperlinks: true })
  assert.match(coloured, osc8)
  assert.ok(!coloured.includes('\x1b]8;;\x1b\\\x1b]8;;'), 'no link around nothing')
  assert.ok(!coloured.includes('\x1b]8;;\x1b\\' + '\x1b]8;;\x1b\\'))

  const noLinks = report.render({ ...colour, hyperlinks: false })
  assert.doesNotMatch(noLinks, /\x1b\]8;;/)
  assert.match(noLinks, /\x1b\[\d/)

  assert.throws(() => report.render({ hyperlinks: 'yes' }), /hyperlinks/)
})

test('error and diff renderers use the same native presentation core', () => {
  assert.match(
    renderError({ heading: 'Missing browser', commands: ['auditmysite browser install'] }, plain),
    /^\[FAIL\] Missing browser/m,
  )
  assert.equal(
    renderDiff({ changes: [{ action: 'added', path: 'src/report.ts' }] }, plain),
    '  + CREATE src/report.ts\n',
  )
})

test('a metric verdict is legible without colour', () => {
  // The gap this pins: a metric carried a tone and nothing else, and a tone is
  // nothing in a pipe or under NO_COLOR — "Errors: 3" read exactly like a
  // clean count. The Rust core gained the verdict in 0.6.0; Node did not get
  // it until 0.8.1.
  const report = new RunemarkReport({
    schemaVersion: 1,
    title: 'Audit',
    verdict: Verdict.Failed,
    metrics: [
      { key: 'Errors', value: '3', verdict: Verdict.Failed },
      { key: 'Warnings', value: '0', verdict: Verdict.Passed },
    ],
  })

  const output = report.render({ ...plain, width: 80 })

  assert.match(output, /\[FAIL\] Errors: 3/)
  assert.match(output, /\[OK\] Warnings: 0/)
})

test('a metric verdict rejects a value that is not one', () => {
  assert.throws(
    () =>
      new RunemarkReport({
        schemaVersion: 1,
        title: 'Audit',
        verdict: Verdict.Warning,
        metrics: [{ key: 'Errors', value: '3', verdict: 'catastrophic' }],
      }).render(plain),
    /verdict/,
  )
})

test('an explicit tone still wins over the verdict it was given', () => {
  const report = new RunemarkReport({
    schemaVersion: 1,
    title: 'Audit',
    verdict: Verdict.Warning,
    metrics: [{ key: 'Errors', value: '3', verdict: Verdict.Failed, tone: 'muted' }],
  })

  // The symbol comes from the verdict either way; only the colour is the
  // tone's, and plain output cannot show it.
  assert.match(report.render({ ...plain, width: 80 }), /\[FAIL\] Errors: 3/)
})

test('metric trend is validated with and without a delta', () => {
  const render = (metric) =>
    renderReport({ schemaVersion: 1, title: 'T', verdict: Verdict.Passed, metrics: [metric] }, plain)

  assert.throws(() => render({ key: 'k', value: 'v', trend: 'bogus' }), /invalid metric trend: bogus/)
  assert.throws(
    () => render({ key: 'k', value: 'v', trend: 'bogus', delta: '+1' }),
    /invalid metric trend: bogus/,
  )
  // A valid trend without a delta renders no delta text.
  assert.match(render({ key: 'k', value: 'v', trend: 'positive' }), /^ {2}k: v$/m)
  assert.match(render({ key: 'k', value: 'v', trend: 'positive', delta: '+1' }), /k: v \(\+1\)/)
})

test('stream selects what auto checks, and an explicit isTerminal wins', () => {
  const noColor = process.env.NO_COLOR
  delete process.env.NO_COLOR
  try {
    for (const stream of [undefined, 'stdout', 'stderr']) {
      const options = { color: 'auto', stream, isTerminal: true }
      assert.match(new RunemarkConsole(options).error('x'), /\x1b\[/)
      assert.match(renderError({ heading: 'x' }, options), /\x1b\[/)
      assert.match(renderDiff({ changes: [{ action: 'added', path: 'a' }] }, options), /\x1b\[/)
      assert.match(renderReport({ title: 'T', verdict: Verdict.Failed }, options), /\x1b\[/)

      const off = { color: 'auto', stream, isTerminal: false }
      assert.equal(new RunemarkConsole(off).error('x'), 'x')
    }
  } finally {
    if (noColor !== undefined) process.env.NO_COLOR = noColor
  }
})

test('stream rejects a value that is not stdout or stderr', () => {
  assert.throws(() => new RunemarkConsole({ stream: 'stdin' }), /invalid stream: stdin/)
  assert.throws(() => renderError({ heading: 'x' }, { stream: 'file' }), /invalid stream: file/)
  assert.throws(() => renderDiff({ changes: [] }, { stream: 'file' }), /invalid stream: file/)
  assert.throws(
    () => renderReport({ title: 'T', verdict: Verdict.Passed }, { stream: 'file' }),
    /invalid stream: file/,
  )
})

const sampleFindings = (count) =>
  Array.from({ length: count }, (_, index) => ({
    message: `Finding ${index + 1}`,
    ruleId: `rule/${index + 1}`,
    remedy: `Fix ${index + 1}`,
    location: { kind: 'file', value: 'a.rs', line: index + 1 },
  }))

const reportWith = (group, extra = {}) => ({
  schemaVersion: 1,
  title: 'T',
  verdict: Verdict.Warning,
  groups: [{ title: 'G', ...group }],
  ...extra,
})

test('compact level samples findings, detailed level shows every remedy', () => {
  const input = reportWith({ findings: sampleFindings(5) })
  const compact = renderReport(input, plain)
  assert.match(compact, /Finding 3/)
  assert.doesNotMatch(compact, /Finding 4/)
  assert.doesNotMatch(compact, /Remedy:/)
  assert.match(compact, /\.\.\. 2 more finding\(s\)/)

  const detailed = renderReport({ ...input, detailLevel: 'detailed' }, plain)
  assert.match(detailed, /Finding 5/)
  assert.match(detailed, /Remedy: Fix 5/)
  assert.doesNotMatch(detailed, /more finding\(s\)/)
})

test('detailsHint defaults, replaces the hint or drops it', () => {
  const render = (extra = {}) =>
    renderReport(reportWith({ findings: sampleFindings(5) }, extra), plain)

  assert.match(render(), /\.\.\. 2 more finding\(s\) \(use --details to view all\)\n/)
  assert.match(render({ detailsHint: 'use --verbose' }), /\.\.\. 2 more finding\(s\) \(use --verbose\)\n/)
  assert.match(render({ detailsHint: false }), /\.\.\. 2 more finding\(s\)\n/)
  assert.doesNotMatch(render({ detailsHint: false }), /use --details/)
  assert.throws(() => render({ detailsHint: true }), /invalid detailsHint: true/)
  assert.throws(() => render({ detailsHint: 3 }), /detailsHint/)
})

test('labels replace the given texts and keep the other defaults', () => {
  const render = (labels) =>
    renderReport(
      reportWith({ findings: sampleFindings(5) }, { labels, nextSteps: [{ text: 'Go' }] }),
      plain,
    )

  assert.equal(render({}), render(undefined))
  const output = render({ nextSteps: 'Nächste Schritte:' })
  assert.match(output, /^Nächste Schritte:$/m)
  assert.match(output, /\.\.\. 2 more finding\(s\)/)
  assert.match(render({ moreFindings: '{count} weitere' }), /^  2 weitere \(use --details to view all\)$/m)
  assert.throws(() => render({ nextSteps: 3 }))
})

test('maxCompactSamples bounds the compact sample', () => {
  const output = renderReport(reportWith({ findings: sampleFindings(5) }, { maxCompactSamples: 1 }), plain)
  assert.match(output, /Finding 1/)
  assert.doesNotMatch(output, /Finding 2/)
  assert.match(output, /\.\.\. 4 more finding\(s\)/)
})

test('totalCount and advisory shape the group heading', () => {
  const counted = renderReport(reportWith({ findings: sampleFindings(2), totalCount: 10 }), plain)
  assert.match(counted, /^\* G \(10\)$/m)
  assert.match(counted, /\.\.\. 8 more finding\(s\)/)

  const advisory = renderReport(reportWith({ findings: sampleFindings(1), advisory: true }), plain)
  assert.match(advisory, /^\* G \(1\) \[advisory\]$/m)
})

test('symbols selects the unicode or ascii theme', () => {
  const input = reportWith({ findings: sampleFindings(1) })
  assert.match(renderReport(input, { ...plain, symbols: 'ascii' }), /^\[WARN\] T/)
  assert.match(renderReport(input, { ...plain, symbols: 'unicode' }), /^⚠ T/)
})

test('width stacks metrics and wraps long messages', () => {
  const input = {
    schemaVersion: 1,
    title: 'T',
    verdict: Verdict.Passed,
    metrics: [
      { key: 'Alpha', value: '1' },
      { key: 'Beta', value: '2' },
      { key: 'Gamma', value: '3' },
    ],
    groups: [{ title: 'G', findings: [{ message: 'word '.repeat(20).trim(), tone: 'info' }] }],
  }

  const wide = renderReport(input, plain)
  assert.match(wide, /^ {2}Alpha: 1 {3}Beta: 2 {3}Gamma: 3$/m)

  const narrow = renderReport(input, { ...plain, width: 30 })
  assert.match(narrow, /^ {2}Beta: 2$/m)
  for (const line of narrow.split('\n')) {
    assert.ok(line.length <= 30, `line exceeds width: ${line}`)
  }
})

test('a finding and a badge without a tone use warning and info', () => {
  const colour = { color: 'always', symbols: 'ascii', isTerminal: true }
  const render = (finding) => renderReport(reportWith({ findings: [finding] }), colour)

  assert.equal(
    render({ message: 'm', badge: { label: 'b' } }),
    render({ message: 'm', tone: 'warning', badge: { label: 'b', tone: 'info' } }),
  )
  assert.notEqual(render({ message: 'm' }), render({ message: 'm', tone: 'error' }))
})

test('renderError renders explanation, remedy and commands', () => {
  assert.equal(
    renderError(
      {
        heading: 'Browser executable not found',
        explanation: 'The audit needs a local browser.',
        remedy: 'Install one:',
        commands: ['npx playwright install chromium', 'npx playwright --version'],
      },
      plain,
    ),
    '[FAIL] Browser executable not found\n' +
      '  The audit needs a local browser.\n\n' +
      '  Remedy: Install one:\n\n' +
      '  $ npx playwright install chromium\n' +
      '  $ npx playwright --version\n',
  )
})

test('renderDiff renders every action and a delta', () => {
  assert.equal(
    renderDiff(
      {
        changes: [
          { action: 'added', path: 'a.json' },
          { action: 'modified', path: 'b.ts', delta: '+18 -4' },
          { action: 'deleted', path: 'c.ts' },
          { action: 'renamed', path: 'd.ts -> e.ts' },
        ],
      },
      plain,
    ),
    '  + CREATE a.json\n' +
      '  ~ UPDATE b.ts (+18 -4)\n' +
      '  - DELETE c.ts\n' +
      '  -> RENAME d.ts -> e.ts\n',
  )
})

test('the native boundary rejects invalid enum values at runtime', () => {
  const report = (extra) => () =>
    renderReport({ schemaVersion: 1, title: 'T', verdict: Verdict.Passed, ...extra }, plain)
  const finding = (extra) =>
    report({ groups: [{ title: 'G', findings: [{ message: 'm', ...extra }] }] })
  const minimal = { title: 'T', verdict: Verdict.Passed }

  assert.throws(() => renderReport(minimal, { color: 'rainbow' }), /invalid color mode: rainbow/)
  assert.throws(() => renderReport(minimal, { symbols: 'emoji' }), /invalid symbol theme: emoji/)
  assert.throws(() => new RunemarkProgress({ mode: 'sometimes' }), /invalid progress mode: sometimes/)
  assert.throws(report({ detailLevel: 'extreme' }), /invalid detail level: extreme/)
  assert.throws(finding({ tone: 'critical' }), /invalid tone: critical/)
  assert.throws(finding({ confidence: 'ultra' }), /invalid confidence: ultra/)
  assert.throws(finding({ badge: { label: 'b', tone: 'critical' } }), /invalid tone: critical/)
  assert.throws(
    finding({ location: { kind: 'database', value: 'users' } }),
    /invalid location kind: database/,
  )
  assert.throws(
    () => renderDiff({ changes: [{ action: 'copied', path: 'a' }] }, plain),
    /invalid file action: copied/,
  )
  assert.throws(() => new RunemarkConsole(plain).render('critical', 'x'), /invalid tone: critical/)
})

test('numbers that do not fit a u32 throw and name the field', () => {
  const location = (extra) =>
    renderReport(
      reportWith({ findings: [{ message: 'm', location: { kind: 'file', value: 'a.rs', ...extra } }] }),
      plain,
    )

  assert.throws(() => location({ line: -1 }), /invalid location\.line: -1/)
  assert.throws(() => location({ line: 1.5 }), /invalid location\.line: 1\.5/)
  assert.throws(() => location({ line: 2 ** 32 }), /invalid location\.line/)
  assert.throws(() => location({ line: Number.NaN }), /invalid location\.line/)
  assert.throws(() => location({ line: 1, column: -3 }), /invalid location\.column: -3/)
  assert.match(location({ line: 4294967295 }), /a\.rs:4294967295/)

  assert.throws(() => renderReport(reportWith({ totalCount: -1 }), plain), /invalid totalCount/)
  assert.throws(
    () => renderReport(reportWith({}, { maxCompactSamples: 2 ** 40 }), plain),
    /invalid maxCompactSamples/,
  )
  assert.throws(() => renderReport(reportWith({}), { ...plain, width: -80 }), /invalid width: -80/)
  assert.throws(
    () => renderReport({ schemaVersion: 2 ** 32 + 1, title: 'T', verdict: Verdict.Passed }, plain),
    /unsupported ReportInput schemaVersion/,
  )

  const progress = new RunemarkProgress({ mode: 'never', ...plain })
  assert.throws(() => progress.start(2 ** 40, 'x'), /invalid total/)
  assert.throws(() => progress.advance(-1, 'x'), /invalid position/)
})

test('location.column without line is rejected instead of dropped', () => {
  assert.throws(
    () =>
      renderReport(
        reportWith({ findings: [{ message: 'm', location: { kind: 'file', value: 'a.rs', column: 4 } }] }),
        plain,
      ),
    /location\.column requires location\.line/,
  )
})

// Progress writes to the process's stderr outside JavaScript, so a child
// process is the only way to read what it wrote.
function progressStderr(mode) {
  const loader = fileURLToPath(new URL('../index.cjs', import.meta.url))
  const script = `
    const { createProgress, Verdict } = require(${JSON.stringify(loader)})
    const progress = createProgress({ mode: ${JSON.stringify(mode)}, color: 'never', symbols: 'ascii', isTerminal: false })
    progress.start(2, 'Checking pages')
    progress.notice('warning', 'Slow page')
    progress.advance(2, 'Checked pages')
    progress.finish(Verdict.Passed, 'Audit complete')
  `
  const child = spawnSync(process.execPath, ['-e', script], { encoding: 'utf8' })
  assert.equal(child.status, 0, child.stderr)
  assert.equal(child.stdout, '')
  return child.stderr
}

test('progress notice and finish write line-oriented output to stderr', () => {
  assert.equal(progressStderr('always'), 'Checking pages (0/2)\nSlow page\n[OK] Audit complete\n')
  assert.equal(progressStderr('never'), '')
})

test('createProgress returns a progress with the full lifecycle', () => {
  const progress = createProgress({ mode: 'never', ...plain })
  assert.ok(progress instanceof RunemarkProgress)
  progress.start(1, 'Task')
  progress.notice('info', 'Note')
  progress.advance(1, 'Task done')
  progress.finish(Verdict.Passed, 'Done')
  assert.throws(() => progress.notice('critical', 'x'), /invalid tone: critical/)
  assert.throws(() => progress.finish('catastrophic', 'x'), /invalid verdict: catastrophic/)
})

test('scopeNotes and vocabulary render under the verdict line', () => {
  const output = renderReport(
    {
      schemaVersion: 1,
      title: 'T',
      verdict: Verdict.Warning,
      scopeNotes: [{ heading: 'Scope', items: ['src only', 'no history'] }],
      vocabulary: [
        { kind: 'dry-run' },
        { kind: 'baseline', value: 'main' },
        { kind: 'empty-state', value: 'Nothing new' },
        { kind: 'truncated', value: 50 },
      ],
    },
    plain,
  )

  assert.equal(
    output,
    '[WARN] T\n' +
      '  [DRY-RUN] • Baseline: main • Nothing new • Truncated at 50\n' +
      '  Scope: src only, no history\n\n',
  )
})

test('vocabulary rejects an unknown kind and a payload that does not fit it', () => {
  const render = (entry) => () =>
    renderReport({ title: 'T', verdict: Verdict.Passed, vocabulary: [entry] }, plain)

  assert.throws(render({ kind: 'unknown' }), /invalid vocabulary kind: unknown/)
  assert.throws(render({ kind: 'baseline' }), /vocabulary kind baseline needs a string value/)
  assert.throws(render({ kind: 'empty-state' }), /vocabulary kind empty-state needs a string value/)
  assert.throws(render({ kind: 'truncated', value: 'x' }), /vocabulary kind truncated needs a number value/)
  assert.throws(render({ kind: 'truncated', value: -1 }), /invalid vocabulary value: -1/)
  assert.throws(render({ kind: 'dry-run', value: 'x' }), /vocabulary kind dry-run needs no value/)
})

test('topIssuesThreshold defaults to 20, accepts a number and false turns it off', () => {
  const findings = Array.from({ length: 20 }, (_, index) => ({
    message: `Finding ${index}`,
    ruleId: `rule/${index % 2}`,
  }))
  const render = (extra) =>
    renderReport(
      { title: 'T', verdict: Verdict.Warning, groups: [{ title: 'G', findings }], ...extra },
      plain,
    )

  assert.match(render({}), /Top issue rules:/)
  assert.match(render({ topIssuesThreshold: 20 }), /Top issue rules:/)
  assert.doesNotMatch(render({ topIssuesThreshold: 21 }), /Top issue rules:/)
  assert.doesNotMatch(render({ topIssuesThreshold: false }), /Top issue rules:/)
  assert.match(render({ topIssuesThreshold: 1 }), /Top issue rules:/)

  assert.throws(() => render({ topIssuesThreshold: true }), /invalid topIssuesThreshold: true/)
  assert.throws(() => render({ topIssuesThreshold: -1 }), /invalid topIssuesThreshold: -1/)
  assert.throws(() => render({ topIssuesThreshold: 'many' }), /topIssuesThreshold/)
})

test('renderTable aligns columns and accepts plain strings or cell objects', () => {
  assert.equal(
    renderTable(
      {
        columns: [{ title: 'Name' }, { title: 'Size', align: 'right' }],
        rows: [
          ['a.txt', '1 KB'],
          ['b.txt', { text: '12 KB', badge: { label: 'new' } }],
        ],
      },
      plain,
    ),
    'Name          Size\na.txt         1 KB\nb.txt  12 KB [new]\n',
  )
  assert.equal(renderTable({ rows: [['a', 'b'], ['cc']] }, plain), 'a   b\ncc\n')
  assert.equal(renderTable({ rows: [] }, plain), '')
  assert.match(
    renderTable({ rows: [[{ text: 'x', tone: 'error' }]] }, { color: 'always', isTerminal: true }),
    /\x1b\[/,
  )
})

test('renderTable rejects invalid align, tone and badge input at the boundary', () => {
  assert.throws(
    () => renderTable({ columns: [{ align: 'center' }], rows: [] }, plain),
    /invalid align: center/,
  )
  assert.throws(
    () => renderTable({ rows: [[{ text: 'x', tone: 'loud' }]] }, plain),
    /invalid tone: loud/,
  )
  assert.throws(
    () => renderTable({ rows: [[{ text: 'x', badge: { label: 'b', tone: 'loud' } }]] }, plain),
    /invalid tone: loud/,
  )
  assert.throws(() => renderTable({ rows: [['x']] }, { stream: 'file' }), /invalid stream: file/)
})

test('renderKeyValues aligns values and validates tones', () => {
  assert.equal(
    renderKeyValues(
      { entries: [{ key: 'Title', value: 'Plan' }, { key: 'Id', value: '7', tone: 'success' }] },
      plain,
    ),
    'Title: Plan\nId:    7\n',
  )
  assert.equal(renderKeyValues({ entries: [] }, plain), '')
  assert.throws(
    () => renderKeyValues({ entries: [{ key: 'k', value: 'v', tone: 'loud' }] }, plain),
    /invalid tone: loud/,
  )
})

test('rule follows the symbol theme and writeRule appends a newline', () => {
  assert.equal(new RunemarkConsole(plain).rule(5), '-----')
  assert.equal(new RunemarkConsole({ ...plain, symbols: 'unicode' }).rule(3), '\u2500\u2500\u2500')
  assert.equal(new RunemarkConsole(plain).rule(0), '')

  const writes = []
  new RunemarkConsole(plain).writeRule(4, { write: (value) => writes.push(value) })
  assert.deepEqual(writes, ['----\n'])
})

test('rule width must be an integer from 0 to 4294967295', () => {
  const console = new RunemarkConsole(plain)
  for (const width of [-1, 1.5, 2 ** 32, Number.NaN, Number.POSITIVE_INFINITY]) {
    assert.throws(() => console.rule(width), /invalid width/, String(width))
  }
  assert.throws(() => console.rule('4'))
  assert.throws(() => console.rule())
})

// Tasks write to the process's stderr outside JavaScript, like progress.
function tasksStderr(mode, extra = '') {
  const loader = fileURLToPath(new URL('../index.cjs', import.meta.url))
  const script = `
    const { createTasks } = require(${JSON.stringify(loader)})
    const tasks = createTasks({ mode: ${JSON.stringify(mode)}, color: 'never', symbols: 'ascii', isTerminal: false })
    tasks.begin('Build')
    tasks.finish('passed', '3 crates')
    tasks.begin('Test')
    tasks.notice('warning', 'Flaky: retrying')
    tasks.finish('failed', '2 failed')
    tasks.begin('Deploy')
    tasks.finish('skipped')
    ${extra}
  `
  const child = spawnSync(process.execPath, ['-e', script], { encoding: 'utf8' })
  assert.equal(child.status, 0, child.stderr)
  assert.equal(child.stdout, '')
  return child.stderr
}

test('tasks write two lines per step to stderr, as the Rust plain sink does', () => {
  assert.equal(
    tasksStderr('always'),
    'Build...\n[OK] Build (3 crates)\nTest...\nFlaky: retrying\n[FAIL] Test (2 failed)\nDeploy...\n[SKIP] Deploy\n',
  )
  assert.equal(tasksStderr('never'), '')
})

test('createTasks returns tasks and validates tone, verdict and mode', () => {
  const tasks = createTasks({ mode: 'never', ...plain })
  assert.ok(tasks instanceof RunemarkTasks)
  tasks.begin('Task')
  tasks.notice('info', 'Note')
  tasks.finish('passed')
  assert.throws(() => tasks.notice('critical', 'x'), /invalid tone: critical/)
  assert.throws(() => tasks.finish('catastrophic', 'x'), /invalid verdict: catastrophic/)
  assert.throws(() => new RunemarkTasks({ mode: 'sometimes' }), /invalid progress mode: sometimes/)
})

test('renderError shows a source excerpt with a caret underline and a note', () => {
  const input = {
    heading: 'Invalid config',
    explanation: 'runemark.toml could not be parsed.',
    source: { line: 12, text: 'retries = "three"', column: 11, length: 7, note: 'expected an integer' },
    remedy: 'Use a number.',
  }
  assert.equal(
    renderError(input, plain),
    '[FAIL] Invalid config\n  runemark.toml could not be parsed.\n\n' +
      '  12 | retries = "three"\n     |           ^^^^^^^ expected an integer\n\n  Remedy: Use a number.\n',
  )
  assert.equal(
    renderError({ heading: 'H', source: { line: 3, text: 'name =' , note: 'unexpected end' } }, plain),
    '[FAIL] H\n\n  3 | name =\n    | unexpected end\n',
  )
})

test('renderError cuts a long source line to a window when given a width', () => {
  const long = 'alpha = 1, beta = 2, gamma = "three", delta = 4, epsilon = 5'
  const out = renderError(
    { heading: 'H', source: { line: 1, text: long, column: 31, length: 7 } },
    { ...plain, width: 24 },
  )
  assert.ok(out.includes('...'), out)
  assert.ok(out.split('\n').every((line) => line.length <= 24), out)
})

test('renderError rejects an invalid source excerpt at the boundary', () => {
  const source = (fields) => ({ heading: 'H', source: { line: 1, text: 'x', ...fields } })
  assert.throws(() => renderError(source({ length: 3 }), plain), /source.length requires source.column/)
  assert.throws(() => renderError(source({ line: -1 }), plain), /invalid source.line/)
  assert.throws(() => renderError(source({ column: 1.5 }), plain), /invalid source.column/)
  assert.throws(() => renderError(source({ line: undefined }), plain))
})

test('renderGithubAnnotations writes one workflow command per finding', () => {
  const input = {
    title: 'Lint',
    verdict: 'failed',
    groups: [
      {
        title: 'Style',
        findings: [
          {
            message: 'Unused import',
            tone: 'error',
            ruleId: 'no-unused',
            location: { kind: 'file', value: 'src/main.rs', line: 3, column: 5 },
          },
          { message: 'Consider a rename', tone: 'info' },
        ],
      },
    ],
  }
  const expected =
    '::error file=src/main.rs,line=3,col=5,title=no-unused::Unused import\n' +
    '::notice::Consider a rename\n'
  assert.equal(renderGithubAnnotations(input), expected)
  assert.equal(new RunemarkReport(input).renderGithubAnnotations(), expected)
  assert.equal(
    renderGithubAnnotations(input, { groups: true }),
    `::group::Style\n${expected}::endgroup::\n`,
  )
})

test('renderGithubAnnotations never injects a command or colour', () => {
  const out = renderGithubAnnotations({
    title: 'T',
    verdict: 'failed',
    groups: [
      { title: 'G', findings: [{ message: 'a\n::error::injected \x1b[31m', tone: 'error' }] },
    ],
  })
  assert.equal(out, '::error::a%0A::error::injected ^[[31m\n')
})

test('renderGithubAnnotations validates its input at the boundary', () => {
  const report = { title: 'T', verdict: 'passed' }
  assert.equal(renderGithubAnnotations(report), '')
  assert.throws(() => renderGithubAnnotations({ ...report, verdict: 'maybe' }), /invalid verdict/)
  assert.throws(() => renderGithubAnnotations(report, { groups: 'yes' }))
})
