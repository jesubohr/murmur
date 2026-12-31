import subprocess as sp

import numpy as np
from scipy import signal
from scipy.io.wavfile import write

SR = 48000
N = 24 * SR
rng = np.random.default_rng(7)
fx = np.zeros((N, 2))


def read(name, rate=SR):
    return np.frombuffer(
        sp.check_output(
            [
                "ffmpeg",
                "-v",
                "error",
                "-i",
                name,
                "-ar",
                str(rate),
                "-ac",
                "2",
                "-f",
                "f32le",
                "-",
            ]
        ),
        np.float32,
    ).reshape(-1, 2)


def clock(d):
    return np.arange(round(d * SR)) / SR


def add(t, a, v, pan=0):
    i = round(t * SR)
    p = np.array(pan)
    fx[i : i + len(a)] += a[:, None] * v * np.sqrt(np.array([1 - p, 1 + p]).T)


def rand(t, f):
    return signal.sosfilt(
        signal.butter(2, f, fs=SR, output="sos"), rng.normal(size=len(t))
    )


def thud(t, v=0.28, f=54):
    x = clock(0.49)
    a = np.sin(2 * np.pi * (x * f - 2.7 * np.exp(-x * 60))) * np.exp(-12 * x)
    add(t, a * np.minimum(x * 800, 1), v)


def tic(t, p=0, h=1, v=0.16):
    x = clock(0.108)
    a = (
        np.sin(x * 3800 * h) + np.sin(x * 7300 * h) * 0.48 + rand(x, 9000) * 2
    ) * np.exp(-x * 145)
    a += rand(x, 2200) * 2 * np.exp(-x * 54)
    add(t, a, v, p)


def plink(t, f, v=0.09, p=0):
    x = clock(1.17)
    y = x * f * 2 * np.pi
    add(
        t,
        (
            np.sin(y - 0.8 * np.exp(-110 * x))
            + 0.23 * np.sin(2.005 * y)
            + 0.14 * np.sin(4.1 * y)
        )
        * np.exp(-x * 6)
        * np.minimum(1, x * 600),
        v,
        p,
    )
    add(t + 0.131, np.sin(y) * np.exp(-x * 7) * np.minimum(1, x * 260), v * 0.21, -p)


def sweep(t, d=0.32, v=0.26, side=1):
    x = clock(d * 1.38) / d
    a = rand(x, rng.uniform(550, 2200)) + rng.uniform(0.04, 0.14) * rand(x, 7400)
    a += 0.14 * np.sin((x * rng.uniform(28, 55) + 28 * x**4) * d * 6.283)
    add(
        t - d,
        a * np.exp(-(((x - 0.86) * 4.4) ** 2)),
        v,
        side * 0.72 * np.tanh(5 * (x - 0.78)),
    )


for t in [
    0,
    0.5,
    1.5,
    3,
    4,
    7.5,
    8,
    8.5,
    10.5,
    11,
    12,
    13,
    14,
    15,
    16,
    16.5,
    18,
    18.5,
    20,
    21.5,
    22,
]:
    thud(t, 0.33 if t in [0, 1.5, 4, 8, 10.5, 12, 16, 18.5, 20, 22] else 0.16)
for i, t in enumerate(
    [
        0.49,
        1.47,
        1.97,
        3,
        3.98,
        7.17,
        7.52,
        8,
        8.5,
        10.49,
        11,
        11.98,
        12.99,
        13.99,
        15,
        15.52,
        16.46,
        18,
        18.5,
        20,
        21.49,
        22,
    ]
):
    sweep(
        t,
        0.46 if t in [1.47, 10.49, 11.98, 16.46, 20] else 0.24,
        0.13 if 3.9 < t < 8 else (0.29 if t in [1.47, 10.49, 16.46, 20] else 0.17),
        (-1) ** i,
    )
for t in [
    0,
    0.5,
    1,
    1.5,
    1.75,
    2,
    2.25,
    2.5,
    2.75,
    3,
    3.25,
    3.5,
    3.75,
    4,
    7.15,
    7.5,
    7.75,
    8,
    8.5,
    9,
    10.5,
    10.75,
    11,
    11.25,
    11.5,
    11.75,
    12,
    12.5,
    13,
    13.5,
    14,
    14.5,
    15,
    15.5,
    16,
    16.5,
    17,
    17.5,
    18,
    18.5,
    20,
    20.5,
    21.5,
    22,
]:
    tic(t, rng.uniform(-0.32, 0.32), rng.uniform(0.66, 1.6))
for t in [3.95, 6.55]:
    tic(t + 0.034, 0.26, 0.49, 0.26)
for t in [4.50, 4.72, 5.29, 5.50, 5.70, 5.86]:
    tic(t, 0, 1.5, 0.038)
for t, d, n in [
    (0.89, 0.32, 9),
    (7.66, 0.45, 27),
    (10.23, 0.25, 9),
    (14.91, 0.68, 24),
    (17.68, 0.76, 30),
    (21.5, 0.25, 6),
]:
    for i in range(n):
        tic(
            t + d * (i / n) ** 0.72,
            rng.uniform(-0.81, 0.81),
            rng.uniform(0.6, 3.2),
            rng.uniform(0.022, 0.087),
        )
for t, f in [
    (3.94, 523),
    (6.57, 392),
    (7.5, 523),
    (8, 784),
    (8.5, 1046),
    (12.5, 523),
    (13.5, 659),
    (14.5, 784),
    (18.4, 523),
    (18.47, 784),
    (20, 1046),
    (21.5, 392),
    (21.75, 523),
    (22, 784),
]:
    plink(t, f, 0.05 if t < 7 else 0.082)
voice = read("../../web/audio/meet.mp3")[:, 0]
# Remove the hesitation and cut at the pause before the correction.
first = voice[:30960].copy()
first[-720:] *= np.linspace(1, 0, 720)
voice = np.concatenate((first, np.zeros(8640), voice[47760:96000]))
np.save(
    "work/levels",
    np.array([np.std(voice[i : i + 800]) for i in range(0, len(voice), 800)]),
)


def save(name, a):
    write("work/" + name + ".wav", SR, a.astype("float32"))


tic(18.39, -0.1, 0.55, 0.31)
tic(18.42, 0.04, 1.28, 0.22)
save("foley", fx)


def score():
    bed = np.zeros_like(fx)
    music = read(
        "../murmur-film/media/liquid-flame.wav",
        50000,
    )

    def cut(at, start, d, level):
        i = round(at * SR)
        j = round(start * SR)
        a = music[j : j + round(d * SR)]
        x = clock(d)
        edge = np.clip(np.minimum(x / 0.004, (d - x) / 0.017), 0, 1)
        bed[i : i + len(a)] += a * edge[:, None] * level / np.std(a)

    cut(0, 0, 8, 0.119)
    cut(8, 112, 4, 0.126)
    cut(12, 192, 8, 0.136)
    cut(20, 0, 2, 0.103)
    cut(22, 2, 0.36, 0.075)
    x = clock(24)
    for i in range(1, 15):
        k = int(i * 0.117 * SR)
        bed[22 * SR + k : 22 * SR + k + 16900] += (
            bed[22 * SR : 22 * SR + 16900, ::-1] * 0.69**i
        )
    duck = np.interp(
        x,
        [
            0,
            3.67,
            4,
            7,
            7.65,
            10.1,
            10.46,
            10.52,
            16.4,
            16.6,
            18.4,
            18.5,
            21.9,
            22.36,
            24,
        ],
        [1, 1, 0.24, 0.24, 1, 1, 0.25, 1, 1, 0.55, 0.55, 1, 1, 0.75, 0],
    )
    bed *= duck[:, None]
    stem = bed + fx
    stem[round(SR * 4.45) : round(SR * 4.45) + len(voice)] += voice[:, None] * 0.88
    save("mix", 0.891 * np.tanh(stem * 1.14))


score()
