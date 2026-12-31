import argparse
import functools
import subprocess as sp
from math import ceil, cos, exp, hypot, pi, sin
from pathlib import Path

import moderngl as gl
import numpy as np
import skia as sk
from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont

parser = argparse.ArgumentParser()
parser.add_argument("file")
parser.add_argument("--portrait", action="store_true")
parser.add_argument("--scale", type=float, default=1.0)
parser.add_argument("--start", type=int, default=0)
parser.add_argument("--end", type=int, default=1440)
parser.add_argument("--still", type=int, nargs="+")
args = parser.parse_args()
P = args.portrait
W, H = (1080, 1920) if P else (1920, 1080)
S = args.scale
w, h = round(W * S), round(H * S)
A, B = W / 2, H / 2
ink = "090912"
paper = "f6f6f9"
lilac = "c3afff"
blue = "5133ff"


def sat(x):
    return max(0, min(1, x))


def ease(a, b, t):
    u = sat((t - a) / (b - a))
    return u * u * (3 - 2 * u)


def fast(a, b, t):
    return 1 - (1 - sat((t - a) / (b - a))) ** 4


def rush(a, b, t):
    return sat((t - a) / (b - a)) ** 4


def mix(a, b, t):
    return a + (b - a) * t


def color(c, al=1):
    return (round(255 * sat(al)) << 24) + int(c, 16)


def paint(c, al=1, line=0, blur=0):
    p = sk.Paint(Color=color(c, al), AntiAlias=True)
    if line:
        p.setStyle(sk.Paint.kStroke_Style)
        p.setStrokeWidth(line)
        p.setStrokeCap(sk.Paint.kRound_Cap)
        p.setStrokeJoin(sk.Paint.kRound_Join)
    if blur > 0.1:
        p.setMaskFilter(sk.MaskFilter.MakeBlur(sk.BlurStyle.kNormal_BlurStyle, blur))
    return p


def rect(x, y, dx, dy):
    return sk.Rect.MakeXYWH(x - dx * 0.5, y - dy * 0.5, dx, dy)


def box(x, y, dx, dy, r, c, a=1, line=0, blur=0):
    C.drawRoundRect(
        rect(x, y, dx, dy),
        r,
        r,
        c if isinstance(c, sk.Paint) else paint(c, a, line, blur),
    )


def dot(x, y, r, c, a=1, line=0, blur=0):
    C.drawCircle(x, y, r, paint(c, a, line, blur))


def grad(x, y, r, colors, radial=True):
    p = paint("ffffff")
    cl = [color(c) for c in colors]
    p.setShader(
        sk.GradientShader.MakeRadial((x, y), r, cl)
        if radial
        else sk.GradientShader.MakeLinear([(x, y), (x, y + r)], cl)
    )
    return p


def bg(c):
    C.drawPaint(c) if isinstance(c, sk.Paint) else C.clear(color(c))


def tr(x=0, y=0, s=1, ang=0):
    C.save()
    C.translate(x, y)
    C.rotate(ang)
    C.scale(s, s)


def end():
    C.restore()


def path(pts, c, line, a=1):
    p = sk.Path()
    p.addPoly(list(map(tuple, pts)), False)
    C.drawPath(p, paint(c, a, line))


@functools.lru_cache(None)
def face(weight):
    root = Path("../../desktop/src/ui")
    if weight == "ui":
        return sk.Typeface.MakeFromFile(str(root / "font_inter/Inter-Regular.ttf"))
    fname = Path(f"work/{weight}.ttf")
    if not fname.exists():
        mono = weight == "mono"
        source = root / (
            "font_geist_mono/GeistMono-Variable.ttf"
            if mono
            else "font_dm_sans/DMSans-Variable.ttf"
        )
        font = TTFont(source)
        axes = {"wght": 530 if mono else weight}
        if any(a.axisTag == "opsz" for a in font["fvar"].axes):
            axes["opsz"] = 32
        instantiateVariableFont(font, axes).save(fname)
    return sk.Typeface.MakeFromFile(str(fname))


@functools.lru_cache(2048)
def layout(txt, size, wt=560, track=-0.049):
    f = sk.Font(face(wt), size)
    f.setSubpixel(True)
    f.setHinting(sk.FontHinting.kNone)
    f.setLinearMetrics(True)
    widths = f.getWidths(f.textToGlyphs(txt))
    xx = np.cumsum([0] + [v + size * track for v in widths])
    return sk.TextBlob.MakeFromPosTextH(txt, xx[:-1], 0, f), xx[-1] - size * track


def width(txt, size, wt=560, track=-0.049):
    return layout(txt, size, wt, track)[1]


def word(txt, x, y, size, c=ink, wt=560, a=1, track=-0.049, align=0.5, blur=0):
    if a <= 0:
        return
    blob, dx = layout(txt, size, wt, track)
    C.drawTextBlob(blob, x - align * dx, y + size * 0.333, paint(c, a, 0, blur))


def enter(txt, x, y, size, start, c, wt=560, delay=2):
    xx = x - width(txt, size, wt) * 0.5
    for i, l in enumerate(txt.split()):
        u = fast(start + i * delay, start + 15 + i * delay, F)
        word(
            l,
            xx,
            y + size * 0.39 * (1 - u),
            size,
            c,
            wt,
            u,
            align=0,
            blur=(1 - u) * size * 0.095,
        )
        xx += width(l + " ", size, wt) - size * 0.049


def img(file):
    return sk.Image.MakeFromEncoded(sk.Data.MakeFromFileName(file))


icon = img("../../mobile/icon.png")
meadow = img("../../web/img/meadow.webp")
sample = sk.SamplingOptions(sk.FilterMode.kLinear)


def sprite(im, x, y, dx, dy, a=1):
    C.drawImageRect(im, rect(x, y, dx, dy), sample, paint("ffffff", a))


ctx = gl.create_standalone_context()
prog = ctx.program(
    vertex_shader="""#version 330
void main(){gl_Position=vec4(gl_VertexID==1?3:-1,gl_VertexID==2?3:-1,0,1);}""",
    fragment_shader=Path("cloud.frag").read_text(),
)
vao = ctx.vertex_array(prog, [])
fb = ctx.simple_framebuffer((w + 8, h + 8), components=4)
fb.use()


def model(x, y, d, rot=(0, 0, 0), chrome=0, blink=1, light=1, split=0, texture=False):
    x += A
    y += B
    x0 = max(0, int((x - d * 0.69) * S))
    y0 = max(0, int((y - d * 0.69) * S))
    dx = min(w, ceil((x + d * 0.69) * S)) - x0
    dy = min(h, ceil((y + d * 0.69) * S)) - y0
    if min(dx, dy) < 1:
        return
    ss = 2 if dx * 2 <= w and dy * 2 <= h else 1
    viewport = (0, 0, dx * ss, dy * ss)
    ctx.viewport = viewport
    for key, value in {
        "center": ((x * S - x0) * ss, (y * S - y0) * ss),
        "diameter": d * S * ss,
        "rot": rot,
        "blink": blink,
        "chrome": chrome,
        "light": light,
        "split": split,
    }.items():
        prog[key].value = value
    vao.render(vertices=3)
    im = sk.Image.frombytes(
        fb.read(viewport, components=4),
        (dx * ss, dy * ss),
        sk.ColorType.kRGBA_8888_ColorType,
    )
    if texture:
        return im
    sprite(im, (x0 + dx / 2) / S - A, (y0 + dy / 2) / S - B, dx / S, dy / S)


def intro():
    if F < 90:
        bg(grad(-160, -260, 1250, ["252434", "0c0c14", "050507"]))
        z = fast(0, 37, F)
        zoom = rush(64, 90, F)
        d = mix(546, 322, z) + zoom * 3020
        x = mix(90, 152 if not P else 0, z) + zoom * 220
        y = -52 * (1 - z) + 13 * sin(F * 0.087) + zoom * 60
        u = fast(6, 34, F)
        if P:
            word("Tú", 0, -365 - 120 * (1 - u), 340, paper, 650, u, blur=22 * (1 - u))
            word("hablas", 0, 328 + 220 * (1 - u), 286, paper, 650, u, blur=22 * (1 - u))
        else:
            word("Tú", -529 - 460 * (1 - u), 0, 268, paper, 630, u, blur=26 * (1 - u))
            word("hablas", 467 + 490 * (1 - u), 0, 268, paper, 630, u, blur=26 * (1 - u))
            x -= 291 * z
        model(
            x,
            y,
            d,
            (
                0.29 * (1 - z) - 0.1,
                -1.33 * (1 - z) + 0.24 * sin(F * 0.089),
                -0.65 * (1 - z) + 0.13 * sin(F * 0.083),
            ),
            1 - ease(12, 34, F),
            1 - 0.94 * exp(-(((F - 56) / 2.25) ** 2)),
            mix(-0.69, 1, fast(0, 18, F)),
            0.12 * sin(F * 4) * ease(51, 57, F) * (1 - ease(57, 62, F)),
        )
    else:
        bg(paper)
        u = fast(90, 114, F)
        e = rush(162, 181, F)
        tr(0, -e * 1180)
        if P:
            enter("Murmur", 0, -312, 242, 90, ink, 700)
            enter("escribe", 0, 288, 243, 104, ink, 700)
        else:
            word("Murmur", -479 - 400 * (1 - u), 0, 217, ink, 700, u, blur=23 * (1 - u))
            enter("escribe", 575, 0, 187, 101, ink, 700)
        enter("en Android", 0, 550 if P else 232, 86 if P else 75, 119, blue, 580)
        end()
        model(
            (0 if P else 87) * u,
            14 * sin(0.085 * F) - e * 1180,
            282 + (1 - u) * 2470,
            (
                0.12 * sin(F * 0.14),
                -0.68 + u * 0.9 + 0.26 * sin(F * 0.08),
                0.16 * cos(F * 0.09) + 6.283 * ease(139, 173, F),
            ),
            0,
            1 - 0.95 * exp(-(((F - 146) / 2) ** 2)),
        )


levels = np.load("work/es-levels.npy")


def keyboard(accent):
    box(0, 301, 1000, 530, 0, "e9e9f2")
    for row, letters in enumerate(("QWERTYUIOP", "ASDFGHJKL", "ZXCVBNM")):
        y = 113 + row * 102
        for i, letter in enumerate(letters):
            x = (i - (len(letters)-1)/2)*98
            box(x, y+2, 87, 89, 18, "ccd0db")
            box(x, y, 87, 89, 18, "ffffff")
            word(letter, x, y, 43, ink, "ui")
    for side in [-1, 1]:
        box(417*side, 317, 132, 88, 20, "d5d8e8")
    path([(-440,320),(-417,296),(-394,320),(-405,320),(-405,338),(-429,338),(-429,320),(-440,320)],ink,4)
    path([(390,317),(405,298),(442,298),(442,336),(405,336),(390,317)],ink,4)
    for k in [-1,1]:
        path([(414,317+k*8),(430,317-k*8)],ink,4)
    box(0,419,532,87,21,"ffffff")
    word("?123",-390,419,37,ink,"ui")
    box(390,419,177,87,44,accent)
    path([(411,405),(411,424),(372,424),(385,411)],paper,5)
    path([(372,424),(385,437)],paper,5)
    box(0,510,287,12,6,ink)


def handset(message, mode=0):
    accent = [blue, "146953", "a23722"][mode]
    box(0, -444, 1048, 1996, 126, ink, .18, blur=24)
    box(0, -464, 1044, 2012, 126, "686878")
    box(0, -464, 1034, 2002, 122, ink)
    C.save()
    clip = sk.Path()
    clip.addRoundRect(rect(0,-465,1000,1970),108,108)
    C.clipPath(clip,doAntiAlias=True)
    bgpaint = grad(-200,-370,1000,["ffffff","f7f7ff","eae6fc"])
    box(0,-480,1000,2000,0,bgpaint)
    if P:
        tr(0,100)
        path([(-400,-1090),(-428,-1062),(-400,-1034)],ink,7)
        for j in range(3):
            dot(426,-1080+j*18,5,ink)
        dot(-305,-1062,57,accent)
        word(["S","C","N"][mode],-305,-1062,56,paper,640)
        word(["Sam","Explorar","Hoy"][mode],-215,-1062,55,ink,630,align=0)
        box(0,-960,1000,3,0,"dedeea")
        end()
        if mode==0:
            box(-75,-780,737,143,63,"e6e4f9")
            word("¿A qué hora te va bien?",-75,-781,51,ink,"ui",track=-.023)
        elif mode==1:
            for j in range(4):
                path([(-520,-890+j*110),(520,-660+j*110)],"e6e5ec",24)
                path([(-420+j*250,-490),(-240+j*250,-940)],"e6e5ec",20)
            for x,y in [(-190,-660),(158,-781),(50,-570)]:
                dot(x,y,44,accent)
                dot(x,y,15,paper)
        else:
            for j,txt in enumerate(["Reservar mesa","Recoger flores"]):
                box(-390,-795+j*135,55,55,14,accent,1,5)
                word(txt,-313,-795+j*135,56,ink,"ui",align=0)
    keyboard(accent)
    box(0, -45, 1000, 162, 0, "ffffff")
    box(-54,-45,843,118,59,"eeeef6")
    if mode == 1:
        dot(-404,-50,21,ink,1,5)
        path([(-389,-35),(-369,-15)],ink,5)
    else:
        for k in [0,90]:
            tr(-411,-45,1,k)
            path([(-20,0),(20,0)],ink,5)
            end()
    if message:
        word(message,-347,-46,42,ink,"ui",track=-.026,align=0)
    else:
        word("Mensaje",-345,-46,46,"868699","ui",track=-.026,align=0)
    x = -351 if not message else -340+width(message,42,"ui",-.026)
    if F%60<41 or 465<F<540:
        box(x,-45,5,59,2,accent)
    dot(420,-45,57,accent)
    path([(399,-45),(440,-45),(423,-62)],"ffffff",6)
    path([(440,-45),(423,-28)],"ffffff",6)
    C.restore()
    end_tap = 394
    x, y = 397, -245
    pulse = min(abs(F-239),abs(F-end_tap))
    tr(x,y,1-.18*exp(-(pulse/4)**2))
    if 239 <= F < 451:
        if F < end_tap:
            dot(0,0,71,"503bed")
        for k in [-1,1]:
            box(16*k,0,17,57,2,"ffffff" if F<end_tap else "777386")
    else:
        sprite(icon,0,0,121,121,.72)
    end()
    for start in [239,end_tap]:
        u = ease(start,start+29,F)
        if 0<u<1:
            dot(x,y,59+u*135,blue,1-u,8*(1-u))


def demo():
    bg(grad(-310,-410,1760,["e5f6ff","c8baff","7863fa"]))
    enter_phone = fast(179,220,F)
    push = ease(211,240,F)*(1-ease(240,268,F))
    result = fast(450,485,F)
    exit = rush(598,630,F)
    scale = (.91 if P else .94) + push*(.84 if P else .97) + .045*result + exit*4
    y = (203 if P else 0) + (1-enter_phone)*1600 + push*(100 if P else 420)
    tr(-397*push*scale-420*exit*scale,y+45*exit*scale,scale,-7*(1-enter_phone))
    handset("Hola, Sam, nos vemos a las dos." if F>=451 else "")
    if F<239:
        enter("Toca",115,-244,94,193,ink,650)
    elif F<403:
        for j,(line,start) in enumerate([("Hola, Sam,",267),("nos vemos",312),("a las dos.",331)]):
            x=-width(line,89,620)/2-50
            for piece,offset in zip(line.split(),[[0,14],[0,8],[0,4,11]][j]):
                u=fast(start+offset,start+offset+10,F)
                word(piece,x,-420+j*97+28*(1-u),89,ink if j<2 else blue,620,u,align=0)
                x+=width(piece+" ",89,620)-89*.049
        word("Parar", 395,-344,42,blue,620,fast(369,381,F)*(1-ease(394,403,F)))
        for j in range(39):
            i = F-267-abs(j-19)//3
            vol = levels[i] if 0<=i<len(levels) else 0
            h1=8+min(90,vol*380)*(.63+.37*sin(j*1.9+F*.23))
            box(-63+(j-19)*14,-155,8,h1,4,blue,fast(250,268,F))
    elif F<451:
        for i in range(3):
            dot((i-1)*51,-247+13*sin(F*.24-i),14,blue)
    else:
        u=fast(451,479,F)
        box(-40,-45,646,74,16,blue,.16*(1-ease(481,531,F)))
        tr(-54,-308, u)
        model(0,0,180,(.15,.6*sin(F*.072),.14*cos(F*.08)),0,1-.94*exp(-((F-536)/3)**2))
        end()
        enter("Conserva tu teclado", -50,-173,59,489,ink,610)
    end()
    if exit:
        dot(420*(1-exit)*scale,y-45*(1-exit)*scale,exit*1340,blue)


def uses():
    n = (F-720)//60
    t = (F-720)%60
    bg(["c7b5ff","a6fcdf","ffae94"][n])
    u = fast(0,22,t)
    out = rush(47,61,t)
    tr(0, (165 if P else 118)+780*(1-u)-60*out, .91 if P else .99, (1-u)*9-4*out)
    handset(["Hola, Sam, nos vemos a las dos.","Cafés cerca de mí","Mesa para dos a las doce"][n],n)
    enter(["Mensajes","Buscar","Notas"][n],-45,-265,118,F-t,ink,650)
    end()


def tunnel():
    bg(blue)
    t = (F - 630) / 90
    palette = ["5033ff", "a6fcdf", "201935", "b098ff", "ff744d", "fff9db", "161227"]
    for j in range(19):
        v = j - 8 * t + 0.28
        r = 980 * exp(-0.49 * v) * fast(629, 654, F)
        if r > 4600 or r < 1:
            continue
        tr(
            120 * sin(v * 0.74 + t * 8) * sin(t * pi),
            72 * cos(v + t * 7) * sin(t * pi),
            1,
            17 * v + 260 * t,
        )
        box(
            0,
            0,
            2.8 * r,
            1.76 * r,
            r * 0.88,
            grad(
                0,
                -r,
                r * 2,
                [palette[j % 7], palette[j % 7], palette[(j + 1) % 7]],
                False,
            ),
        )
        box(0, 0, 2.78 * r, 1.74 * r, r * 0.87, "ffffff", 0.25, 0.013 * r)
        end()
    z = fast(631, 681, F)
    model(
        0,
        0,
        12 + z * 426 + rush(699, 721, F) * 2720,
        (0.42 * sin(t * 7), 6.28 * z, 0.18 + sin(t * 5) * 0.5),
        1 - ease(679, 703, F),
    )


def choir():
    t = F - 900
    u = fast(0, 31, t)
    bg(grad(-50, -130, 1050, ["ebe6ff", "b29bff", "6241fe"]))
    pitch = 320 + 970 * (1 - u) + rush(43, 78, t) * 1100
    a = model(0, 0, 278, (0.12, sin(t * 0.13) * 0.65, 0.1), 0.15, texture=True)
    b = model(0, 0, 278, (0.04, -sin(t * 0.13) * 0.75, -0.1), 0.96, texture=True)
    for j in range(-4, 5):
        for i in range(-4, 5):
            if i == j == 0:
                continue
            x, y = i * pitch, j * pitch
            if abs(x) > A + pitch or abs(y) > B + pitch:
                continue
            tr(x, y, 1, -11 * cos(0.14 * t - i + j))
            k = pitch * (0.98 + 0.095 * sin(0.18 * t - hypot(i, j)))
            sprite(a if (i + j) % 2 else b, 0, 0, k, k)
            end()
    model(
        0,
        0,
        pitch * 0.86,
        (
            0.19 * cos(t * 0.08),
            6.283 * ease(0, 36, t) + 0.33 * sin(t * 0.14),
            0.25 * sin(t * 0.08),
        ),
        ease(23, 46, t),
        1,
        0.92,
        0.13 * sin(t * 2) * exp(-(((t - 58) / 5) ** 2)),
    )
    if t >= 79:
        dot(0, 0, rush(79, 90, t) * 1490, ink)


# Each sample of the wave comes to rest on the outline of the lock.
def lockpoints():
    a = np.linspace(0, 1, 200, endpoint=False)
    theta = np.pi * (1 - a)
    arch = np.c_[np.cos(theta) * 96, -93 - 96 * np.sin(theta)]
    left = np.c_[a[:45] * 0 - 96, np.linspace(-12, -93, 45)]
    right = left[::-1] * [-1, 1]
    shell = []
    for j in range(4):
        r = np.linspace(j * pi / 2, (j + 1) * pi / 2, 32)
        for x, y in zip(np.cos(r), np.sin(r)):
            shell.append(
                (
                    (125 if j in [0, 3] else -125) + 34 * x,
                    (80 if j < 2 else -80) + 34 * y + 82,
                )
            )
    shell.append(shell[0])

    def even(p, n):
        d = np.r_[0, np.cumsum(np.linalg.norm(np.diff(p, axis=0), axis=1))]
        return np.array(
            [np.interp(np.linspace(0, d[-1], n), d, l) for l in np.array(p).T]
        ).T

    return np.vstack([even(np.vstack([left, arch, right]), 230), even(shell, 450)])


lock = lockpoints()


def privacy():
    bg(ink)
    t = F - 990
    y = -158 if not P else -190
    b = ease(75, 95, t)
    z = ease(193, 210, t)
    if not P:
        left = "Tu voz"
        right = " se queda en tu teléfono"
        sz = 104
        x = (
            -width(left, sz) * 0.5
            - (width(left + right, sz) - width(left, sz)) * 0.5 * b
        )
        word(left, x, 174, sz, paper, 560, fast(0, 12, t) * (1 - z), align=0)
        word(
            right,
            x + width(left, sz) - sz * 0.049,
            174 + (1 - b) * 50,
            sz,
            lilac,
            560,
            b * (1 - z),
            align=0,
            blur=(1 - b) * 12,
        )
    else:
        enter("Tu voz", 0, 166, 116, 990, paper)
        enter("se queda en tu teléfono", 0, 293, 82, 1065, lilac)
    u = np.linspace(0, 1, len(lock))
    rise = fast(-1, 30, t)
    fade = ease(94, 110, t)
    tr(0, y, 1 + z * 6 + 0.075 * exp(-(((t - 118) / 4) ** 2)))
    for i in range(16):
        q = ease(56 + i * 0.65, 102 + i * 0.35, t)
        phase = (i - 7.5) * 0.16
        amp = 175 * sin(t * 0.058 + phase) * (0.4 + 0.6 * rise)
        line = np.c_[
            (u - 0.5) * (1380 if not P else 957),
            amp * np.sin(12 * u + t * 0.096 + phase) * np.sin(pi * u) ** 0.7,
        ]
        dst = lock * (0.89 + i * 0.014)
        dst[:230, 1] -= 60 * (1 - ease(110, 117, t))
        pts = line * (1 - q) + dst * q
        angle = (u - 0.5) * 5 + phase * 2 + t * 0.047
        pts[:, 0] += 190 * sin(pi * q) * np.cos(angle)
        pts[:, 1] += 108 * sin(pi * q) * np.sin(angle)
        c = ["7752ff", "a99bff", "8fe7ff", "fefaff"][i // 4]
        if q < 1:
            path(pts.tolist(), c, 2.8, (0.46 + 0.37 * sin(i * 0.54) ** 2) * (1 - fade))
        else:
            path(pts[:230].tolist(), c, 3, 0.73)
            path(pts[230:].tolist(), c, 3, 0.73)
    if fade:
        box(0, 82, 333, 237, 38, "aa95ff", fade)
        box(0, 82, 324, 229, 35, "e2daff", fade)
        if 116 < t < 158:
            C.save()
            mask = sk.Path()
            mask.addRoundRect(rect(0, 82, 324, 229), 35, 35)
            C.clipPath(mask, doAntiAlias=True)
            tr(mix(-330, 330, ease(116, 158, t)), 70, 1, 25)
            box(0, 0, 62, 540, 0, "ffffff", 0.55)
            box(58, 0, 16, 540, 0, "ffffff", 0.43)
            end()
            end()
        dot(0, 61, 28, ink, fade)
        box(0, 101, 24, 70, 9, ink, fade)
    end()
    if z:
        dot(0, (y + 61) * (1 - z), 1160 * z, ink)


def signature():
    bg(ink)
    t = F - 1200
    a = fast(0, 30, t)
    b = ease(70, 84, t)
    C.save()
    p = sk.Path()
    p.addRoundRect(
        rect(0, 0, W * (0.3 + 0.85 * a), H * (0.18 + 1.02 * a)),
        180 * (1 - a),
        180 * (1 - a),
    )
    C.clipPath(p, doAntiAlias=True)
    dy = H * (1.1 - 0.1 * ease(0, 127, t))
    sprite(meadow, 0, 0, dy * meadow.width() / meadow.height(), dy)
    C.restore()
    if t < 84:
        tr(0, -104 if not P else -135, 1 - 0.27 * b)
        if P:
            word("Funciona", 0, -79, 158, ink, 610, a * (1 - b))
            word("sin conexión", 0, 73, 140, ink, 610, fast(16, 34, t) * (1 - b))
        else:
            word(
                "Funciona sin conexión",
                0,
                0,
                128,
                ink,
                580,
                a * (1 - b),
                blur=(1 - a + b) * 18,
            )
        end()
    if t >= 84:
        u = fast(84, 117, t)
        v = fast(110, 138, t)
        tr(0, -127 if not P else -153)
        sz = 151 if not P else 167
        dx = width("Murmur", sz, 720, -0.06)
        x = -(dx + 30) * 0.5
        if P:
            d = 243 * u
            sprite(icon, 0, -184 - (1 - u) * 130, d, d)
            word("Murmur", 0, 47, sz, ink, 720, u, -0.06)
        else:
            d = 174 * u
            sprite(icon, x, -34 - (1 - u) * 95, d, d)
            word("Murmur", 102, -33 + (1 - u) * 70, sz, ink, 720, u, -0.06)
        word(
            "Dictado por voz para Android 13+",
            0,
            186 if P else 115,
            51 if P else 52,
            ink,
            520,
            v,
            -0.029,
        )
        word(
            "Gratis y de código abierto",
            0,
            279 if P else 195,
            49 if P else 43,
            "34266e",
            610,
            v,
            -0.026,
        )
        end()


def frame(i):
    global F, C
    F = i
    surface = sk.Surface(w, h)
    C = surface.getCanvas()
    C.scale(S, S)
    C.translate(A, B)
    if F < 180:
        intro()
    elif F < 630:
        demo()
    elif F < 720:
        tunnel()
    elif F < 900:
        uses()
    elif F < 990:
        choir()
    elif F < 1200:
        privacy()
    else:
        signature()
    return surface.makeImageSnapshot()


if args.still:
    for i in args.still:
        frame(i).save(args.file + str(i) + ".png", sk.kPNG)
else:
    cmd = [
        "ffmpeg",
        "-v",
        "error",
        "-y",
        "-f",
        "rawvideo",
        "-pix_fmt",
        "bgra",
        "-s",
        f"{w}x{h}",
        "-framerate",
        "60",
        "-i",
        "-",
        "-ss",
        str(args.start / 60),
        "-i",
        "work/es-mix.wav",
        "-t",
        str((args.end - args.start) / 60),
        "-vf",
        "scale=out_color_matrix=bt709:out_range=tv,format=yuv420p,setsar=1",
        "-color_primaries",
        "bt709",
        "-color_trc",
        "bt709",
        "-colorspace",
        "bt709",
        "-c:v",
        "libx264",
        "-x264-params",
        "colorprim=bt709:transfer=bt709:colormatrix=bt709",
        "-preset",
        "veryfast",
        "-crf",
        "15",
        "-g",
        "60",
        "-threads",
        "5",
        "-c:a",
        "aac",
        "-b:a",
        "256k",
        "-af",
        "volume=2.6dB,alimiter=limit=0.68:attack=4:release=65:level=0:latency=1",
        "-movflags",
        "+faststart",
        args.file,
    ]
    with sp.Popen(cmd, stdin=sp.PIPE) as proc:
        for i in range(args.start, args.end):
            proc.stdin.write(frame(i).tobytes())
            if i % 180 == 0:
                print(i, flush=True)
        proc.stdin.close()
        if proc.wait():
            raise RuntimeError("encode failed")
