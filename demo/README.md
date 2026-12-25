# Powerup visual demo

The README screenshots and the looping animation are generated from a
Blender scene. The scene is intentionally small and reproducible: it uses
the product mark, the `#F46623` accent, floating terminal cards, and a
four-step "how it works" strip.

## Assets

| File | What it shows |
| --- | --- |
| `assets/demo/hero.png` | 3D brand still: the Powerup tile, plan/run cards, orange halo |
| `assets/demo/how-it-works.png` | Manifest → validate → execute → serve, with a live terminal strip |
| `assets/demo/terminal.png` | A real `powerup plan` and `powerup run` session |
| `assets/demo/demo.gif` | 4-second looping camera move |
| `assets/demo/powerup-demo.mp4` | Same animation as H.264 video |

`powerup-demo.blend` is the editable scene. `powerup_demo.py` is the source of
truth; the `.blend` file is saved by the script after each render.

## Regenerate

Install Blender, Chromium and ffmpeg. The scene uses Inter and JetBrains Mono:

```sh
sudo apt-get install -y blender chromium ffmpeg fonts-inter fonts-jetbrains-mono
cargo build --release -p powerup-cli
POWERUP_BIN=target/release/powerup demo/render.sh
```

The script renders:

- two 1600×900 stills with Cycles CPU at 32 samples;
- a 800×450, 24 fps, 96-frame animation at 12 samples;
- the terminal capture from the actual CLI output;
- the GIF palette from the MP4.

The animation is a loop: the camera moves left → right → left, the logo
counter-rotates, and the two cards float in opposite directions.

## Scene notes

- Renderer: Cycles CPU, no denoiser (the Debian Blender build has no
  OpenImageDenoise support), 32 samples for stills and 12 for motion.
- Brand palette: `#F46623` orange, `#F7F1EA` paper, `#15110E` ink,
  `#B9A7FF` lavender fill.
- The orange ring and card rules are emission materials; a compositor
  `FOG_GLOW` node supplies the bloom.
- No external textures or image assets are used. Everything is geometry and
  text, so the scene stays portable.
