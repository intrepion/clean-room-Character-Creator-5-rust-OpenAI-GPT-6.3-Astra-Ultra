#!/usr/bin/env bash
# Run inside a private X server. Drive the shipping executable through X11.
set -euo pipefail
: "${DISPLAY:?Run under Xvfb}"
binary=$(realpath "${1:-target/debug/sitterlight}")
out=$(realpath -m "${2:-target/evidence}")
test -x "$binary"
mkdir -p "$out"
work=$(mktemp -d)
cd "$work"
export SITTERLIGHT_HOME="$work" WINIT_X11_SCALE_FACTOR=1
unset WAYLAND_DISPLAY WAYLAND_SOCKET

launch() {
  "$binary" "$@" >>"$out/window.log" 2>&1 &
  pid=$!
  win=$(timeout 30 xdotool search --sync --onlyvisible --name '^Sitterlight' | head -1)
  xdotool windowfocus "$win"
  sleep 1.5
}
stop() {
  xdotool key ctrl+q
  wait "$pid"
  pid=''
}
trap 'if [[ -n ${pid:-} ]]; then kill "$pid" 2>/dev/null || :; fi' EXIT
converter=$(command -v magick || command -v convert)
viewport() {
  "$converter" "$out/$1.png" -crop 750x520+150+130 -depth 8 rgb:- | sha256sum
}
capture() {
  # Keep the same hover state even when a previous session ended over a button.
  xdotool mousemove --window "$win" 480 30
  # Software Vulkan may still be presenting the previous frame. Wait
  # on the canvas itself, independently of status or hover changes.
  local previous="" sample
  if [[ $# == 3 ]]; then previous=$(viewport "$3"); fi
  for attempt in {1..25}; do
    sleep 0.25
    import -window "$win" "$out/$1.png"
    if [[ $# == 1 ]]; then return; fi
    sample=$(viewport "$1")
    if [[ $2 == same && $sample == "$previous" ]] ||
       [[ $2 == changed && $sample != "$previous" ]]; then return; fi
  done
  echo "Timed out waiting for $1 ($2 compared with $3)" >&2
  return 1
}
await_file() {
  for attempt in {1..100}; do
    if [[ -s $1 ]]; then return; fi
    sleep 0.1
  done
  echo "Timed out waiting for $1" >&2
  return 1
}
enter() { xdotool type --delay 35 "$1"; xdotool key Return; sleep 0.5; }

launch
capture original
xdotool mousemove --window "$win" 1122 285 mousedown 1 mousemove --window "$win" 1230 285 mouseup 1
xdotool key ctrl+s
enter Rowan
await_file Rowan.sitterlight
capture edited changed original
xdotool key ctrl+z
capture undo same original
xdotool key ctrl+shift+z
xdotool key ctrl+s
stop
test -s Rowan.sitterlight

launch Rowan.sitterlight
capture resumed same edited
xdotool key b
capture full changed resumed
xdotool key ctrl+e
enter Rowan
await_file Rowan.glb
xdotool key f
capture portrait same edited
# Allow the portrait and pointer position to reach winit before pressing.
# Record the modal so a missed or misdirected click is visible in CI evidence.
xdotool mousemove --window "$win" 1195 750 sleep 0.4 click 1
capture variation-dialog changed portrait
enter Aspen
capture forked same portrait
xdotool mousemove --window "$win" 1004 285 click 1
xdotool mousemove --window "$win" 40 250 click 1
sleep 0.25
xdotool mousemove --window "$win" 1225 285 click 1
xdotool key ctrl+s
capture alternative changed forked
xdotool key c
capture baseline same edited
# Orbit from the backdrop while comparing, then inspect a closer view.
# Neither camera change should record an edit in the saved model.
xdotool mousemove --window "$win" 190 310 mousedown 1 sleep 0.15 mousemove --window "$win" 252 310 sleep 0.15 mouseup 1
capture orbit changed baseline
xdotool key equal
capture closeup changed orbit
stop
cp Rowan.sitterlight "$out/Rowan.sitterlight"
"$binary" --render-only Rowan.sitterlight | tee "$out/replay.txt"
python3 - "$out" <<'PY'
import json, pathlib, sys
out=pathlib.Path(sys.argv[1])
p=json.loads((out/'Rowan.sitterlight').read_bytes())
commands = [step['command'] for step in p['recording']['steps']]
assert commands == [
    {'op': 'edit', 'id': 'jaw', 'value': 79},
    {'op': 'undo'},
    {'op': 'redo'},
    {'op': 'fork', 'name': 'Aspen'},
    {'op': 'edit', 'id': 'jaw', 'value': -87},
    {'op': 'edit', 'id': 'skin', 'value': 76},
], f"Expected a separate Aspen variation before further edits, got {commands}"
assert p['fingerprint'] == '3fa9554a3a6ad146359baba12a706cf8b72b5b4823ceaa3b596c31fa532a326f'
assert p['fingerprint'] in (out/'replay.txt').read_text()
assert pathlib.Path('Rowan.glb').read_bytes()[:4] == b'glTF'
import subprocess, shutil
convert = shutil.which("magick") or shutil.which("convert")
def model(file):
    return subprocess.check_output([convert, str(out/(file+'.png')), '-crop', '750x520+150+130', '-depth', '8', 'rgb:-'])
assert model('full') != model('resumed'), 'body frame still shows the portrait'
assert model('original') != model('edited')
assert model('edited') != model('alternative')
assert model('edited') == model('baseline')
for a,b in [('original','undo'),('edited','resumed')]:
    assert model(a)==model(b), (a,b)
PY
