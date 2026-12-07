---
title: Overview
description: What runemark does, where it stops, and how this documentation is organised.
order: 0
---

runemark gives related command-line tools one consistent way to communicate progress, status,
findings and next steps. Applications pass their own data to semantic building blocks; runemark
owns layout, wrapping, symbols and the colour policy.

## What it covers

- Semantic tones (title, muted, info, success, warning, error) and verdicts.
- A TTY-aware colour policy that honours `NO_COLOR`, with explicit `always` and `never` modes.
- Reports with metrics, grouped findings and next steps, in compact or detailed form.
- Error blocks, file-change previews and clickable locations in compatible terminals.
- Progress for long-running work (the live bar is behind the optional `progress` feature in Rust).
- Grouped, keyboard-driven selection (optional `select` feature in Rust, Unix and Windows).
- Tables, key-value headers and horizontal rules for listings and detail views (Rust).
- Confirmation prompts, `y/N` or a typed code, that refuse to run without a terminal (optional `select` feature in Rust).

## Where it stops

| runemark owns | Applications own |
| --- | --- |
| Terminal colour policy and semantic tones | CLI arguments and configuration |
| Compact human-readable report layout | Domain finding types and business rules |
| Detail levels and next-step blocks | JSON, SARIF, Markdown, HTML and other artifacts |
| Line-oriented terminal presentation | Logging, tracing, free-text prompts and full-screen TUIs |
| Grouped interactive selection (`select`, Unix and Windows) | What the entries mean, how they are grouped and ordered |

## How it compares

runemark does not replace the usual building blocks; it sits one level above them.

| Library | What it is | How runemark relates |
| --- | --- | --- |
| `console`, `owo-colors` | Low-level styling and colour primitives | runemark is the semantic layer on top: tones and verdicts instead of colour codes, with one colour policy |
| `indicatif` | Progress bars and spinners | Progress only. runemark uses it as an optional backend (`progress` feature) and adds a line-oriented fallback for pipes and CI |
| `comfy-table`, `tabled` | General table engines with many styles | runemark's `Table` is small on purpose: aligned columns that share the symbol and colour policy of the rest of the output |
| `inquire`, `cliclack` | Interactive prompt toolkits | runemark is mainly deterministic report, pipe and CI output; it adds only a lightweight menu and confirmation, which refuse to guess without a terminal |
| `miette` | Compiler-style diagnostics with source snippets | `ErrorBlock` is a compact "what, why, what to run next" block, and `Report` a grouped summary, with no source spans |

None of them is one presentation layer shared by several CLIs in Rust **and** Node.js. runemark's
output is deterministic, with a single decision for colour, symbols and hyperlinks, and golden
tests pin the result for both languages.

## Used by

- [auditmysite](https://github.com/casoon/auditmysite), a WCAG 2.2 AA accessibility checker whose
  terminal reports are rendered with runemark.

Using runemark in your tool? Add it with a pull request.

## How the docs are organised

- **Getting started**: [install](getting-started/installation/) the crate or the npm package and
  render a [first output](getting-started/quickstart/).
- **Guides**: colour policy, reports, errors and diffs, progress, tables and details, selection
  and confirmations, testing, the Node contract and the security model.
- **Reference**: an [overview of the public API](reference/api/). Item-level documentation lives
  on [docs.rs](https://docs.rs/runemark).

Every output shown in the [showcase](../showcase/) is rendered by runemark during the site build. To try your own input, use the [playground](../playground/), which runs the renderer in the browser.
