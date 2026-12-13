#!/bin/bash
set -eu
here="$(cd "$(dirname "$0")" && pwd)"
root="$(git -C "$here" rev-parse --show-toplevel)"
tmp="$(mktemp -d)"
git -C "$root" worktree add -q --detach "$tmp" fb2ab6663900d28e6987aeab59255ffeb7099e46
trap 'git -C "$root" worktree remove --force "$tmp"' EXIT
cd "$tmp"
cp "$here/restore_probe.rs" "$here/restart.rs" src/ui/
echo 'include!("restore_probe.rs");' >> src/ui/navigation_tests.rs
"${CARGO:-cargo}" test --locked --features navigation-tests --bin nxmd ws_lab_ -- --nocapture --test-threads=1
