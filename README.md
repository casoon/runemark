# runemark

Opinionated, human-readable terminal presentation for Rust and Node.js
command-line tools.

runemark gives related CLI tools one consistent way to communicate progress,
status, findings, and next steps. It owns presentation conventions—not command
parsing, logging, domain models, or machine-readable report formats.

**Website and documentation:** [casoon.github.io/runemark](https://casoon.github.io/runemark/)

> Status: published on crates.io and npm, pre-1.0. The API remains
> intentionally small while it is validated in real CLI tools.

<p align="center">
  <img src="assets/hero.svg" alt="A terminal demo of a runemark program: a progress run for a site audit, followed by its report with errors, warnings, a score of 94/100, grouped findings and next steps." width="562">
</p>

## What it provides

Most command-line tools start with a mix of `println!`, ANSI snippets, and a
progress bar. That works until the tool needs consistent CI output, color
policy, grouped findings, compact summaries, detailed mode, or actionable next
steps.

runemark is the shared presentation layer for those concerns:

- Semantic output: success, warning, error, info, muted text, and headings.
- Predictable color policy: TTY-aware by default, `NO_COLOR` compliant (an
  empty value counts as unset), no colour for `TERM=dumb`, and explicit `always`
  and `never` modes.
- Independent capabilities: colour, the symbol set (Unicode or ASCII) and OSC 8
  hyperlinks can each be set on their own.
- Plain, deterministic output when redirected or snapshot-tested.
- Report models for verdicts, summary metrics, finding groups, and next steps,
  with compact output that says how much it left out.
- Actionable error blocks, file-change previews, and clickable locations for
  compatible terminals.
- Grouped, keyboard-driven selection with filtering, for tools that need a menu
  rather than a prompt (Unix and Windows).
- Compact tables, key-value headers and horizontal rules for listings and detail
  views, aligned by display width.
- Confirmation prompts (`select` feature): `y/N` or a typed code, which refuse to
  run without a terminal instead of guessing an answer.
- Writer-first rendering and test helpers: renderers write to any `Write`, and
  `strip_ansi` and `assert_plain_snapshot!` make golden tests of CLI output short.
- Small core dependency footprint; `indicatif` and `libc` are optional, behind
  the `progress` and `select` features.

## Why runemark?

Rust and Node.js have good libraries for styling, progress bars, tables and
prompts. runemark does not replace them; it sits one level above and fixes the
decisions they leave open — which symbol means "failed", what a table looks like
in a pipe, what a CI log contains — so every tool in a family answers them the
same way.

| Library | What it is | How runemark relates |
| --- | --- | --- |
| [`console`](https://crates.io/crates/console), [`owo-colors`](https://crates.io/crates/owo-colors) | Low-level styling and colour primitives | runemark is the semantic layer on top: tones and verdicts instead of colour codes, with one colour policy |
| [`indicatif`](https://crates.io/crates/indicatif) | Progress bars and spinners | Progress only. runemark uses it as an optional backend (`progress` feature) and adds a line-oriented fallback for pipes and CI |
| [`comfy-table`](https://crates.io/crates/comfy-table), [`tabled`](https://crates.io/crates/tabled) | General table engines with many styles | runemark's `Table` is small on purpose: aligned columns that share the symbol and colour policy of the rest of the output |
| [`inquire`](https://crates.io/crates/inquire), [`cliclack`](https://crates.io/crates/cliclack) | Interactive prompt toolkits | runemark is mainly deterministic report, pipe and CI output; it adds only a lightweight menu and confirmation, which refuse to guess without a terminal |
| [`miette`](https://crates.io/crates/miette) | Compiler-style diagnostics with source snippets | runemark's `ErrorBlock` is a compact "what, why, what to run next" block, and `Report` a grouped summary — no source spans |

What none of them is: one presentation layer shared by several CLIs, in Rust
**and** Node.js. runemark's output is deterministic — the same input renders the
same text — with a single decision for colour (`NO_COLOR`, `TERM=dumb`, TTY
detection), symbols (Unicode or ASCII) and hyperlinks. A pipe or a CI log gets
plain, symbol-safe text, and golden tests pin the result for both languages.

## Install

Add the core presentation layer to a Rust project:

```bash
cargo add runemark
```

For Node.js 20 or newer, install the native package:

```bash
npm install @casoon/runemark
```

## Quick start

```rust
use runemark::{ColorMode, Console, Tone};

let console = Console::stdout(ColorMode::Auto);

println!("{}", console.paint(Tone::Title, "site audit"));
println!("{}", console.paint(Tone::Warning, "3 findings need review"));
println!("{}", console.paint(Tone::Muted, "Run with --details for every finding."));
```

`ColorMode::Auto` emits styles only to an interactive terminal and honours the
[`NO_COLOR`](https://no-color.org/) convention. Use `Always` for a forced
colorful local experience or `Never` for tests and plain logs. An empty
`NO_COLOR` counts as unset, as the convention says, and `TERM=dumb` turns colour
off.

### Capabilities

Colour, symbols and hyperlinks follow one decision by default: with colour on, a
console draws Unicode symbols and OSC 8 links; with colour off, ASCII and plain
text. Each can be overridden on its own:

```rust
use runemark::{ColorMode, Console, SymbolTheme};

// Colour, but ASCII symbols and no hyperlinks, for a terminal that prints
// escape sequences it does not understand.
let console = Console::stdout(ColorMode::Auto)
    .with_theme(SymbolTheme::Ascii)
    .with_hyperlinks(false);
```

### Terminal vs. pipe

The same report and error block, rendered for an interactive terminal and for a
pipe, a CI log or `NO_COLOR=1`. Colour is not the only carrier of meaning: the
verdict symbol survives, as ASCII.

Interactive terminal (colour on, Unicode symbols — `✖` and the failed count in
bold red, `✔` and the passed count in bold green):

```text
✖ Test run

  ✔ Passed: 41   ✖ Failed: 2   Time: 1.2s

✖ Required toolchain is unavailable
  The configured version is not installed.

  Remedy: Install the required toolchain:

  $ toolchain install stable
```

Pipe, CI or `NO_COLOR` (no escape sequences, ASCII symbols):

```text
[FAIL] Test run

  [OK] Passed: 41   [FAIL] Failed: 2   Time: 1.2s

[FAIL] Required toolchain is unavailable
  The configured version is not installed.

  Remedy: Install the required toolchain:

  $ toolchain install stable
```

Both come from one piece of code; only the console differs:

```rust
use runemark::{ColorMode, Console, Metric, Report, Verdict};

let report = Report::new("Test run", Verdict::Failed)
    .add_metric(Metric::new("Passed", "41").with_verdict(Verdict::Passed))
    .add_metric(Metric::new("Failed", "2").with_verdict(Verdict::Failed))
    .add_metric(Metric::new("Time", "1.2s"));

// `ColorMode::Auto` makes this decision itself; `Never` pins it, as a golden test does.
let plain = report.render(Console::new(ColorMode::Never, false));
assert!(plain.starts_with("[FAIL] Test run\n\n  [OK] Passed: 41   [FAIL] Failed: 2"));
```

## Reports

Build reports from application-owned data and choose compact or detailed
rendering in the host CLI. runemark never defines domain-specific finding or
machine-report types.

```rust
use runemark::{ColorMode, Console, Finding, FindingGroup, Report, Tone, Verdict};

let report = Report::new("Site audit", Verdict::Warning).add_group(
    FindingGroup::new("Accessibility")
        .add_finding(Finding::new(Tone::Warning, "Image has no text alternative")),
);

print!("{}", report.render(Console::stdout(ColorMode::Auto)));
```

### Compact and detailed

A compact report shows a bounded sample of each group and says how many findings
it left out. The pointer to the full list is the host tool's to word, because
runemark does not know its flags:

```rust
use runemark::{Report, Verdict};

// The default reads "(use --details to view all)". A tool without that flag
// replaces it, or drops it with `None`.
let report = Report::new("Site audit", Verdict::Warning)
    .with_details_hint(Some("use --all to view every finding".to_string()));
```

### Metrics as outcomes

A metric carries a value; `with_verdict` also makes it a status:

```rust
use runemark::{Metric, Verdict};

let metric = Metric::new("Tests", "1.2s").with_verdict(Verdict::Failed);
```

A tone alone disappears with colour — piped, or under `NO_COLOR`, a failing
metric reads exactly like a passing one. The verdict's symbol survives both, and
supplies the tone where none was set.

### Adaptive layout

Applications can provide a known terminal width without giving runemark access
to their terminal environment. Narrow layouts stack summary metrics and wrap
finding messages with a hanging indent.

```rust
use runemark::{ColorMode, Console, RenderOptions, Report, Verdict};

let report = Report::new("Site audit", Verdict::Info);

let output = report.render_with_options(
    Console::stdout(ColorMode::Auto),
    RenderOptions::new().with_width(80),
);
```

### Progress

`TerminalProgress` is always available; the optional `progress` feature adds an
`indicatif`-backed live bar to it. `Auto` draws the bar only on an interactive
terminal and otherwise (or without the feature) uses a compact, line-oriented
lifecycle, so machine-readable stdout remains clean.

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

### Selection

The optional `select` feature adds a grouped menu. runemark owns the layout, the
cursor and the key handling; the application owns what the entries are.

It talks to the terminal directly — termios on Unix, the console API on Windows
for raw input, and four escape sequences for drawing — so the only dependencies
are `libc` and `windows-sys`, each on its own platform. Elsewhere, and without a
console, `run` reports `Outcome::Unavailable`, which is the same fallback a
pipeline takes, so callers need no `cfg`.

```rust
use runemark::{ColorMode, Console, Group, Hint, Item, Menu, Outcome, SelectMode};
use std::io::IsTerminal;

fn main() -> std::io::Result<()> {
    let menu = Menu::new()
        .with_heading("casoon.dev")
        .with_note("pnpm")
        .add_group(
            Group::new("Development")
                .add_item(Item::new("dev", "dev").with_description("Start the site")),
        )
        .add_hint(Hint::new('U', "Updates"));

    let outcome = menu.run(
        Console::stderr(ColorMode::Auto),
        SelectMode::Auto,
        std::io::stderr().is_terminal(),
    )?;

    // Without a terminal the menu does not run and never blocks; render it instead.
    if outcome == Outcome::Unavailable {
        print!("{}", menu.render(Console::stdout(ColorMode::Auto)));
    }
    Ok(())
}
```

`/` filters the menu as you type, ranking names above descriptions and tight
matches above scattered ones. `Home`, `End`, `PgUp` and `PgDn` jump through a
long list, and the menu redraws when the terminal is resized. Without a
controlling terminal `run` reports `Outcome::Unavailable` instead of failing.

`Layout::Tabs` puts the groups in a row above the list and shows only the
active one's entries, for a list that would otherwise be taller than the
terminal — `←` `→` and the digits switch groups. `Group::in_tab` collapses a
run of groups into one tab where they would otherwise flood the row, and
`Group::with_divider` marks where one kind of tab ends and another begins.
`Menu::with_summary` adds a second heading line for what the menu adds up to.

`Menu::run_multi` picks any number of entries instead of one: space ticks,
enter confirms, and the result is `Picked::Chosen` with the ticked ids in
display order. `Menu::with_ticked` starts entries ticked, for a list where the
user should untick the exceptions rather than tick the rule.

`Menu::render` needs no feature — it is plain formatting, and it is what a
non-interactive caller shows. A menu larger than the terminal is fitted to it:
taller lists scroll, with `↑ N more` / `↓ N more` marking what is out of view,
and entries are shortened rather than wrapped. `render` does neither, since a
pipe has no height or width to run out of.

`Menu::with_wrapped_descriptions` wraps long descriptions under the first line
instead, as long as the whole menu still fits the terminal's height; a taller
menu keeps shortening and scrolling.

## Gallery

Each recording is the real output of [`examples/gallery.rs`](examples/gallery.rs),
rendered with [castwright](https://github.com/casoon/castwright) (`demo/record.sh`).
They are animated SVGs without script and honour `prefers-reduced-motion`.

**Table, key-value header and rule** — a detail view and a listing, aligned by
display width ([guide](https://casoon.github.io/runemark/docs/guides/tables-and-details/)).

<p align="center">
  <img src="assets/gallery-table.svg" alt="A terminal running the gallery example: a key-value header with project, branch and state, a horizontal rule, and a table of mail counts per folder with a locked badge on the archive row." width="562">
</p>

**Error block and file changes** — what went wrong and what to run next, then what a
generator wrote ([guide](https://casoon.github.io/runemark/docs/guides/errors-and-diffs/)).

<p align="center">
  <img src="assets/gallery-errors.svg" alt="A terminal showing an error block about an unavailable toolchain with an explanation, a remedy and a command to run, followed by a list of one created, one updated and one deleted file." width="562">
</p>

**Menu and confirmation** — a grouped menu with hints, and a `y/N` prompt with a
header ([guide](https://casoon.github.io/runemark/docs/guides/selection/)).

<p align="center">
  <img src="assets/gallery-prompts.svg" alt="A terminal showing a grouped menu with a highlighted first entry and two hints, then a confirmation prompt under a warning header asking whether to apply 12 changes." width="562">
</p>

## Design boundaries

| runemark owns | Applications own |
| --- | --- |
| Terminal color policy and semantic tones | CLI arguments and configuration |
| Compact human-readable report layout | Domain finding types and business rules |
| Detail level conventions and next-step blocks | JSON, SARIF, Markdown, HTML, and other artifacts |
| Line-oriented terminal presentation | Logging, tracing, free-text prompts, and full-screen TUIs |
| Grouped interactive selection (`select`, Unix and Windows) | What the entries mean, how they are grouped and ordered |

## Used by

- [auditmysite](https://github.com/casoon/auditmysite) — WCAG 2.2 AA accessibility
  checker; its terminal reports are rendered with runemark.

Using runemark in your tool? Add it here with a pull request.

## Roadmap

From `1.0.0` the public Rust API and the Node contract stay compatible until `2.0.0`, and the
minimum Rust version (`1.85`) is raised only in a minor release, with a changelog entry. See
[Stability](https://casoon.github.io/runemark/docs/getting-started/installation/#stability).

The API is deliberately narrow, and additions are driven by real consumer needs
rather than speculative abstractions. Planned work and known gaps are tracked as
[open issues](https://github.com/casoon/runemark/issues).

## Examples

Run the Rust examples directly from this repository:

```bash
cargo run --example report_demo
cargo run --example hero_demo --features progress
cargo run --example progress_demo --features progress
cargo run --example select_demo --features select
cargo run --example confirm_demo --features select
```

Node.js examples are in [examples/node](examples/node). Install the build
tooling and build the local native package once (needs Rust 1.88 or newer; the
build generates the gitignored `native.cjs` loader), then run an example:

```bash
npm --prefix packages/runemark ci
npm --prefix packages/runemark run build
node examples/node/report.cjs
```

## Development

Run the checks CI runs, locally:

```bash
scripts/verify.sh
```

`scripts/verify.sh --rust` skips the Node section. The individual commands are
in [CONTRIBUTING.md](CONTRIBUTING.md).

See [CONTRIBUTING.md](CONTRIBUTING.md) for API and contribution guidelines.
See the [Node contract](https://casoon.github.io/runemark/docs/guides/node-contract/)
for the stable Node.js package contract.
The npm package includes its own README with [Node.js examples](packages/runemark/README.md).

## Contributing

Issues and pull requests are welcome. A good place to start:
[`good first issue`](https://github.com/casoon/runemark/labels/good%20first%20issue)
and [`help wanted`](https://github.com/casoon/runemark/labels/help%20wanted).
[CONTRIBUTING.md](CONTRIBUTING.md) covers setup, checks and API guidelines.

## License

runemark is licensed under the MIT license ([LICENSE](LICENSE)).
