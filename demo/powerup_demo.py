"""Build and render the Powerup brand/demo scene with Blender.

Usage:
    blender -b --python demo/powerup_demo.py -- --mode all

Modes: stills, animation, all. The script writes assets/demo/*.png, MP4 and
demo/powerup-demo.blend. It is intentionally self-contained so the visuals can
be regenerated on a clean Blender install.
"""

from __future__ import annotations

import argparse
import math
import random
import sys
from pathlib import Path

import bpy

ROOT = Path(__file__).resolve().parents[1]
ASSET_DIR = ROOT / "assets" / "demo"
BLEND_PATH = ROOT / "demo" / "powerup-demo.blend"

FONT_DISPLAY = "/usr/share/fonts/opentype/inter/InterDisplay-Bold.otf"
FONT_BODY = "/usr/share/fonts/opentype/inter/Inter-Regular.otf"
FONT_MONO = "/usr/share/fonts/truetype/jetbrains-mono/JetBrainsMono-Regular.ttf"

ORANGE = "#F46623"
PAPER = "#F7F1EA"
MUTED = "#A79A8F"
LAVENDER = "#B9A7FF"


def srgb_channel(value: int) -> float:
    c = value / 255.0
    return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 3.0


def rgb(hex_value: str) -> tuple[float, float, float, float]:
    hex_value = hex_value.lstrip("#")
    return (
        srgb_channel(int(hex_value[0:2], 16)),
        srgb_channel(int(hex_value[2:4], 16)),
        srgb_channel(int(hex_value[4:6], 16)),
        1.0,
    )


def make_material(
    name: str,
    color: str,
    *,
    roughness: float = 0.4,
    metallic: float = 0.0,
    emission: str | None = None,
    emission_strength: float = 0.0,
    transmission: float = 0.0,
):
    material = bpy.data.materials.new(name)
    material.use_nodes = True
    bsdf = material.node_tree.nodes.get("Principled BSDF")
    bsdf.inputs["Base Color"].default_value = rgb(color)
    bsdf.inputs["Roughness"].default_value = roughness
    bsdf.inputs["Metallic"].default_value = metallic
    bsdf.inputs["Transmission Weight"].default_value = transmission
    if emission:
        bsdf.inputs["Emission Color"].default_value = rgb(emission)
        bsdf.inputs["Emission Strength"].default_value = emission_strength
    return material


def make_emission(name: str, color: str, strength: float):
    material = bpy.data.materials.new(name)
    material.use_nodes = True
    nodes = material.node_tree.nodes
    nodes.clear()
    output = nodes.new("ShaderNodeOutputMaterial")
    emission = nodes.new("ShaderNodeEmission")
    emission.inputs["Color"].default_value = rgb(color)
    emission.inputs["Strength"].default_value = strength
    material.node_tree.links.new(emission.outputs["Emission"], output.inputs["Surface"])
    return material


def new_collection(name: str):
    collection = bpy.data.collections.new(name)
    bpy.context.scene.collection.children.link(collection)
    return collection


def link_only(obj, collection) -> None:
    for current in list(obj.users_collection):
        current.objects.unlink(obj)
    collection.objects.link(obj)


def activate(obj) -> None:
    bpy.ops.object.select_all(action="DESELECT")
    obj.select_set(True)
    bpy.context.view_layer.objects.active = obj


def rounded_box(
    name: str,
    size: tuple[float, float, float],
    location: tuple[float, float, float],
    collection,
    material,
    *,
    bevel: float = 0.08,
    segments: int = 6,
    rotation: tuple[float, float, float] = (0, 0, 0),
):
    bpy.ops.mesh.primitive_cube_add(size=2, location=location, rotation=rotation)
    obj = bpy.context.object
    obj.name = name
    obj.dimensions = size
    activate(obj)
    bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
    if bevel:
        modifier = obj.modifiers.new("soft edges", "BEVEL")
        modifier.width = bevel
        modifier.segments = segments
        modifier.limit_method = "ANGLE"
    obj.data.materials.append(material)
    link_only(obj, collection)
    return obj


def text_object(
    name: str,
    body: str,
    size: float,
    location: tuple[float, float, float],
    collection,
    material,
    *,
    font_path: str = FONT_BODY,
    align_x: str = "LEFT",
    align_y: str = "TOP",
    line_spacing: float = 1.0,
    extrude: float = 0.002,
    rotation: tuple[float, float, float] = (math.pi / 2, 0, 0),
):
    curve = bpy.data.curves.new(name, type="FONT")
    curve.body = body
    curve.size = size
    curve.align_x = align_x
    curve.align_y = align_y
    curve.space_line = line_spacing
    curve.extrude = extrude
    curve.resolution_u = 3
    try:
        curve.font = bpy.data.fonts.load(font_path, check_existing=True)
    except Exception:
        pass
    obj = bpy.data.objects.new(name, curve)
    collection.objects.link(obj)
    obj.location = location
    obj.rotation_euler = rotation
    obj.data.materials.append(material)
    return obj


def panel(
    name: str,
    location: tuple[float, float, float],
    yaw_degrees: float,
    width: float,
    height: float,
    title: str,
    lines: str,
    collection,
    *,
    title_material,
    body_material,
    panel_material,
    accent_material,
    title_size: float = 0.135,
    body_size: float = 0.125,
):
    rig = bpy.data.objects.new(f"{name} rig", None)
    collection.objects.link(rig)
    rig.location = location
    rig.rotation_euler = (0, math.radians(yaw_degrees), 0)

    body = rounded_box(
        f"{name} body",
        (width, 0.10, height),
        (0, 0, 0),
        collection,
        panel_material,
        bevel=0.11,
        segments=8,
    )
    body.parent = rig

    accent = rounded_box(
        f"{name} accent",
        (width - 0.22, 0.022, 0.035),
        (0, -0.058, height / 2 - 0.10),
        collection,
        accent_material,
        bevel=0.012,
        segments=4,
    )
    accent.parent = rig

    title_obj = text_object(
        f"{name} title",
        title,
        title_size,
        (-width / 2 + 0.20, -0.075, height / 2 - 0.25),
        collection,
        title_material,
        font_path=FONT_DISPLAY,
    )
    title_obj.parent = rig

    body_obj = text_object(
        f"{name} copy",
        lines,
        body_size,
        (-width / 2 + 0.20, -0.075, height / 2 - 0.48),
        collection,
        body_material,
        font_path=FONT_MONO,
        line_spacing=1.08,
    )
    body_obj.parent = rig
    return rig


def irregular_disc(name: str, collection, material, *, radius: float = 1.16):
    segments = 160
    half_depth = 0.028
    vertices = []
    for side in (-1, 1):
        for index in range(segments):
            angle = math.tau * index / segments
            r = radius + 0.035 * math.sin(5 * angle + 0.4) + 0.018 * math.sin(9 * angle + 1.7)
            vertices.append((r * math.cos(angle), side * half_depth, r * math.sin(angle)))
    faces = [tuple(range(segments)), tuple(range(segments, segments * 2))[::-1]]
    for index in range(segments):
        nxt = (index + 1) % segments
        faces.append((index, nxt, segments + nxt, segments + index))
    mesh = bpy.data.meshes.new(name)
    mesh.from_pydata(vertices, [], faces)
    mesh.validate()
    mesh.update()
    obj = bpy.data.objects.new(name, mesh)
    collection.objects.link(obj)
    obj.data.materials.append(material)
    for polygon in obj.data.polygons:
        polygon.use_smooth = True
    bevel = obj.modifiers.new("soft rim", "BEVEL")
    bevel.width = 0.018
    bevel.segments = 4
    return obj


def sparkle(name: str, collection, material, *, outer: float = 0.95, inner: float = 0.28):
    vertices = []
    for side in (-1, 1):
        for index in range(8):
            angle = math.pi / 2 - index * math.pi / 4
            radius = outer if index % 2 == 0 else inner
            vertices.append((radius * math.cos(angle), side * 0.035, radius * math.sin(angle)))
    faces = [tuple(range(8)), tuple(range(8, 16))[::-1]]
    for index in range(8):
        nxt = (index + 1) % 8
        faces.append((index, nxt, 8 + nxt, 8 + index))
    mesh = bpy.data.meshes.new(name)
    mesh.from_pydata(vertices, [], faces)
    mesh.validate()
    mesh.update()
    obj = bpy.data.objects.new(name, mesh)
    collection.objects.link(obj)
    obj.data.materials.append(material)
    bevel = obj.modifiers.new("soft sparkle", "BEVEL")
    bevel.width = 0.012
    bevel.segments = 3
    return obj

def make_light(name: str, kind: str, location, energy: float, color: str, size: float, collection):
    bpy.ops.object.light_add(type=kind, location=location)
    light = bpy.context.object
    light.name = name
    light.data.energy = energy
    light.data.color = rgb(color)[:3]
    light.visible_camera = False
    if kind == "AREA":
        light.data.shape = "DISK"
        light.data.size = size
    link_only(light, collection)
    return light


def add_backdrop(collection):
    floor = rounded_box(
        "floor",
        (28, 28, 0.10),
        (0, 0, -1.85),
        collection,
        make_material("Mat Floor", "#14100D", roughness=0.30, metallic=0.18),
        bevel=0.0,
    )
    wall = rounded_box(
        "back wall",
        (28, 0.10, 16),
        (0, 3.2, 5.0),
        collection,
        make_material("Mat Wall", "#1B1511", roughness=0.82),
        bevel=0.0,
    )
    return floor, wall


def add_halo(collection, accent_material):
    bpy.ops.mesh.primitive_torus_add(
        major_radius=2.25,
        minor_radius=0.012,
        major_segments=160,
        minor_segments=8,
        location=(0, 0.55, 1.55),
        rotation=(math.pi / 2, 0, 0),
    )
    halo = bpy.context.object
    halo.name = "orange halo"
    halo.data.materials.append(accent_material)
    link_only(halo, collection)
    return halo


def build_hero(collection):
    panel_material = make_material("Mat Panel", "#2A211A", roughness=0.26, metallic=0.22)
    white_material = make_material("Mat Tile", PAPER, roughness=0.30)
    orange_material = make_material("Mat Orange", ORANGE, roughness=0.38, metallic=0.05)
    black_material = make_material("Mat Sparkle", "#0B0908", roughness=0.24, metallic=0.20)
    accent_material = make_emission("Mat Accent Glow", ORANGE, 3.0)
    title_material = make_emission("Mat Title", ORANGE, 2.4)
    white_text = make_emission("Mat White Text", PAPER, 1.7)
    muted_text = make_emission("Mat Muted Text", MUTED, 0.8)

    add_backdrop(collection)
    add_halo(collection, accent_material)

    rig = bpy.data.objects.new("logo rig", None)
    collection.objects.link(rig)
    rig.location = (0, 0, 1.55)
    rig.rotation_euler = (math.radians(-5), math.radians(11), 0)

    tile = rounded_box(
        "logo tile",
        (3.7, 0.24, 3.7),
        (0, 0, 0),
        collection,
        white_material,
        bevel=0.22,
        segments=10,
    )
    tile.parent = rig

    disc = irregular_disc("orange disc", collection, orange_material)
    disc.location = (0, -0.16, 0.02)
    disc.parent = rig

    star = sparkle("black sparkle", collection, black_material)
    star.location = (0, -0.215, 0.04)
    star.parent = rig

    left = panel(
        "plan panel",
        (-3.8, 0.45, 2.15),
        17,
        3.05,
        2.15,
        "PLAN",
        "powerup plan hello\n\nwho = Rust\n\necho Hello, Rust!",
        collection,
        title_material=title_material,
        body_material=white_text,
        panel_material=panel_material,
        accent_material=accent_material,
        title_size=0.15,
        body_size=0.14,
    )
    left.rotation_euler = (math.radians(-2), math.radians(17), math.radians(-2))

    right = panel(
        "run panel",
        (4.0, 0.35, 1.35),
        -17,
        3.05,
        2.15,
        "RUN",
        "powerup run hello\n--input who=Rust\n\nHello, Rust!",
        collection,
        title_material=title_material,
        body_material=white_text,
        panel_material=panel_material,
        accent_material=accent_material,
        title_size=0.15,
        body_size=0.14,
    )
    right.rotation_euler = (math.radians(-1), math.radians(-17), math.radians(2))

    text_object(
        "caption",
        "ONE FORMAT  ·  THREE KINDS  ·  ANY AGENT",
        0.16,
        (0, -1.05, -1.02),
        collection,
        muted_text,
        font_path=FONT_DISPLAY,
        align_x="CENTER",
    )

    make_light("key", "AREA", (-5.0, -5.0, 7.0), 1400, "#FFF1E5", 6.0, collection)
    make_light("fill", "AREA", (5.0, -3.5, 3.0), 1200, LAVENDER, 5.0, collection)
    make_light("rim", "AREA", (0.0, 4.0, 5.0), 1200, ORANGE, 3.5, collection)

    camera = bpy.data.objects.new("hero camera", bpy.data.cameras.new("hero camera"))
    bpy.context.scene.collection.objects.link(camera)
    camera.location = (0, -9.5, 3.80)
    camera.data.lens = 24
    target = bpy.data.objects.new("hero target", None)
    bpy.context.scene.collection.objects.link(target)
    target.location = (0, 0, 1.35)
    constraint = camera.constraints.new("TRACK_TO")
    constraint.target = target
    constraint.track_axis = "TRACK_NEGATIVE_Z"
    constraint.up_axis = "UP_Y"
    return camera, rig, left, right


def build_diagram(collection):
    panel_material = make_material("Mat Diagram Panel", "#241C16", roughness=0.24, metallic=0.24)
    accent_material = make_emission("Mat Diagram Accent", ORANGE, 3.0)
    title_material = make_emission("Mat Diagram Title", ORANGE, 2.4)
    white_text = make_emission("Mat Diagram White", PAPER, 1.4)
    muted_text = make_emission("Mat Diagram Muted", MUTED, 0.8)
    add_backdrop(collection)

    cards = [
        (-5.4, "01  MANIFEST", "powerup.yaml\n\nname / inputs\nrun / flow", "declarative"),
        (-1.8, "02  VALIDATE", "powerup validate\n\nschema + docs\nkind router\nfail closed", "before run"),
        (1.8, "03  EXECUTE", "run\n\ncommand / flow\nchild steps\ncaptured state", "live output"),
        (5.4, "04  SERVE", "MCP\n\ntools / resources\nprompts", "for agents"),
    ]
    for x, title, body, note in cards:
        rig = panel(
            f"diagram {title}",
            (x, 0.0, 1.25),
            0,
            3.2,
            2.7,
            title,
            body,
            collection,
            title_material=title_material,
            body_material=white_text,
            panel_material=panel_material,
            accent_material=accent_material,
            title_size=0.17,
            body_size=0.16,
        )
        text_object(
            f"note {title}",
            note,
            0.12,
            (0.0, -0.09, -0.95),
            collection,
            muted_text,
            font_path=FONT_BODY,
            align_x="CENTER",
            align_y="TOP",
        ).parent = rig

    terminal = panel(
        "diagram terminal",
        (0.0, 0.0, -1.0),
        0,
        13.0,
        1.65,
        "LIVE CONTRACT",
        "$ powerup validate ./hello-powerup\n$ powerup run ./hello-powerup --input who=Rust",
        collection,
        title_material=title_material,
        body_material=white_text,
        panel_material=panel_material,
        accent_material=accent_material,
        title_size=0.15,
        body_size=0.16,
    )
    text_object(
        "diagram output",
        "Hello, Rust!",
        0.20,
        (-6.3, -0.09, -0.22),
        collection,
        title_material,
        font_path=FONT_MONO,
    ).parent = terminal

    for x in (-3.6, 0.0, 3.6):
        bpy.ops.mesh.primitive_cylinder_add(
            vertices=24,
            radius=0.018,
            depth=0.32,
            location=(x, -0.08, 1.25),
            rotation=(0, math.pi / 2, 0),
        )
        arrow = bpy.context.object
        arrow.name = "arrow"
        arrow.data.materials.append(accent_material)
        link_only(arrow, collection)
        bpy.ops.mesh.primitive_cone_add(
            vertices=16,
            radius1=0.075,
            radius2=0.0,
            depth=0.16,
            location=(x + 0.12, -0.08, 1.25),
            rotation=(0, math.pi / 2, 0),
        )
        head = bpy.context.object
        head.name = "arrow head"
        head.data.materials.append(accent_material)
        link_only(head, collection)

    text_object(
        "diagram title",
        "HOW A POWERUP RUNS",
        0.36,
        (0, -0.9, 3.45),
        collection,
        title_material,
        font_path=FONT_DISPLAY,
        align_x="CENTER",
    )
    text_object(
        "diagram subtitle",
        "one two-file contract  /  validate first  /  execute or serve",
        0.15,
        (0, -0.9, 3.00),
        collection,
        muted_text,
        font_path=FONT_MONO,
        align_x="CENTER",
    )

    make_light("diagram key", "AREA", (-5.0, -6.0, 8.0), 2200, "#FFF1E5", 7.0, collection)
    make_light("diagram fill", "AREA", (6.0, -3.0, 4.0), 1200, LAVENDER, 5.0, collection)
    make_light("diagram rim", "AREA", (0.0, 4.0, 5.0), 1100, ORANGE, 4.0, collection)

    camera = bpy.data.objects.new("diagram camera", bpy.data.cameras.new("diagram camera"))
    bpy.context.scene.collection.objects.link(camera)
    camera.location = (0, -20.0, 8.0)
    camera.data.type = "ORTHO"
    camera.data.ortho_scale = 15.5
    target = bpy.data.objects.new("diagram target", None)
    bpy.context.scene.collection.objects.link(target)
    target.location = (0, 0, 1.15)
    constraint = camera.constraints.new("TRACK_TO")
    constraint.target = target
    constraint.track_axis = "TRACK_NEGATIVE_Z"
    constraint.up_axis = "UP_Y"
    return camera

def configure_scene(samples: int, resolution: tuple[int, int]):
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    scene.cycles.device = "CPU"
    scene.cycles.samples = samples
    scene.cycles.use_denoising = False
    scene.cycles.max_bounces = 6
    scene.render.resolution_x = resolution[0]
    scene.render.resolution_y = resolution[1]
    scene.render.resolution_percentage = 100
    scene.render.image_settings.file_format = "PNG"
    scene.render.film_transparent = False
    scene.render.fps = 24
    scene.view_settings.exposure = 0.25
    try:
        scene.view_settings.look = "AgX - Medium High Contrast"
    except TypeError:
        pass
    scene.use_nodes = True
    tree = scene.node_tree
    tree.nodes.clear()
    render_layers = tree.nodes.new("CompositorNodeRLayers")
    glare = tree.nodes.new("CompositorNodeGlare")
    glare.glare_type = "FOG_GLOW"
    glare.quality = "HIGH"
    glare.threshold = 0.9
    glare.size = 7
    glare.mix = 0.0
    composite = tree.nodes.new("CompositorNodeComposite")
    tree.links.new(render_layers.outputs["Image"], glare.inputs["Image"])
    tree.links.new(glare.outputs["Image"], composite.inputs["Image"])
    return scene


def render_still(scene, camera, path: Path):
    scene.camera = camera
    scene.render.filepath = str(path)
    bpy.ops.render.render(write_still=True)


def animate_hero(scene, camera, logo_rig, left, right, frames: int, fps: int):
    scene.frame_start = 1
    scene.frame_end = frames
    scene.render.fps = fps
    middle = max(2, frames // 2)
    for frame, x, y, z, yaw in [
        (1, -0.9, -9.1, 3.55, -3.0),
        (middle, 0.9, -8.7, 3.85, 3.0),
        (frames, -0.9, -9.1, 3.55, -3.0),
    ]:
        scene.frame_set(frame)
        camera.location = (x, y, z)
        camera.keyframe_insert(data_path="location", frame=frame)
        logo_rig.rotation_euler[2] = math.radians(yaw)
        logo_rig.keyframe_insert(data_path="rotation_euler", index=2, frame=frame)
        left.location.z = 2.15 + (0.10 if frame == middle else 0.0)
        left.keyframe_insert(data_path="location", index=2, frame=frame)
        right.location.z = 1.35 - (0.10 if frame == middle else 0.0)
        right.keyframe_insert(data_path="location", index=2, frame=frame)
    for obj in (camera, logo_rig, left, right):
        if obj.animation_data and obj.animation_data.action:
            for fcurve in obj.animation_data.action.fcurves:
                for point in fcurve.keyframe_points:
                    point.interpolation = "BEZIER"


def parse_args() -> argparse.Namespace:
    argv = sys.argv
    argv = argv[argv.index("--") + 1 :] if "--" in argv else []
    parser = argparse.ArgumentParser()
    parser.add_argument("--mode", choices=("stills", "animation", "all"), default="all")
    parser.add_argument("--samples", type=int, default=48)
    parser.add_argument("--width", type=int, default=1600)
    parser.add_argument("--height", type=int, default=900)
    parser.add_argument("--frames", type=int, default=120)
    parser.add_argument("--fps", type=int, default=24)
    return parser.parse_args(argv)


def main() -> None:
    args = parse_args()
    random.seed(7)
    bpy.ops.wm.read_factory_settings(use_empty=True)
    ASSET_DIR.mkdir(parents=True, exist_ok=True)

    scene = configure_scene(args.samples, (args.width, args.height))
    hero_collection = new_collection("HERO")
    diagram_collection = new_collection("DIAGRAM")

    hero_camera, logo_rig, left, right = build_hero(hero_collection)
    diagram_camera = build_diagram(diagram_collection)

    hero_collection.hide_render = False
    diagram_collection.hide_render = True
    scene.camera = hero_camera

    if args.mode in ("stills", "all"):
        render_still(scene, hero_camera, ASSET_DIR / "hero.png")
        hero_collection.hide_render = True
        diagram_collection.hide_render = False
        render_still(scene, diagram_camera, ASSET_DIR / "how-it-works.png")
        hero_collection.hide_render = False
        diagram_collection.hide_render = True

    if args.mode in ("animation", "all"):
        animate_hero(scene, hero_camera, logo_rig, left, right, args.frames, args.fps)
        scene.camera = hero_camera
        scene.render.image_settings.file_format = "FFMPEG"
        scene.render.ffmpeg.format = "MPEG4"
        scene.render.ffmpeg.codec = "H264"
        scene.render.ffmpeg.constant_rate_factor = "HIGH"
        scene.render.filepath = str(ASSET_DIR / "powerup-demo.mp4")
        bpy.ops.render.render(animation=True)
        scene.render.image_settings.file_format = "PNG"

    bpy.ops.wm.save_as_mainfile(filepath=str(BLEND_PATH))
    print(f"wrote {ASSET_DIR}")


if __name__ == "__main__":
    main()
