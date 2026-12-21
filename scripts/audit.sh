#!/usr/bin/env bash
# Reads locked dependencies. No npm lifecycle scripts run during this audit.
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$PWD/target/tools/bin:$PATH"
[[ $(cargo deny --version) == 'cargo-deny 0.22.3' ]] || {
  echo 'Expected cargo-deny 0.22.3. See docs/quality.md.' >&2
  exit 1
}
report=target/reports/audit
mkdir -p "$report"
workspaces=(. graphics desktop/raw web)
for dir in research mobile/bridge server; do
  if [[ -f "$dir/Cargo.toml" ]]; then workspaces+=("$dir"); fi
done
for dir in "${workspaces[@]}"; do
  name="${dir//\//-}"
  if [[ "$dir" == . ]]; then name=core; fi
  cargo fetch --locked --manifest-path "$dir/Cargo.toml"
  cargo deny --locked --workspace --config scripts/deny.toml --manifest-path "$dir/Cargo.toml" \
    check advisories licenses sources 2>&1 | tee "$report/$name.log"
done
node --test scripts/audit-npm.test.mjs
for dir in web scripts/interchange; do
  name="${dir//\//-}"
  node scripts/audit-npm.mjs "$dir/package-lock.json" > "$report/$name-npm.json"
  npm audit --prefix "$dir" --package-lock-only --ignore-scripts | tee "$report/$name-npm.log"
done
# Check each shipped target's notices against the same locked metadata.
for target in x86_64-unknown-linux-gnu x86_64-pc-windows-msvc aarch64-apple-darwin x86_64-apple-darwin; do
  node web/scripts/notices.mjs desktop/raw/Cargo.toml "$target" > "$report/desktop-$target.txt"
done
node web/scripts/notices.mjs web/Cargo.toml wasm32-unknown-unknown > "$report/web-rust.txt"
