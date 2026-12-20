#!/usr/bin/env python3
"""Check SDR block-area composition with the desktop CLI, FFmpeg and Vulkan."""
import argparse
import json
from pathlib import Path
import runpy
import subprocess
import tempfile
import zipfile


def make_fixture(folder, identity=False):
    # Reuse the two-second green test chart. A static red block covers the centre.
    fixture = runpy.run_path(str(Path(__file__).with_name("check-render-resolution.py")))
    fixture["make_chart"](folder)
    chart = json.loads((folder / "chart.json").read_text())
    chart["blockAreaList"] = [{
        "topRightPercentage": {"x": .65, "y": .65},
        "bottomLeftPercentage": {"x": .35, "y": .35},
        "appearTime": 0, "enableTime": 0, "disableTime": 3, "disappearTime": 3,
        "isSubtract": False, "moveEvents": [], "rotateEvents": [], "scaleEvents": [],
    }]
    # Local pass must sample the block, not just the green background. The
    # overlapping global pass must read the *result* of the local pass.
    extra = {"bpm": 120, "effects": [
        {"start": [0, 0, 1], "end": [3, 0, 1], "shader": "/local.glsl", "vars": {}},
        {"start": [1, 0, 1], "end": [2, 0, 1], "shader": "/global.glsl", "global": True, "vars": {}},
    ]}
    header = """#version 100
precision mediump float;
varying lowp vec2 uv;
uniform sampler2D screenTexture;
void main() {
    vec4 c = texture2D(screenTexture, uv);
"""
    if identity:
        # A flash at (25%, 75%) falls off a 320x180 canvas if the emitter
        # uses the headless window dimensions instead of the target viewport.
        line = chart["judgeLineList"][0]
        line["judgeLineMoveEvents"][0].update(start=.25, end=.25, start2=.25, end2=.25)
        extra["effects"] = [dict(extra["effects"][0], shader="/identity.glsl", **{"global": True})]
    path = folder / "blocks.pez"
    with zipfile.ZipFile(path, "w", zipfile.ZIP_DEFLATED) as out:
        for name in ["song.wav", "background.png", "info.txt"]:
            out.write(folder / name, name)
        out.writestr("chart.json", json.dumps(chart))
        out.writestr("extra.json", json.dumps(extra))
        if identity:
            out.writestr("identity.glsl", header + "    gl_FragColor = c;\n}")
        out.writestr("local.glsl", header + "    gl_FragColor = c.r > c.g ? vec4(0.,0.,1.,1.) : c;\n}")
        out.writestr("global.glsl", header + "    gl_FragColor = c.b > .9 ? vec4(1.,1.,0.,1.) : c;\n}")
    return path


def check(path, disabled):
    # Average over the central region and scan frames so preroll length is immaterial.
    rgb = subprocess.check_output([
        "ffmpeg", "-v", "error", "-i", str(path), "-vf", "crop=48:24,scale=1:1:flags=area",
        "-f", "rawvideo", "-pix_fmt", "rgb24", "-"
    ])
    colors = []
    for r, g, b in zip(rgb[::3], rgb[1::3], rgb[2::3]):
        if b > 150 and r < 80 and g < 80:
            colors.append("blue")
        elif r > 150 and g > 150 and b < 80:
            colors.append("yellow")
        elif r > g + 20 and r > b + 10:
            colors.append("red")
    if disabled:
        assert "red" in colors and not {"blue", "yellow"}.intersection(colors), colors
    else:
        for color in ["blue", "yellow", "blue", "red"]:
            assert color in colors, (color, colors)
            colors = colors[colors.index(color) + 1:]


def check_hit(binary, assets, folder):
    chart = make_fixture(folder, identity=True)
    # Compare peak luminance around the hit with the particle-free baseline.
    # Both renders contain the same note head and line.
    peaks = []
    for label, flags in [("off", ["--no-particle"]), ("on", [])]:
        path = folder / f"hit-{label}.mp4"
        subprocess.run([
            str(binary.resolve()), "--assets", str(assets.resolve()),
            "-i", str(chart), "-o", str(path), "-r", "320x180", "--fps", "30",
            "--encoder", "cpu", "--audio-format", "aac", "--dim", "95",
            "--ui", "none", "--ui-above-ba", *flags,
        ], check=True, timeout=180)
        luminance = subprocess.check_output([
            "ffmpeg", "-v", "error", "-i", str(path), "-vf",
            "crop=32:26:64:122,scale=1:1:flags=area", "-pix_fmt", "gray", "-f", "rawvideo", "-"
        ])
        peaks.append(max(luminance))
    assert peaks[1] > peaks[0] + 5, peaks
    print("Passed off-centre particle placement", peaks)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    parser.add_argument("assets", type=Path)
    args = parser.parse_args()
    with tempfile.TemporaryDirectory(prefix="phi-block-shaders-") as temp:
        chart = make_fixture(Path(temp))
        for index, (samples, flags) in enumerate([(1, []), (4, ["--ui-above-ba"]), (4, ["--no-effect"])]):
            path = Path(temp) / f"test-{index}.mp4"
            subprocess.run([
                str(args.binary.resolve()), "--assets", str(args.assets.resolve()),
                "-i", str(chart), "-o", str(path), "-r", "320x180", "--fps", "15",
                "--encoder", "cpu", "--audio-format", "aac", "--no-particle",
                "--sample-count", str(samples), *flags,
            ], check=True, timeout=180)
            check(path, "--no-effect" in flags)
            print(f"Passed MSAA {samples}x {flags}")
        check_hit(args.binary, args.assets, Path(temp))


if __name__ == "__main__":
    main()
