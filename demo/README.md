# Powerup demo capture

The demo is captured from the real `powerup` binary, not from a mockup. The
script runs the checked-in examples, records the exact output, renders the
screenshots, synthesizes a soundtrack and encodes the MP4 and GIF.

## Assets

| File | What it shows |
| --- | --- |
| `assets/demo/screenshot-plan.png` | `powerup plan` resolving a flow, child powerup and condition |
| `assets/demo/screenshot-run.png` | `powerup run` followed by `powerup test` |
| `assets/demo/screenshot-graph.png` | `powerup graph` resolving the child edge |
| `assets/demo/demo.gif` | 19-second terminal session, looping silently |
| `assets/demo/powerup-demo.mp4` | Same session at 1600×900 with AAC audio |

## Regenerate

Build the CLI first, then install the contributor-only Python dependencies:

```sh
cargo build --release -p powerup-cli
python3 -m pip install pillow numpy imageio-ffmpeg
python3 demo/make_demo.py --bin target/release/powerup
```

`make_demo.py` performs these steps:

1. runs `powerup plan`, `powerup run`, `powerup test` and `powerup graph` against
   `examples/`;
2. renders the three 1600×900 screenshots with Pillow;
3. draws 578 frames at 30 fps with typed commands, blinking cursors and line-by-line
   output;
4. synthesizes keyboard ticks, line ticks, a completion chime and a low ambient bed;
5. encodes H.264/AAC MP4 and a 12 fps GIF with a limited palette.

Use `--skip-video` when you only need fresh screenshots.

## Notes

- Every command and output line is captured from the binary at render time.
- The logo is the checked-in `assets/logo.jpg` tile.
- The MP4 is the version with sound; the GIF is intentionally silent.
- The capture uses `NO_COLOR=1` so the output stays portable, then applies the
  Powerup palette to prompt and status lines in the renderer.
