---
title: Progress
description: A progress lifecycle for long-running work that keeps redirected output clean.
order: 5
---

A progress run has four steps: `start` with a total, `advance` with the current position, optional
notices, and `finish` with a verdict.

## Rust

`TerminalProgress` is always available. It draws a live bar only when the optional `progress`
feature (which adds `indicatif`) is enabled:

```sh
cargo add runemark --features progress
```

```rust
use runemark::{ColorMode, Console, ProgressMode, ProgressSink, TerminalProgress, Verdict};
use std::io::IsTerminal;

let progress = TerminalProgress::stderr(
    ProgressMode::Auto,
    Console::stderr(ColorMode::Auto),
    std::io::stderr().is_terminal(),
);
progress.start(10, "Auditing URLs");
progress.advance(1, "https://example.com");
progress.finish(Verdict::Passed, "Audit complete");
```

With the feature, `ProgressMode::Auto` shows a live bar in an interactive terminal and switches to
a compact, line-oriented lifecycle when output is redirected, so stdout stays clean for
machine-readable results. Without the feature, `TerminalProgress` always uses that lifecycle (or
nothing, for `ProgressMode::Never`). `PlainProgress` and `SilentProgress` implement the same
`ProgressSink` trait and need no feature either. The trait is sealed, so a function that accepts
any sink takes `&dyn ProgressSink` or a generic bound, and an application that wants different
behaviour wraps one of these.

`TerminalProgress::is_interactive` reports which of the two a sink ended up being. That is not
derivable from `ProgressMode`: `Auto` resolves against the stream the caller passed **and**
against `indicatif`'s own view of the terminal, which hides its output where `TERM` is unset
or `dumb`. A caller that prints its own lines during a run needs the answer — a live bar owns
the last line of the terminal, and writing into it corrupts the frame.

The Node package has no equivalent; `createProgress` makes the same decision internally.

## Steps

For staged workflows such as build, test and deploy, where a count towards a total does not
fit, `TerminalTasks` shows named steps one after the other. It follows the same conventions as
`TerminalProgress`: a `ProgressMode`, a `Console`, a `Verdict` per outcome, and standard error.

```rust
use runemark::{ColorMode, Console, ProgressMode, TaskSink, TerminalTasks, Verdict};
use std::io::IsTerminal;

let tasks = TerminalTasks::stderr(
    ProgressMode::Auto,
    Console::stderr(ColorMode::Auto),
    std::io::stderr().is_terminal(),
);
tasks.begin("Build");
tasks.finish(Verdict::Passed, "3 crates");
tasks.begin("Test");
tasks.finish(Verdict::Failed, "2 failed");
```

- **Interactive** (a terminal, with the `progress` feature): the active step shows a spinner,
  and each finished step stays on screen as its verdict line, such as `✔ Build (3 crates)`.
  `SymbolTheme::Ascii` gives an ASCII spinner and `[OK]` markers.
- **Pipe, CI, `TERM=dumb`, or without the feature:** two bounded lines per step, no cursor control
  and no ANSI unless the console enables colour:

```text
Build...
[OK] Build (3 crates)
Test...
[FAIL] Test (2 failed)
```

- `ProgressMode::Never` prints nothing. `notice` writes a line without corrupting the spinner.
- Call `finish` before the next `begin`; the detail is optional and goes in parentheses. Step
  labels are single-line text, control characters neutralised.
- `PlainTasks` writes to any writer and `SilentTasks` to none, for tests and custom wiring;
  `TerminalTasks::is_interactive` reports which one you got. Steps are announced as they start,
  so a list of pending steps is not shown.

In Node, `createTasks` (or `new RunemarkTasks`) takes the same options as `createProgress` and
offers `begin(label)`, `finish(verdict, detail?)` and `notice(tone, message)`:

```js
const { createTasks } = require('@casoon/runemark')

const tasks = createTasks({ mode: 'auto' })
tasks.begin('Build')
tasks.finish('passed', '3 crates')
tasks.begin('Test')
tasks.finish('failed', '2 failed')
```

## Node

```js
const { createProgress } = require('@casoon/runemark')

const progress = createProgress({ mode: 'auto' })
progress.start(pages.length, 'Checking pages')
pages.forEach((page, index) => progress.advance(index + 1, page))
progress.finish('passed', 'Audit complete')
```

Progress writes to stderr. In `auto` mode the terminal check uses stderr unless `isTerminal` is set.
