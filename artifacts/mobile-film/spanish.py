import subprocess as sp
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path


def run(*args):
    sp.run(args, check=True)


run(sys.executable, "score_es.py")
for vertical in [True, False]:
    title = "Murmur-Android-ES" + ("-Vertical" if vertical else "-Wide")

    def part(i, title=title, vertical=vertical):
        name = f"work/{title}-{i}.mp4"
        run(
            sys.executable,
            "film_es.py",
            name,
            "--start",
            str(i * 60),
            "--end",
            str(i * 60 + 60),
            *(["--portrait"] if vertical else []),
        )
        silent = name.replace(".mp4", "-silent.mp4")
        run("ffmpeg", "-v", "error", "-y", "-i", name, "-an", "-c:v", "copy", silent)
        return Path(silent).name

    with ThreadPoolExecutor(5) as pool:
        files = list(pool.map(part, range(24)))
    Path("work/es.txt").write_text("".join(f"file '{f}'\nduration 1\n" for f in files))
    run(
        "ffmpeg",
        "-v",
        "error",
        "-y",
        "-f",
        "concat",
        "-safe",
        "0",
        "-i",
        "work/es.txt",
        "-i",
        "work/es-mix.wav",
        "-map",
        "0:v",
        "-map",
        "1:a",
        "-c:v",
        "copy",
        "-af",
        "volume=2.6dB,alimiter=limit=0.68:attack=4:release=65:level=0:latency=1",
        "-c:a",
        "aac",
        "-b:a",
        "256k",
        "-movflags",
        "+faststart",
        title + ".mp4",
    )
    run(sys.executable, "check.py", title + ".mp4")
