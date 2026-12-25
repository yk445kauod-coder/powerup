#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BIN="${POWERUP_BIN:-$ROOT/target/release/powerup}"

if [[ ! -x "$BIN" ]]; then
  echo "Powerup binary not found at $BIN" >&2
  echo "Build it first: cargo build --release -p powerup-cli" >&2
  exit 1
fi
for tool in blender chromium ffmpeg; do
  if ! command -v "$tool" >/dev/null 2>&1; then
    echo "Missing required tool: $tool" >&2
    exit 1
  fi
done

blender -b --python "$ROOT/demo/powerup_demo.py" -- \
  --mode stills --samples 32 --width 1600 --height 900

blender -b --python "$ROOT/demo/powerup_demo.py" -- \
  --mode animation --samples 12 --width 800 --height 450 --frames 96 --fps 24

python3 "$ROOT/demo/capture_terminal.py" --bin "$BIN"

ffmpeg -y -i "$ROOT/assets/demo/powerup-demo.mp4" \
  -vf "fps=12,scale=800:-1:flags=lanczos,palettegen=stats_mode=diff" \
  /tmp/powerup-demo-palette.png

ffmpeg -y -i "$ROOT/assets/demo/powerup-demo.mp4" -i /tmp/powerup-demo-palette.png \
  -lavfi "fps=12,scale=800:-1:flags=lanczos[x];[x][1:v]paletteuse=dither=bayer:bayer_scale=5" \
  -loop 0 "$ROOT/assets/demo/demo.gif"

echo "rendered $ROOT/assets/demo"
