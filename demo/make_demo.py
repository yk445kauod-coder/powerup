#!/usr/bin/env python3
"""Build the real Powerup demo from live CLI output.

The script runs the checked-in examples with the actual binary, renders
1600x900 terminal screenshots, then builds a 30 fps MP4 with a synthesized
soundtrack and a GIF from the same frames. Nothing in the visuals is a mockup:
every command and every output line comes from `powerup`.

Usage:
    python3 demo/make_demo.py --bin target/release/powerup

Dependencies for contributors: Pillow, NumPy, imageio-ffmpeg and Chromium-free
Pillow rendering. End users of Powerup need none of these.
"""

from __future__ import annotations

import argparse
import math
import os
import shutil
import subprocess
import sys
import tempfile
import wave
from dataclasses import dataclass
from pathlib import Path

try:
    import numpy as np
    from PIL import Image, ImageDraw, ImageFilter, ImageFont
except ImportError as error:  # pragma: no cover - contributor setup message
    raise SystemExit(
        "demo dependencies are missing; run: python3 -m pip install pillow numpy imageio-ffmpeg"
    ) from error

try:
    import imageio_ffmpeg
except ImportError as error:  # pragma: no cover - contributor setup message
    raise SystemExit("imageio-ffmpeg is missing; run: python3 -m pip install imageio-ffmpeg") from error

ROOT = Path(__file__).resolve().parents[1]
ASSETS = ROOT / "assets" / "demo"
LOGO = ROOT / "assets" / "logo.jpg"
MONO = "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf"
MONO_BOLD = "/usr/share/fonts/truetype/dejavu/DejaVuSansMono-Bold.ttf"
SANS = "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
SANS_BOLD = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf"

W, H = 1600, 900
FPS = 30
ORANGE = (244, 102, 35)
ORANGE_SOFT = (255, 145, 88)
PAPER = (247, 241, 234)
MUTED = (167, 154, 143)
INK = (21, 17, 14)
DARK = (11, 9, 8)
GREEN = (104, 207, 151)
RED = (235, 103, 98)
LAVENDER = (185, 167, 255)

VERSION = "0.13.0"


@dataclass
class Command:
    label: str
    command: str
    output: str
    caption: str


@dataclass
class Session:
    command: str
    lines: list[str]
    type_start: float
    type_end: float
    output_start: float
    output_end: float
    hold_end: float
    char_times: list[float]
    line_times: list[float]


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
            f"`powerup {' '.join(args)}` failed with {result.returncode}\n{result.stderr}"
        )
    return result.stdout.rstrip("\n")


def capture_commands(binary: Path) -> list[Command]:
    return [
        Command(
            "PLAN",
            "powerup plan examples/greeting-flow --input who=Rust --input signature=Powerup",
            capture(
                binary,
                [
                    "plan",
                    "examples/greeting-flow",
                    "--input",
                    "who=Rust",
                    "--input",
                    "signature=Powerup",
                ],
            ),
            "See the exact child powerup, command and condition before anything runs.",
        ),
        Command(
            "RUN",
            "powerup run examples/greeting-flow --input who=Rust --input signature=Powerup",
            capture(
                binary,
                [
                    "run",
                    "examples/greeting-flow",
                    "--input",
                    "who=Rust",
                    "--input",
                    "signature=Powerup",
                ],
            ),
            "Execute the flow, capture stdout and pass the real exit code through.",
        ),
        Command(
            "TEST",
            "powerup test examples/greeting-flow",
            capture(binary, ["test", "examples/greeting-flow"]),
            "Declarative tests run the same contract, without a server or build step.",
        ),
        Command(
            "GRAPH",
            "powerup graph examples",
            capture(binary, ["graph", "examples"]),
            "Resolve child powerups, spot missing edges and catch cycles before CI.",
        ),
    ]


def font(path: str, size: int) -> ImageFont.FreeTypeFont:
    return ImageFont.truetype(path, size)


def background() -> Image.Image:
    yy, xx = np.mgrid[0:H, 0:W].astype(np.float32)
    nx = xx / W
    ny = yy / H
    image = np.zeros((H, W, 3), dtype=np.float32)
    image[:] = DARK

    def glow(cx: float, cy: float, radius: float, color: tuple[int, int, int], strength: float) -> None:
        nonlocal image
        distance = ((nx - cx) ** 2 + (ny - cy) ** 2) / (radius**2)
        falloff = np.exp(-distance * 2.4)
        image += np.array(color, dtype=np.float32) * falloff[..., None] * strength

    glow(0.52, -0.12, 0.55, ORANGE, 0.22)
    glow(0.08, 1.05, 0.52, LAVENDER, 0.06)
    glow(0.9, 0.95, 0.4, ORANGE, 0.05)

    vignette = np.clip(1.25 - 0.9 * (((nx - 0.5) ** 2 + (ny - 0.5) ** 2) ** 0.5), 0.0, 1.0)
    image *= vignette[..., None]

    rng = np.random.default_rng(7)
    image += rng.normal(0, 2.2, (H, W, 1))
    return Image.fromarray(np.clip(image, 0, 255).astype(np.uint8), "RGB")


def rounded_mask(size: int, radius: int) -> Image.Image:
    mask = Image.new("L", (size, size), 0)
    ImageDraw.Draw(mask).rounded_rectangle((0, 0, size - 1, size - 1), radius=radius, fill=255)
    return mask


def logo_tile(size: int) -> Image.Image:
    source = Image.open(LOGO).convert("RGB")
    # The mark is the white tile inside the brand image.
    tile = source.crop((348, 66, 772, 490)).resize((size, size), Image.Resampling.LANCZOS)
    tile.putalpha(rounded_mask(size, max(8, int(size * 0.22))))
    return tile


def draw_shadow(
    image: Image.Image, box: tuple[int, int, int, int], radius: int, spread: int = 26
) -> None:
    layer = Image.new("RGBA", image.size, (0, 0, 0, 0))
    draw = ImageDraw.Draw(layer)
    x0, y0, x1, y1 = box
    for offset in range(spread, 0, -2):
        alpha = int(3 + (spread - offset) * 0.9)
        draw.rounded_rectangle(
            (x0 - offset, y0 - offset + 12, x1 + offset, y1 + offset + 12),
            radius=radius + offset,
            fill=(0, 0, 0, alpha),
        )
    layer = layer.filter(ImageFilter.GaussianBlur(spread / 3))
    base = image.convert("RGBA")
    base.alpha_composite(layer)
    image.paste(base.convert(image.mode))


def terminal_window(
    image: Image.Image,
    draw: ImageDraw.ImageDraw,
    box: tuple[int, int, int, int],
    label: str,
) -> tuple[int, int, int, int]:
    x0, y0, x1, y1 = box
    radius = 22
    draw_shadow(image, box, radius)
    draw.rounded_rectangle(box, radius=radius, fill=(24, 19, 16), outline=(67, 48, 38), width=1)
    draw.rounded_rectangle((x0, y0, x1, y0 + 58), radius=radius, fill=(37, 28, 23))
    draw.rectangle((x0, y0 + 40, x1, y0 + 58), fill=(37, 28, 23))
    draw.line((x0, y0 + 58, x1, y0 + 58), fill=(70, 49, 38), width=1)

    for index, color in enumerate([ORANGE, (122, 91, 69), (75, 59, 49)]):
        cx = x0 + 28 + index * 19
        draw.ellipse((cx - 6, y0 + 23, cx + 6, y0 + 35), fill=color)

    title_font = font(MONO, 16)
    draw.text((x0 + 105, y0 + 19), "powerup", font=font(MONO_BOLD, 16), fill=PAPER)
    draw.text((x0 + 185, y0 + 19), "— zsh", font=title_font, fill=MUTED)

    badge_font = font(MONO_BOLD, 12)
    badge = f"{label} · v{VERSION}"
    badge_width = int(draw.textlength(badge, font=badge_font)) + 24
    draw.rounded_rectangle(
        (x1 - badge_width - 22, y0 + 14, x1 - 22, y0 + 44),
        radius=15,
        fill=(50, 31, 22),
        outline=(112, 64, 38),
    )
    draw.text((x1 - badge_width - 10, y0 + 21), badge, font=badge_font, fill=ORANGE_SOFT)

    return x0 + 42, y0 + 92, x1 - 42, y1 - 34


def fit_mono(
    draw: ImageDraw.ImageDraw,
    lines: list[str],
    width: int,
    start: int = 20,
    max_height: int | None = None,
    line_count: int | None = None,
) -> ImageFont.FreeTypeFont:
    for size in range(start, 10, -1):
        candidate = font(MONO, size)
        if lines and max(draw.textlength(line, font=candidate) for line in lines) > width:
            continue
        if max_height is not None and line_count is not None:
            if int(size * 1.58) * line_count > max_height:
                continue
        return candidate
    return font(MONO, 10)


def line_color(line: str) -> tuple[int, int, int]:
    stripped = line.strip()
    if stripped.startswith("✦"):
        return ORANGE
    if stripped.startswith("✓"):
        return GREEN
    if stripped.startswith("→") or " → " in stripped:
        return GREEN
    if "missing" in stripped.lower() or "error" in stripped.lower():
        return RED
    if stripped.startswith("✗"):
        return RED
    return (216, 204, 194)


def draw_prompt(
    draw: ImageDraw.ImageDraw,
    x: int,
    y: int,
    command: str,
    font_size: int,
) -> int:
    prompt_font = font(MONO_BOLD, font_size)
    path_font = font(MONO, font_size)
    cursor_font = font(MONO, font_size)
    x0 = x
    draw.text((x0, y), "dev", font=prompt_font, fill=ORANGE)
    x0 += int(draw.textlength("dev", font=prompt_font))
    draw.text((x0, y), "@", font=path_font, fill=(93, 74, 61))
    x0 += int(draw.textlength("@", font=path_font))
    draw.text((x0, y), "powerup", font=prompt_font, fill=PAPER)
    x0 += int(draw.textlength("powerup", font=prompt_font))
    draw.text((x0, y), " ~/powerup", font=path_font, fill=MUTED)
    x0 += int(draw.textlength(" ~/powerup", font=path_font))
    draw.text((x0, y), " $ ", font=prompt_font, fill=ORANGE)
    x0 += int(draw.textlength(" $ ", font=prompt_font))
    draw.text((x0, y), command, font=path_font, fill=PAPER)
    return y + int(font_size * 1.55)


def screenshot_header(image: Image.Image, draw: ImageDraw.ImageDraw, label: str, caption: str) -> None:
    tile = logo_tile(58)
    image.paste(tile, (72, 38), tile)
    draw.text((148, 42), "Powerup", font=font(SANS_BOLD, 27), fill=PAPER)
    draw.text(
        (148, 76),
        "Capability packages that people and agents can inspect, validate and run.",
        font=font(SANS, 14),
        fill=MUTED,
    )

    badge = f"REAL CLI OUTPUT · {label}"
    badge_font = font(MONO_BOLD, 12)
    badge_width = int(draw.textlength(badge, font=badge_font)) + 28
    draw.rounded_rectangle(
        (W - badge_width - 72, 44, W - 72, 78),
        radius=17,
        fill=(51, 31, 22),
        outline=(120, 67, 39),
    )
    draw.text((W - badge_width - 58, 52), badge, font=badge_font, fill=ORANGE_SOFT)

    draw.text((72, 844), caption, font=font(SANS, 15), fill=MUTED)
    draw.line((72, 826, 1528, 826), fill=(59, 43, 35), width=1)


def render_screenshot(
    path: Path,
    blocks: list[tuple[str, str]],
    label: str,
    caption: str,
) -> None:
    base = background().convert("RGBA")
    draw = ImageDraw.Draw(base)
    screenshot_header(base, draw, label, caption)
    content_x, content_y, content_w, content_bottom = terminal_window(
        base, draw, (80, 116, 1520, 796), label
    )

    all_lines = [line for _, output in blocks for line in output.splitlines()]
    all_lines.extend(command for command, _ in blocks)
    line_count = len(all_lines) + len(blocks) + 1
    body_font = fit_mono(
        draw,
        all_lines,
        content_w,
        start=21,
        max_height=max(1, content_bottom - content_y),
        line_count=line_count,
    )
    line_height = int(body_font.size * 1.58)
    y = content_y

    for index, (command, output) in enumerate(blocks):
        if index:
            y += int(line_height * 0.8)
        y = draw_prompt(draw, content_x, y, command, body_font.size)
        for line in output.splitlines():
            draw.text(
                (content_x, y),
                line,
                font=body_font,
                fill=line_color(line),
            )
            y += line_height

    base.convert("RGB").save(path, quality=95)
    print(f"wrote {path.relative_to(ROOT)}")


def build_sessions(commands: list[Command]) -> tuple[list[Session], float]:
    sessions: list[Session] = []
    clock = 2.35
    for command in commands:
        lines = command.output.splitlines()
        type_duration = min(2.4, max(0.85, len(command.command) * 0.022))
        output_duration = min(2.35, max(0.65, len(lines) * 0.075))
        type_start = clock
        type_end = type_start + type_duration
        output_start = type_end + 0.22
        output_end = output_start + output_duration
        hold_end = output_end + 1.05
        char_times = [
            type_start + type_duration * (index + 1) / max(1, len(command.command))
            for index in range(len(command.command))
        ]
        line_times = [
            output_start + output_duration * (index + 1) / max(1, len(lines))
            for index in range(len(lines))
        ]
        sessions.append(
            Session(
                command.command,
                lines,
                type_start,
                type_end,
                output_start,
                output_end,
                hold_end,
                char_times,
                line_times,
            )
        )
        clock = hold_end
    return sessions, clock + 2.6


def draw_intro(image: Image.Image, draw: ImageDraw.ImageDraw, progress: float) -> None:
    tile = logo_tile(214)
    x = (W - tile.width) // 2
    y = 220 - int((1 - progress) * 22)
    image.paste(tile, (x, y), tile)
    title = "Powerup"
    title_font = font(SANS_BOLD, 64)
    title_width = draw.textlength(title, font=title_font)
    draw.text(((W - title_width) / 2, y + 258), title, font=title_font, fill=PAPER)
    subtitle = "Inspect. Validate. Run. Compose."
    subtitle_font = font(SANS, 24)
    subtitle_width = draw.textlength(subtitle, font=subtitle_font)
    draw.text(
        ((W - subtitle_width) / 2, y + 342),
        subtitle,
        font=subtitle_font,
        fill=MUTED,
    )
    rule_width = int(96 * progress)
    draw.rounded_rectangle(
        ((W - rule_width) // 2, y + 398, (W + rule_width) // 2, y + 403),
        radius=3,
        fill=ORANGE,
    )
    footer = "A real CLI session · no mockup"
    footer_font = font(MONO, 14)
    footer_width = draw.textlength(footer, font=footer_font)
    draw.text(
        ((W - footer_width) / 2, y + 434),
        footer,
        font=footer_font,
        fill=(137, 120, 107),
    )


def draw_video_frame(
    background_image: Image.Image,
    sessions: list[Session],
    time: float,
    total: float,
) -> Image.Image:
    image = background_image.copy().convert("RGBA")
    draw = ImageDraw.Draw(image)

    intro_end = sessions[0].type_start - 0.35
    if time < intro_end:
        progress = min(1.0, max(0.0, time / intro_end))
        draw_intro(image, draw, progress)
        return image.convert("RGB")

    if time >= sessions[-1].hold_end:
        outro = (time - sessions[-1].hold_end) / max(0.01, total - sessions[-1].hold_end)
        draw_intro(image, draw, min(1.0, outro * 1.6))
        return image.convert("RGB")

    session_index = 0
    for index, session in enumerate(sessions):
        if time >= session.type_start:
            session_index = index
    session = sessions[session_index]
    content_x, content_y, content_w, content_bottom = terminal_window(
        image,
        draw,
        (70, 112, 1530, 792),
        f"REAL SESSION · {session_index + 1:02d}/{len(sessions):02d}",
    )

    typed_progress = min(1.0, max(0.0, (time - session.type_start) / max(0.01, session.type_end - session.type_start)))
    typed = session.command[: int(len(session.command) * typed_progress)]
    if time < session.output_start:
        typed = session.command
    lines = session.lines
    body_font = fit_mono(
        draw,
        [session.command, *lines],
        content_w,
        start=19,
        max_height=max(1, content_bottom - content_y),
        line_count=len(lines) + 2,
    )
    line_height = int(body_font.size * 1.58)
    y = draw_prompt(draw, content_x, content_y, typed, body_font.size)

    if time < session.type_end:
        cursor_x = content_x + int(
            draw.textlength(f"dev@powerup ~/powerup $ {typed}", font=body_font)
        )
        if int(time * 3) % 2 == 0:
            draw.text((cursor_x + 2, y - line_height + 2), "▋", font=body_font, fill=ORANGE)
    else:
        shown = 0
        if time >= session.output_start:
            shown = int(
                len(lines)
                * (time - session.output_start)
                / max(0.01, session.output_end - session.output_start)
            )
        for line in lines[:shown]:
            draw.text((content_x, y), line, font=body_font, fill=line_color(line))
            y += line_height
        if time >= session.output_end:
            if int(time * 3) % 2 == 0:
                draw.text((content_x, y + 2), "▋", font=body_font, fill=ORANGE)
        elif int(time * 3) % 2 == 0:
            draw.text((content_x, y + 2), "▋", font=body_font, fill=ORANGE)

    if session.output_end <= time <= session.output_end + 0.16:
        flash = Image.new("RGBA", image.size, (*ORANGE, 26))
        image = Image.alpha_composite(image, flash)
        draw = ImageDraw.Draw(image)
        draw.rectangle((70, 792, 1530, 794), fill=ORANGE)

    progress = min(1.0, max(0.0, time / total))
    draw.rounded_rectangle((70, 826, 1530, 830), radius=2, fill=(47, 35, 29))
    draw.rounded_rectangle((70, 826, 70 + int(1460 * progress), 830), radius=2, fill=ORANGE)
    caption = commands_for_caption[session_index]
    draw.text((70, 846), caption, font=font(SANS, 15), fill=MUTED)
    return image.convert("RGB")


commands_for_caption = [
    "01  PLAN   inspect the exact child powerup and command before execution",
    "02  RUN    execute, capture stdout, and pass the exit code through",
    "03  TEST   prove the contract with declarative tests",
    "04  GRAPH  resolve composition and catch missing edges or cycles",
]


def synthesize_audio(sessions: list[Session], total: float, path: Path) -> None:
    sample_rate = 44100
    samples = int(total * sample_rate)
    audio = np.zeros(samples, dtype=np.float32)
    t = np.arange(samples) / sample_rate

    # Soft ambient bed: a slow, warm chord under the terminal.
    bed = (
        np.sin(2 * np.pi * 55.0 * t) * 0.018
        + np.sin(2 * np.pi * 110.0 * t) * 0.012
        + np.sin(2 * np.pi * 164.81 * t) * 0.008
        + np.sin(2 * np.pi * 220.0 * t) * 0.005
    )
    swell = 0.55 + 0.45 * np.sin(2 * np.pi * 0.08 * t - 1.1)
    fade_in = np.clip(t / 1.2, 0.0, 1.0)
    fade_out = np.clip((total - t) / 1.8, 0.0, 1.0)
    audio += bed * swell * fade_in * fade_out

    rng = np.random.default_rng(11)

    def add_click(at: float, volume: float = 0.09, tone: float = 1900.0) -> None:
        start = int(at * sample_rate)
        if start >= samples:
            return
        length = int(0.028 * sample_rate)
        end = min(samples, start + length)
        local = np.arange(end - start) / sample_rate
        noise = rng.normal(0, 1, end - start) * np.exp(-local * 95)
        ping = np.sin(2 * np.pi * tone * local) * np.exp(-local * 70)
        audio[start:end] += (noise * 0.7 + ping * 0.3) * volume

    for session in sessions:
        add_click(session.type_start, 0.05, 900.0)
        for index, at in enumerate(session.char_times):
            if index % 2 == 0:
                add_click(at, 0.055 if index % 4 else 0.07, 1700.0 + (index % 5) * 80)
        for index, at in enumerate(session.line_times):
            add_click(at, 0.035, 2300.0 + (index % 3) * 120)

    # A short major chime when the run session completes.
    run_session = sessions[1]
    chime_start = run_session.output_end
    for offset, frequency in [(0.0, 523.25), (0.11, 659.25), (0.22, 783.99)]:
        start = int((chime_start + offset) * sample_rate)
        length = int(0.55 * sample_rate)
        end = min(samples, start + length)
        if start >= samples:
            continue
        local = np.arange(end - start) / sample_rate
        envelope = np.exp(-local * 5.5) * np.minimum(1.0, local * 80)
        audio[start:end] += np.sin(2 * np.pi * frequency * local) * envelope * 0.09

    # Gentle transitions between commands.
    for session in sessions[1:]:
        start = int((session.type_start - 0.3) * sample_rate)
        length = int(0.35 * sample_rate)
        end = min(samples, start + length)
        if start >= samples:
            continue
        local = np.arange(end - start) / sample_rate
        sweep = np.sin(2 * np.pi * (400 + 1100 * local / 0.35) * local)
        envelope = np.sin(np.pi * local / 0.35) * 0.03
        audio[start:end] += sweep * envelope

    peak = float(np.max(np.abs(audio))) or 1.0
    audio = np.clip(audio / peak * 0.75, -1.0, 1.0)
    pcm = (audio * 32767).astype(np.int16)
    with wave.open(str(path), "wb") as handle:
        handle.setnchannels(1)
        handle.setsampwidth(2)
        handle.setframerate(sample_rate)
        handle.writeframes(pcm.tobytes())


def encode_video(
    background_image: Image.Image,
    sessions: list[Session],
    total: float,
    audio_path: Path,
    mp4_path: Path,
) -> None:
    ffmpeg = imageio_ffmpeg.get_ffmpeg_exe()
    command = [
        ffmpeg,
        "-y",
        "-f",
        "rawvideo",
        "-pix_fmt",
        "rgb24",
        "-s",
        f"{W}x{H}",
        "-r",
        str(FPS),
        "-i",
        "-",
        "-i",
        str(audio_path),
        "-c:v",
        "libx264",
        "-preset",
        "medium",
        "-crf",
        "18",
        "-pix_fmt",
        "yuv420p",
        "-c:a",
        "aac",
        "-b:a",
        "192k",
        "-shortest",
        str(mp4_path),
    ]
    process = subprocess.Popen(
        command,
        stdin=subprocess.PIPE,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.PIPE,
    )
    assert process.stdin is not None
    frame_count = int(total * FPS)
    for frame_index in range(frame_count):
        time = frame_index / FPS
        frame = draw_video_frame(background_image, sessions, time, total)
        process.stdin.write(frame.tobytes())
    process.stdin.close()
    stderr = process.stderr.read().decode("utf-8", "replace") if process.stderr else ""
    return_code = process.wait()
    if return_code != 0:
        raise SystemExit(f"ffmpeg failed with {return_code}\n{stderr}")
    print(f"wrote {mp4_path.relative_to(ROOT)} ({frame_count} frames)")


def encode_gif(mp4_path: Path, gif_path: Path) -> None:
    ffmpeg = imageio_ffmpeg.get_ffmpeg_exe()
    filter_graph = (
        "fps=12,scale=900:-1:flags=lanczos,split[s0][s1];"
        "[s0]palettegen=max_colors=128[p];[s1][p]paletteuse=dither=bayer"
    )
    result = subprocess.run(
        [
            ffmpeg,
            "-y",
            "-i",
            str(mp4_path),
            "-vf",
            filter_graph,
            "-loop",
            "0",
            str(gif_path),
        ],
        stdout=subprocess.DEVNULL,
        stderr=subprocess.PIPE,
        text=True,
    )
    if result.returncode != 0:
        raise SystemExit(f"GIF encoding failed:\n{result.stderr}")
    print(f"wrote {gif_path.relative_to(ROOT)}")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--bin", default=os.environ.get("POWERUP_BIN", "powerup"))
    parser.add_argument("--skip-video", action="store_true")
    args = parser.parse_args()

    binary = Path(args.bin)
    if not binary.exists() and shutil.which(args.bin):
        binary = Path(shutil.which(args.bin) or args.bin)
    if not binary.exists():
        raise SystemExit(f"Powerup binary not found: {args.bin} (build with `cargo build --release`)")

    ASSETS.mkdir(parents=True, exist_ok=True)
    commands = capture_commands(binary)

    render_screenshot(
        ASSETS / "screenshot-plan.png",
        [(commands[0].command, commands[0].output)],
        "PLAN",
        "01 / PLAN — inspect the exact child powerup and command before execution",
    )
    render_screenshot(
        ASSETS / "screenshot-run.png",
        [(commands[1].command, commands[1].output), (commands[2].command, commands[2].output)],
        "RUN + TEST",
        "02 / RUN + TEST — execute the flow, then prove the contract",
    )
    render_screenshot(
        ASSETS / "screenshot-graph.png",
        [(commands[3].command, commands[3].output)],
        "GRAPH",
        "03 / GRAPH — composition is visible, including missing edges and cycles",
    )

    if args.skip_video:
        return

    sessions, total = build_sessions(commands)
    with tempfile.TemporaryDirectory(prefix="powerup-demo-") as tmp:
        audio_path = Path(tmp) / "soundtrack.wav"
        synthesize_audio(sessions, total, audio_path)
        encode_video(background(), sessions, total, audio_path, ASSETS / "powerup-demo.mp4")
    encode_gif(ASSETS / "powerup-demo.mp4", ASSETS / "demo.gif")


if __name__ == "__main__":
    main()
