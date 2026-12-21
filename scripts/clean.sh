#!/usr/bin/env bash
# Only recognized build outputs. Skip directories with user work or symlinked ancestors.
set -euo pipefail
cd "$(dirname "$0")/.."
if [[ $# -gt 1 || (${1:-} != --apply && $# != 0) ]]; then
  echo 'Usage: bash scripts/clean.sh [--apply]' >&2
  exit 2
fi
clean_output() {
  local dir=$1 ancestor=$1
  [[ -d $dir ]] || return 0
  while [[ $ancestor != . ]]; do
    if [[ -L $ancestor ]]; then echo "Skipping symlink $ancestor"; return 0; fi
    ancestor=$(dirname "$ancestor")
  done
  local protected
  protected=$(find "$dir" \( -name '*.sitterlight*' -o -name '*.glb' -o -name '.git' -o -name '*.sqlite*' \) -print -quit)
  if [[ -n $protected ]]; then echo "Keeping $dir with $protected"; return 0; fi
  if [[ $apply == yes ]]; then
    printf 'Removing %s\n' "$dir"
    rm -rf -- "$dir"
  else
    printf 'Would remove %s\n' "$dir"
  fi
}
apply=no
if [[ ${1:-} == --apply ]]; then apply=yes; fi
for prefix in '' graphics/ desktop/raw/ web/ research/; do
  for output in debug release wasm32-unknown-unknown/debug wasm32-unknown-unknown/release; do
    clean_output "${prefix}target/$output"
  done
done
for dir in web/dist web/.astro web/src/bindings; do clean_output "$dir"; done
