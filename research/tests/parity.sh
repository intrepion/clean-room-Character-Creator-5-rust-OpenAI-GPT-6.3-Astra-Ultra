#!/usr/bin/env bash
# Compare two local builds of graphics/examples/inspect on the same GPU and driver.
set -euo pipefail
if [[ $# != 2 || ! -x $1 || ! -x $2 ]]; then
  echo 'Usage: bash research/tests/parity.sh BEFORE_INSPECT AFTER_INSPECT' >&2
  exit 2
fi
scratch=$(mktemp -d)
trap 'rm -rf -- "$scratch"' EXIT
mkdir "$scratch/before" "$scratch/after"
while read -r name fields; do
  read -r -a args <<< "$fields"
  "$1" "$scratch/before/$name" "${args[@]}"
  "$2" "$scratch/after/$name" "${args[@]}"
  cmp "$scratch/before/$name" "$scratch/after/$name"
  (cd "$scratch/after" && sha256sum "$name")
done <<'SCENES'
rowan.glb height=181 iris=3 jaw=-16
drag.glb height=181 iris=3 jaw=-60
drag.png height=181 iris=3 jaw=-60
variant.glb age=100 nose=100 bridge=-100 hair=4 cheeks=-100 chin=-100 asymmetry=100 lid_tilt=100
variant.png age=100 nose=100 bridge=-100 hair=4 cheeks=-100 chin=-100 asymmetry=100 lid_tilt=100
variant-rig.glb rigged=1 hair=3 garment=2 age=-100 lid_tilt=-100 head=100 asymmetry=-100 eyes=100
blink.png blink=1 hair=3 garment=2 age=-100 lid_tilt=-100 head=100 asymmetry=-100 eyes=100
smile.png smile=1 age=100 jaw=100 hair=2 skin=-100 mouth=-100
greet.png body=1 greet=1 hair=1 garment=1 jaw=100
SCENES
