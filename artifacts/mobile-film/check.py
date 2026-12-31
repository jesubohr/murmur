"""Decode a master, check its timing and audio and export review sheets."""

import json
import subprocess as sp
import sys
from pathlib import Path

import numpy as np

movie = Path(sys.argv[1])
out = Path("work") / (movie.stem + "-QC")
out.mkdir(exist_ok=True)
meta = json.loads(
    sp.check_output(["ffprobe", "-v", "error", "-show_streams", "-of", "json", movie])
)
video, audio = meta["streams"][:2]
portrait = video["height"] > video["width"]
assert (video["width"], video["height"]) == ((1080, 1920) if portrait else (1920, 1080))
assert (video["codec_name"], video["pix_fmt"], video["field_order"]) == (
    "h264",
    "yuv420p",
    "progressive",
)
assert video["sample_aspect_ratio"] == "1:1"
assert all(
    video[key] == "bt709"
    for key in ("color_primaries", "color_transfer", "color_space")
)
assert (audio["codec_name"], audio["channels"], audio["sample_rate"]) == (
    "aac",
    2,
    "48000",
)
assert abs(float(audio["duration"]) - 24) < 0.002
pts = json.loads(
    sp.check_output(
        [
            "ffprobe",
            "-v",
            "error",
            "-select_streams",
            "v",
            "-show_entries",
            "packet=pts_time",
            "-of",
            "json",
            movie,
        ]
    )
)
times = sorted(float(p["pts_time"]) for p in pts["packets"])
assert (
    len(times) == 1440
    and np.max(np.abs(np.array(times) - np.arange(1440) / 60)) < 0.000002
)


def decode(*args):
    return sp.check_output(["ffmpeg", "-v", "error", "-xerror", "-i", movie, *args])


sz = "90:160" if portrait else "160:90"
frames = np.frombuffer(
    decode("-vf", "scale=" + sz + ",format=gray", "-f", "rawvideo", "-"), np.uint8
).reshape(-1, 14400)
assert len(frames) == 1440
print("1440 decoded frames. PTS, 60 fps, Rec.709, stereo and dimensions passed.")
diff = np.abs(np.diff(frames.astype(np.int16), axis=0)).mean(1)
print("Largest cuts at frames", np.argsort(diff)[-12:] + 1)
print("Last second max mean change", diff[-60:].max())
a = np.frombuffer(decode("-f", "f32le", "-"), np.float32).reshape(-1, 2)
print(
    "Channel correlation",
    np.corrcoef(a.T)[0, 1],
    "last 50 ms peak",
    np.abs(a[-2400:]).max(),
)
analysis = sp.run(
    [
        "ffmpeg",
        "-hide_banner",
        "-nostats",
        "-i",
        movie,
        "-af",
        "ebur128=peak=true",
        "-f",
        "null",
        "-",
    ],
    capture_output=True,
    text=True,
    check=True,
)
print(analysis.stderr.split("Summary:")[-1])
thumb = "144:256" if portrait else "288:162"
decode(
    "-y",
    "-vf",
    f"fps=4,scale={thumb},tile=" + ("8x6" if portrait else "6x8"),
    "-q:v",
    "2",
    out / "sheet-%d.jpg",
)
for n in (86, 476, 627, 1086):
    decode(
        "-y",
        "-vf",
        f"select=between(n\\,{n - 4}\\,{n + 7}),scale={thumb},tile=4x3",
        "-frames:v",
        "1",
        out / f"join-{n}.png",
    )
