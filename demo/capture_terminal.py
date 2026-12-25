"""Capture a real Powerup plan/run session as a crisp terminal image.

Usage:
    python3 demo/capture_terminal.py --bin target/release/powerup

The script runs the binary, writes demo/terminal-preview.html and renders
assets/demo/terminal.png with headless Chromium. It uses only the standard
library and the Chromium binary already used by the project's visual checks.
"""

from __future__ import annotations

import argparse
import html
import os
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
DEFAULT_HTML = ROOT / "demo" / "terminal-preview.html"
DEFAULT_PNG = ROOT / "assets" / "demo" / "terminal.png"


def capture(binary: Path, args: list[str]) -> str:
    env = dict(os.environ)
    env["NO_COLOR"] = "1"
    result = subprocess.run(
        [str(binary), *args],
        cwd=ROOT,
        env=env,
        text=True,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
    )
    if result.returncode != 0:
        raise SystemExit(
            f"`{' '.join([str(binary), *args])}` failed with {result.returncode}\n{result.stderr}"
        )
    return result.stdout.rstrip("\n")


def page(plan_command: str, plan_output: str, run_command: str, run_output: str) -> str:
    def block(command: str, output: str) -> str:
        return f"""
        <div class="entry">
          <div class="prompt"><span class="user">dev</span><span class="at">@</span><span class="host">powerup</span><span class="path">~/powerup</span><span class="dollar">$</span><span class="command">{html.escape(command)}</span></div>
          <pre class="output">{html.escape(output)}</pre>
        </div>"""

    return f"""<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Powerup terminal</title>
<style>
  :root {{
    --orange: #F46623;
    --paper: #F7F1EA;
    --muted: #A79A8F;
    --ink: #15110E;
  }}
  * {{ box-sizing: border-box; }}
  html, body {{ margin: 0; width: 100%; height: 100%; }}
  body {{
    background:
      radial-gradient(ellipse at 50% -10%, rgba(244,102,35,.28), transparent 52%),
      radial-gradient(ellipse at 10% 100%, rgba(185,167,255,.12), transparent 45%),
      #0B0908;
    color: var(--paper);
    font-family: 'Inter', 'DejaVu Sans', sans-serif;
    display: grid;
    place-items: center;
    overflow: hidden;
  }}
  .stage {{ width: 1600px; height: 900px; display: grid; place-items: center; }}
  .window {{
    width: 1400px;
    border-radius: 20px;
    overflow: hidden;
    background: rgba(24, 19, 16, .96);
    border: 1px solid rgba(244,102,35,.22);
    box-shadow: 0 40px 120px rgba(0,0,0,.65), 0 0 0 1px rgba(255,255,255,.03) inset;
  }}
  .bar {{
    height: 58px;
    display: flex;
    align-items: center;
    gap: 18px;
    padding: 0 22px;
    background: linear-gradient(180deg, #251C17, #1C1612);
    border-bottom: 1px solid rgba(244,102,35,.16);
  }}
  .lights {{ display: flex; gap: 9px; }}
  .light {{ width: 12px; height: 12px; border-radius: 999px; background: #40352E; }}
  .light:nth-child(1) {{ background: var(--orange); }}
  .light:nth-child(2) {{ background: #7A5B45; }}
  .light:nth-child(3) {{ background: #4B3B31; }}
  .title {{ color: var(--muted); font-size: 17px; letter-spacing: .02em; }}
  .title b {{ color: var(--paper); font-weight: 600; }}
  .badge {{
    margin-left: auto;
    color: var(--orange);
    border: 1px solid rgba(244,102,35,.42);
    background: rgba(244,102,35,.08);
    padding: 5px 10px;
    border-radius: 999px;
    font: 600 12px/1 'JetBrains Mono', monospace;
    letter-spacing: .08em;
  }}
  .terminal {{
    padding: 34px 42px 40px;
    font-family: 'JetBrains Mono', 'DejaVu Sans Mono', monospace;
    font-size: 21px;
    line-height: 1.55;
  }}
  .entry + .entry {{ margin-top: 28px; }}
  .prompt {{ white-space: nowrap; }}
  .user {{ color: var(--orange); }}
  .at {{ color: #5D4A3D; }}
  .host {{ color: var(--paper); }}
  .path {{ color: var(--muted); margin-left: 10px; }}
  .dollar {{ color: var(--orange); margin-left: 12px; }}
  .command {{ color: var(--paper); margin-left: 12px; }}
  .output {{
    margin: 12px 0 0;
    color: #D8CCC2;
    white-space: pre-wrap;
  }}
  .output::first-line {{ color: var(--orange); }}
  .caption {{
    margin-top: 26px;
    color: var(--muted);
    font-size: 15px;
    letter-spacing: .08em;
    text-transform: uppercase;
  }}
  .caption b {{ color: var(--orange); font-weight: 600; }}
</style>
</head>
<body>
  <main class="stage">
    <div>
      <section class="window" aria-label="Powerup terminal session">
        <header class="bar">
          <div class="lights"><i class="light"></i><i class="light"></i><i class="light"></i></div>
          <div class="title"><b>powerup</b> — zsh</div>
          <div class="badge">v0.11.0</div>
        </header>
        <div class="terminal">
          {block(plan_command, plan_output)}
          {block(run_command, run_output)}
        </div>
      </section>
      <div class="caption"><b>PLAN</b> the exact command · <b>RUN</b> it · pass the exit code through</div>
    </div>
  </main>
</body>
</html>
"""


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--bin", default=os.environ.get("POWERUP_BIN", "powerup"))
    parser.add_argument("--html", type=Path, default=DEFAULT_HTML)
    parser.add_argument("--output", type=Path, default=DEFAULT_PNG)
    parser.add_argument("--chromium", default=shutil.which("chromium") or "chromium")
    args = parser.parse_args()

    binary = Path(args.bin)
    if not binary.exists() and shutil.which(args.bin):
        binary = Path(shutil.which(args.bin) or args.bin)
    if not binary.exists():
        raise SystemExit(f"Powerup binary not found: {args.bin} (build with `cargo build --release`)")

    plan_command = "powerup plan examples/hello-powerup --input who=Rust"
    run_command = "powerup run examples/hello-powerup --input who=Rust"
    plan_output = capture(binary, ["plan", "examples/hello-powerup", "--input", "who=Rust"])
    run_output = capture(binary, ["run", "examples/hello-powerup", "--input", "who=Rust"])

    args.html.parent.mkdir(parents=True, exist_ok=True)
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.html.write_text(page(plan_command, plan_output, run_command, run_output), encoding="utf-8")

    result = subprocess.run(
        [
            args.chromium,
            "--headless=new",
            "--no-sandbox",
            "--disable-gpu",
            "--hide-scrollbars",
            "--force-device-scale-factor=1",
            "--window-size=1600,900",
            f"--screenshot={args.output}",
            args.html.resolve().as_uri(),
        ],
        text=True,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
    )
    if result.returncode != 0 or not args.output.exists():
        raise SystemExit(f"Chromium screenshot failed:\n{result.stderr}")
    print(f"wrote {args.output}")


if __name__ == "__main__":
    main()
