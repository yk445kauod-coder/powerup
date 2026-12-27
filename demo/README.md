# Powerup demo assets

The screenshots, GIF and MP4 in `assets/demo/` are captured from the real
`powerup` binary, never from a mockup. The media is checked in so the README has
no external build step.

| File | What it shows |
| --- | --- |
| `assets/demo/screenshot-plan.png` | `powerup plan` resolving a flow, child powerup and condition |
| `assets/demo/screenshot-run.png` | `powerup run` followed by `powerup test` |
| `assets/demo/screenshot-graph.png` | `powerup graph` resolving the child edge |
| `assets/demo/demo.gif` | 19-second terminal session, looping silently |
| `assets/demo/powerup-demo.mp4` | Same session at 1600×900 with AAC audio |

## Reproduce the terminal session

```sh
cargo build --release -p powerup-cli
target/release/powerup plan examples/greeting-flow
target/release/powerup run examples/greeting-flow --input who=Rust
target/release/powerup test examples/hello-powerup
target/release/powerup graph examples
```

Set `NO_COLOR=1` when comparing output with the checked-in stills.

## Updating the media

The capture pipeline is intentionally not part of the runtime repository: it
needs image and video tooling, and a contributor runs it separately when the
demo changes. Replace the files in `assets/demo/` together so the stills, GIF
and MP4 show the same commands and output.
