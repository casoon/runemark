# Changelog

All notable changes to runemark are listed here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and runemark follows
[Semantic Versioning](https://semver.org/); from `1.0.0` a breaking change needs a major release.
Earlier minor releases could change existing behaviour, and such entries are marked `Breaking`.

## [Unreleased]

## [1.1.0] - 2026-12-27

### Added

- **Reports:** `Report::with_labels` (`labels` in Node) sets the headings and lines a report prints by
  itself, such as "Next steps:" and "... N more finding(s)", for output in another language. The
  English defaults are unchanged.
  Details: [Labels in another language](https://casoon.github.io/runemark/docs/guides/reports/#labels-in-another-language).

### Changed

- **Pages:** the project site uses the current shared theme (0.30.4).
- **Pages:** the footer links the matching CASOON service page.

### Fixed

- **Docs:** the link in the playground's closing note is underlined, so it does not rely on colour alone.

## [1.0.0] - 2026-12-07

### Added

- **Docs:** the project site has a playground that runs the renderers in the browser, compiled to
  WebAssembly (`bindings/wasm`): editable JSON input for a report, table, key-values header, error
  block and file changes, with colour, symbol theme, width and detail level switches.
- **Node:** prebuilt binaries for Intel macOS (`darwin-x64`) and Windows on Arm
  (`win32-arm64-msvc`), so the package installs on those platforms without a Rust toolchain.
- **Node:** `renderTable`, `renderKeyValues`, `RunemarkConsole.rule` and `writeRule` bring
  `Table`, `KeyValues` and `Console::rule` to `@casoon/runemark`, with plain-object inputs
  (`TableInput`, `ColumnInput`, `CellInput`, `KeyValuesInput`), boundary validation and byte-for-byte
  parity fixtures against the Rust renderer.
- **Node:** `renderGithubAnnotations` and `RunemarkReport.renderGithubAnnotations` bring the GitHub
  Actions annotations of `Report` to `@casoon/runemark`, with the `groups` option and parity
  fixtures against the Rust renderer.
- **Node:** `renderError` takes a `source` (`SourceExcerptInput`) to show one source line with a
  caret underline and a note, and a `width` option that cuts a long line to a window around the
  span. The WebAssembly playground accepts the same input. Both are covered by parity fixtures.
- **Node:** `RunemarkTasks` and `createTasks` bring the step list (`TerminalTasks`) to
  `@casoon/runemark`: `begin`, `finish` and `notice` on standard error, with the same `mode` and
  options as `createProgress`.
- **Select:** `Menu::run` and `Menu::run_multi` work in a Windows console, through the console
  API (`windows-sys`) instead of termios. A console without escape-sequence support, or no console
  at all, still reports `Unavailable`. `Confirm` and `Challenge` already read plain stdin.

### Changed

- **Breaking:** `ProgressSink` and `TaskSink` are sealed. The sinks in the crate stay the only
  implementations, so a later release can add a method to either trait without breaking
  anyone. Code that implemented one itself wraps a sink instead, or takes `&dyn ProgressSink`.
- **Breaking:** `TerminalProgress` and `TerminalTasks` are opaque structs instead of public enums.
  Which variant a sink uses depends on the mode, the terminal and the `progress` feature, so a
  `match` on it could break when another crate in the build enables the feature. Create one with
  `stderr` and ask `is_interactive`; both are unchanged.
- **Stability:** `1.0.0` freezes the public Rust API, the features `progress` and `select`, and
  the Node contract (report schema version `1`) until `2.0.0`. The minimum Rust version (`1.85`)
  is raised only in a minor release and always with an entry here. Details:
  [Stability](https://casoon.github.io/runemark/docs/getting-started/installation/#stability).

## [0.13.1] - 2026-12-05

### Added

- **Progress:** `TerminalTasks`, `PlainTasks`, `SilentTasks` and the `TaskSink` trait present named steps
  for staged workflows: a spinner on the active step in a terminal (`progress` feature), two
  deterministic lines per step in a pipe or CI log, following `ProgressMode`, `Console` and `Verdict`.
- **Errors:** `SourceExcerpt` and `ErrorBlock::with_source` show one source line with a line number,
  a caret underline and a note, aligned by display width and following the symbol theme.
  `ErrorBlock::render_with_options` cuts a long line to a window around the span.
- **CI output:** `Report::write_github_annotations` and `render_github_annotations` write a report's
  findings as GitHub Actions `::error`, `::warning` and `::notice` commands, optionally inside
  `::group::`, with the escaping the workflow command syntax requires (`AnnotationOptions`). Opt-in;
  terminal output is unchanged.
- **Docs:** the README and the docs overview compare runemark with neighbouring crates and list
  who uses it. The README shows the same output in a terminal and in a pipe, and the README and
  the project site have a component gallery (`examples/gallery.rs`, recorded with
  `demo/record.sh`). A social preview image is in `assets/`.

### Changed

- **Pages:** the project site uses the current shared theme (0.23.2).


## [0.13.0] - 2026-11-27

### Changed

- **Docs:** the docs start page and the installation page mention tables, key-value headers and
  confirmation prompts.
- **Releases:** the crate is published from the Release workflow through crates.io trusted
  publishing, in the `crates-io` environment that waits for an approval, instead of by
  `cargo publish` on a maintainer machine. No registry token is stored anywhere. Details:
  [CONTRIBUTING](https://github.com/casoon/runemark/blob/main/CONTRIBUTING.md#releasing).

## [0.12.0] - 2026-11-27

### Added

- **Table:** `Table`, `Column`, `Cell` and `Align` lay out a flat listing in aligned columns,
  measured by display width, with an optional header row, right-aligned columns and a tone or
  `Badge` per cell. Details:
  [Tables](https://casoon.github.io/runemark/docs/guides/tables-and-details/#tables).
- **Details:** `KeyValues` prints key-value pairs with muted keys and aligned values, and
  `Console::rule` and `Console::write_rule` draw a muted horizontal rule that follows the symbol
  theme. Details:
  [Key-value headers](https://casoon.github.io/runemark/docs/guides/tables-and-details/#key-value-headers).
- **Confirm:** `Confirm` (`y/N`) and `Challenge` (a typed code) behind the `select` feature ask on
  standard error and return `Answer::Unavailable` instead of reading an answer when stdin or
  stderr is not a terminal. Details:
  [Confirming an action](https://casoon.github.io/runemark/docs/guides/selection/#confirming-an-action).
- **Docs:** a Tables and details guide, a Selection guide section on confirmations, and the
  `confirm_demo` example.

### Fixed

- **Releases:** the release build runs on Node 22. The cross toolchain that builds the Linux
  binaries needs `@napi-rs/lzma`, which does not load on Node 20, so the 0.11.0 release build
  failed before it published any binaries.

## [0.11.0] - 2026-11-26

### Added

- **Select:** `Menu::with_wrapped_descriptions` wraps long descriptions under the first line
  instead of shortening them, as long as the whole menu still fits the terminal. Details:
  [Terminals smaller than the menu](https://casoon.github.io/runemark/docs/guides/selection/#terminals-smaller-than-the-menu).

### Changed

- **Pages:** the project site uses the current shared theme (0.19.0).
- **Site:** the start page walks through the four output shapes, shows how data becomes output,
  compares the same error block in a terminal and in a pipe, and lists the supported platforms.
- **Docs:** the README and the start page cover independent colour, symbol and hyperlink
  settings, the configurable details hint, the menu's navigation keys and the test helpers.
- **Contributors:** the hero recording is rendered with castwright 0.6.0.

## [0.10.0] - 2026-11-08

### Breaking

- **Select:** `Item`, `Group` and `Hint` are `#[non_exhaustive]`, so build them with `new` and the
  builder methods. `Item::id` must be unique within a menu.

### Added

- **Console:** `Console::with_hyperlinks` and `hyperlinks_enabled` switch OSC 8 hyperlinks
  independently of colour and symbols. They still follow the colour decision by default, so
  existing output is unchanged.
- **Reports:** `Report::with_details_hint` changes or removes the "(use --details to view all)"
  text on a compact "more findings" line. The default text is unchanged.
- **API:** `DiffBlock`, `Location` and `Badge` gain `write_to` for streaming to any writer.
- **Select:** `Home`, `End`, `PgUp` and `PgDn` jump through the list, and keys typed before the
  menu opens are discarded.
- **Node:** the console, render, error and diff options take `stream: 'stdout' | 'stderr'` to choose
  which stream `color: 'auto'` checks, and `hyperlinks` to switch OSC 8 links independently of
  colour.
- **Node:** `ReportInput` accepts optional `scopeNotes`, `vocabulary`, `topIssuesThreshold` and
  `detailsHint`, with the Rust defaults when absent.
- **npm:** the package has an `exports` map with a types entry. The native loader is no longer
  importable, and ESM named imports work.
- **Docs:** a Testing guide, and guide sections for the top-issue summary, scope and status notes,
  badges and confidence, and writer-first `write_to`.
- **Contributors:** `scripts/verify.sh` runs the CI checks locally, and the repository has issue
  and pull request templates and monthly Dependabot updates.

### Changed

- **Pages:** the project site uses the current shared theme (0.12.6).
- **Select:** `Menu::render` and the interactive menu follow the console's `SymbolTheme` and draw
  plain ASCII with the ASCII theme.
- **Select:** the menu redraws on terminal resize at once instead of at the next keypress.
- **Site:** the start page gets a "How it renders" section on adaptive report width, next to the
  existing narrow-terminal example.
- **Site:** the footer follows the page language instead of always showing German text, and the
  start page now carries a release teaser and an FAQ (theme 0.11.0).
- **Releases:** the platform list comes from `napi.targets` only, release verification checks the
  build provenance attestations, and the publish job pins npm 11.
- **Docs:** the README and the guide samples are compiled as doctests, and the crate warns about
  undocumented public items.
- **Contributors:** the Node tests compare against output rendered by the Rust core (fixtures under
  `tests/fixtures/node-parity`), so the byte-for-byte parity claim is tested.

### Fixed

- **Console:** `ColorMode::Auto` treats an empty `NO_COLOR` as unset, as no-color.org specifies,
  and disables colour when `TERM=dumb`.
- **Select:** `Menu::run` returns `Outcome::Unavailable` instead of an error when the process has
  no controlling terminal.
- **Select:** the filter matches non-ASCII input case-insensitively and ranks by characters
  instead of bytes.
- **Select:** narrow and short terminals redraw cleanly. The active tab, heading note and footer
  labels are shortened, and a terminal shorter than the menu chrome still gets one row.
- **Node:** `metric.trend` is validated even without a `delta`, and numbers that do not fit a
  `u32` or a `location.column` without `line` throw instead of wrapping or being dropped.
- **npm:** the README and examples use `color: 'auto'`, so `NO_COLOR` is honoured, and the build
  instructions install the tooling first.
- **Releases:** the npm package carries the MIT licence text, the licence names its holder, and the
  stray `LICENSE-APACHE`, which no manifest declared, is gone from the repository and the published crate.
- **Releases:** the npm package lock file matches the package version, and the release check
  covers it.
- **Docs:** the colour policy, API table, hyperlink and security pages match the code, and the
  README no longer states a version of its own. It said `0.3` was released while the crate and
  the npm package were at `0.9.1`.
- **Site:** the hero alt text names the `progress` feature its command needs, and the start page
  reads platform, Rust and Node facts from the manifests.

## [0.9.1] - 2026-10-26

### Added

- **Releases:** the Release workflow publishes the npm package itself through
  npm trusted publishing, after approval in the `npm` environment — no npm token
  is stored anywhere and the package carries a provenance statement. The native
  binaries carry signed build provenance attestations
  (`gh attestation verify <file> --repo casoon/runemark`).

- **Contributors:** `examples/hero_demo.rs` paces a progress run so there is
  something to record — every other example is over before a frame lands —
  and `demo/record.sh` renders it to `assets/hero.svg` with castwright. Both
  directories are excluded from the published crate, the way `site/` and
  `docs/` already are.

### Changed

- **Docs:** the project is written `runemark` everywhere, including at the start
  of a sentence, the way the documentation and the project page already did.
  README, CONTRIBUTING, the npm package's description and six doc comments had
  it capitalised.
- **Site:** the hero shows a recording of that example, the progress bar
  filling and then the report it ends in, instead of a still of the report
  alone. An animated SVG with no script, which honours
  `prefers-reduced-motion`.

- **Docs:** the Node contract is documented in one place instead of two.
  `NODE_API.md` is gone and its content lives in the project documentation;
  `SECURITY.md` keeps the policy and links there for the escape and trust model.
  Details:
  [Node contract](https://casoon.github.io/runemark/docs/guides/node-contract/).
- **Docs:** the selection guide covers picking several entries and the progress guide
  covers `TerminalProgress::is_interactive`. Both shipped without a page to point at,
  which is why their changelog entries carried the detail themselves. Details:
  [Picking several](https://casoon.github.io/runemark/docs/guides/selection/#picking-several).
- **Contributors:** `cargo doc` with default features and the Node binding's own
  test suite pass again. A doc link to `Menu::run_multi`, which only exists with
  the `select` feature, and a `"pass"` verdict literal where the contract says
  `"passed"` had both been failing CI.

### Fixed

- **Select:** a plain `cargo build` no longer warns that `Viewport::new`,
  `Viewport::with_width` and `matching_items` are never used. All three are
  compiled only where the interactive path or a test reaches them; every gate
  here asks for `--all-features`, so nothing caught it.
- **Docs:** the platform table no longer promises a macOS Intel binary. It has not
  been built since `0.4.0`, so an Intel Mac could not install the npm package the
  page said it could. Details:
  [Node platforms](https://casoon.github.io/runemark/docs/getting-started/installation/#node-platforms).
- **Site:** the start page states neither a version nor a platform count of its own.
  It carried `0.3.1` while the crate was at `0.9.0`, then `npm 0.9.0`, which the
  registry does not have, and six prebuilt Node platforms where five ship. The header
  carries the version, and the facts row the number the release script owns.

## [0.9.0] - 2026-09-21

### Added

- **Select:** `Menu::run_multi` picks any number of entries — space ticks the one under
  the cursor, enter confirms, and `Picked::Chosen` carries the ticked ids in display
  order. Confirming with nothing ticked is an answer, not a cancellation. Details:
  [Picking several](https://casoon.github.io/runemark/docs/guides/selection/#picking-several).
- **Select:** `Menu::with_ticked` starts named entries ticked. Ticks are kept by id, so
  they survive the filter and switching tabs.

## [0.8.1] - 2026-09-20

### Changed

- **Crate:** no library changes from `0.8.0`. The version exists so the npm package,
  which shares the crate's version, can carry the Node fix below.

### Fixed

- **Node:** a metric's verdict is passed through as `MetricInput.verdict`.
  `Metric::with_verdict` landed in `0.6.0` and was never wired up, so Node callers had
  only a tone, which is nothing in a pipe or under `NO_COLOR`. It is applied before an
  explicit `tone`, which still wins. Details:
  [Metrics as outcomes](https://casoon.github.io/runemark/docs/guides/reports/#metrics-as-outcomes).

## [0.8.0] - 2026-09-20

### Breaking

- **Select:** `Group` carries two more public fields, `tab` and `divider`, so a literal
  construction of it no longer compiles. `Group::new` and the builders are unaffected.

### Added

- **Select:** `Group::in_tab` puts a run of groups in one tab rather than one each, and
  `Group::with_divider` marks where the row stops being one kind of thing. Inside a
  shared tab each group keeps its label as a heading, so only the row gets its length
  back. Details:
  [Groups that share a tab](https://casoon.github.io/runemark/docs/guides/selection/#groups-that-share-a-tab).

## [0.7.1] - 2026-09-20

### Fixed

- **Crate:** `0.7.0` did not compile on Rust `1.85`, the version this crate declares. The
  tab digits were matched with a `let` chain, which is stable only from `1.88`; the local
  toolchain accepted it and the declared minimum was never tried. The same key is now read
  without one, and a digit no tab carries is swallowed rather than falling through to a
  hint bound to it.
- **Node:** the binding required `runemark ^0.6.0` while the crate beside it was `0.7.0`,
  so every workflow that touches `bindings/node` failed to resolve. Its package version
  was bumped for the release, its dependency on the crate was not.

## [0.7.0] - 2026-09-19

### Added

- **Select:** `Layout::Tabs` arranges a menu's groups as a row of tabs, showing only the
  active group's entries, for a list that would otherwise be taller than the terminal.
  `←` `→`, `Tab` / `Shift-Tab` and the digits `1`–`9` switch groups. The application
  decides when to ask for the layout. Details:
  [Groups as tabs](https://casoon.github.io/runemark/docs/guides/selection/#groups-as-tabs).
- **Select:** `Menu::with_summary` adds a second heading line, for what the menu adds up
  to — how many entries, how many groups — which the list itself only says by being
  counted.

### Changed

- **Select:** `Menu::render` ignores `Layout::Tabs` and lists every group. Nothing on the
  other end of a pipe can press a key to reach the second tab, so hiding one there would
  lose entries rather than save lines.
- **Select:** the search spans every group in either layout, and leaves the tab row while
  it runs. Tabs answer "I know roughly where"; the filter answers "I know exactly what".
  Details:
  [Filtering](https://casoon.github.io/runemark/docs/guides/selection/#filtering).

## [0.6.0] - 2026-09-19

### Added

- **Reports:** `Metric::with_verdict` renders the verdict's symbol in front of a metric,
  and supplies its tone where none was set. A tone alone disappears with colour: piped or
  under `NO_COLOR`, a failing metric read exactly like a passing one. An explicit
  `with_tone` still wins. Details:
  [Metrics as outcomes](https://casoon.github.io/runemark/docs/guides/reports/#metrics-as-outcomes).

## [0.5.2] - 2026-09-19

### Fixed

- **Select:** a short menu no longer advertises `/ search` in its footer. Filtering still
  works — the key is never taken away — but a two-entry yes/no question offering to search
  itself reads as clutter, and below a handful of entries every one of them is already on
  screen.

## [0.5.1] - 2026-09-19

### Fixed

- **Select:** an interactive menu now shows `/ search` in its footer. `/` is reserved for
  the filter and cannot be bound as a hint, so nothing else could advertise it — a key the
  menu answers to but never mentions is a key nobody presses. `Menu::render` still offers
  no keys: printed to a pipe there is no keyboard.

## [0.5.0] - 2026-09-19

### Added

- **Select:** `/` filters a menu as you type. Groups with nothing left disappear, the
  cursor sits on the best match, and `Backspace` widens the query again. Matching is
  tiered: the name as a substring, then as a subsequence (`dpl` finds `deploy`), then the
  description. Details:
  [Filtering](https://casoon.github.io/runemark/docs/guides/selection/#filtering).
- **Select:** `Esc` leaves the filter before it leaves the menu, so a mistyped query costs
  one key rather than the whole selection. While filtering, every printable key is part of
  the query, so a menu binding `q` as a hint can still be searched for `quality`.

### Changed

- **Select:** `/` is reserved and can no longer be bound as a hint key.

## [0.4.2] - 2026-09-19

### Fixed

- **Select:** a menu entry longer than the terminal is wide wrapped to column zero, which
  destroyed the two-column layout. Entries are now shortened to fit, with `…` marking the
  cut; wrapping would change how many lines the frame occupies, which the redraw depends
  on. Details:
  [Terminals smaller than the menu](https://casoon.github.io/runemark/docs/guides/selection/#terminals-smaller-than-the-menu).
- **Select:** where the label column leaves too little room for a description to say
  anything, the description is dropped rather than cut to a stub.

## [0.4.1] - 2026-09-18

### Fixed

- **Select:** a menu taller than the terminal corrupted the display: the redraw moved up
  by the full frame height, which a short terminal clamps, so each frame ate the lines
  above. The body is now windowed, and `↑ N more` / `↓ N more` mark what is off screen.
  Details:
  [Terminals smaller than the menu](https://casoon.github.io/runemark/docs/guides/selection/#terminals-smaller-than-the-menu).
- **Select:** the redraw now moves up by the number of lines actually written rather than
  a separately computed height, which is what let the two drift apart.

## [0.4.0] - 2026-09-18

### Added

- **Select:** the `select` feature adds a grouped, keyboard-driven menu (`Menu`, `Group`,
  `Item`, `Hint`, `Outcome`, `SelectMode`) — the first API in the crate that reads from
  the terminal. It drives termios directly, so the only dependency is `libc` and the
  interactive path is Unix-only. Details:
  [Selection](https://casoon.github.io/runemark/docs/guides/selection/).
- **Select:** `Menu::render` produces the same layout as plain text and needs no feature,
  so a non-interactive caller has something to show.
- **Select:** `SelectMode` follows `ColorMode` and `ProgressMode`: `Auto` is interactive
  only for a terminal, and a menu that cannot be interactive returns `Outcome::Unavailable`
  without blocking on a read. Details:
  [Without a terminal](https://casoon.github.io/runemark/docs/guides/selection/#without-a-terminal).

### Removed

- **npm:** the package no longer ships a macOS Intel binary (`darwin-x64`).
  Five targets remain, and `packages/runemark/scripts/release-binaries.mjs` is
  the list.

## [0.3.3] - 2026-09-14

### Added

- **Progress:** `TerminalProgress::is_interactive` reports whether a live progress bar is
  rendered. Details:
  [Progress](https://casoon.github.io/runemark/docs/guides/progress/#rust).

### Fixed

- **Progress:** `TerminalProgress::stderr` no longer selects the `indicatif` bar where
  `indicatif` hides its output (`TERM` unset or `dumb`); every notice was silently dropped
  there. Such terminals now get plain lifecycle lines.

## [0.3.2] - 2026-09-14

### Changed

- **Progress:** the optional `indicatif` dependency moves to 0.18, which drops the
  unmaintained `number_prefix` crate.

### Fixed

- **Reports:** narrow layouts now wrap a finding's rule id, confidence and location onto
  continuation lines with the hanging indent instead of overflowing the given width.
- **Progress:** the interactive bar no longer flashes one frame in the default `indicatif`
  style when an operation starts.

## [0.3.1] - 2026-09-12

### Added

- **Node:** native Node.js bindings and the `@casoon/runemark` TypeScript package, with a
  versioned, object-oriented API that accepts plain data objects while keeping Rust
  presentation models internal. Details:
  [Node contract](https://casoon.github.io/runemark/docs/guides/node-contract/).

### Changed

- **Contributors:** plain-text golden rendering tests and TypeScript contract test
  fixtures.

### Fixed

- **npm:** the package now ships native binaries for all six supported platforms.
  `@casoon/runemark@0.3.0` was an incomplete npm-only release that contained only the
  macOS arm64 binary; there is no 0.3.0 crate release. Details:
  [Node platforms](https://casoon.github.io/runemark/docs/getting-started/installation/#node-platforms).

### Security

- **Console:** terminal escape sequences in application text are sanitised before they are
  written. Details:
  [Security](https://casoon.github.io/runemark/docs/guides/security/).

## [0.2.0] - 2026-07-30

### Breaking

- **API:** public presentation types are now non-exhaustive, so runemark can extend its
  semantic vocabulary without a breaking release. Downstream exhaustive matches and struct
  literals no longer compile.

### Changed

- **Reports:** report internals are split into model and renderer modules while preserving
  the public `runemark::report` API.

### Fixed

- **Reports:** detailed reports now explicitly identify findings that were not provided in
  the report data instead of implying a complete list.

## [0.1.1] - 2026-07-29

### Fixed

- **Reports:** rendering now accepts trait-object writers without an intermediate buffer.

## [0.1.0] - 2026-07-29

### Added

- **Console:** initial `Console`, `ColorMode` and semantic `Tone` API, with a TTY-aware
  colour policy that honours `NO_COLOR`. Details:
  [Colour policy](https://casoon.github.io/runemark/docs/guides/colour-policy/).
