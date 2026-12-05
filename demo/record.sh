#!/usr/bin/env sh
# Renders the demo scenes to assets/*.svg — animated SVGs with no script, which
# honour prefers-reduced-motion and work in the README as on the site.
#
#   demo/record.sh                       every scene
#   demo/record.sh gallery-table ...     only the named ones
#
#   hero                                 assets/hero.svg (progress run, then a report)
#   gallery-table, gallery-errors,
#   gallery-prompts                      assets/gallery-*.svg (README gallery)
#
# A recording runs the program, so it differs from the last one in timing; rebuild
# only what changed.
# The examples are built first so the recording shows the program and not cargo
# compiling it.
set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)

cargo build --quiet --features progress,select --example hero_demo --example gallery
# node-pty is what `exec:` runs the command through; castwright needs it present.
[ "$#" -gt 0 ] || set -- hero gallery-table gallery-errors gallery-prompts
for cast in "$@"; do
  npx -y -p @casoon/castwright@0.6.0 -p shiki -p node-pty castwright build \
    "$root/demo/casts/$cast.terminal.yaml" \
    -o "$root/assets" --format svg --loop-delay 6000 --allow-exec
done
