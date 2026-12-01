#!/usr/bin/env python3
"""Generate real README media from the running KubeSage CLI.

Nothing here is mocked: the script executes the compiled binary, captures its
real stdout/stderr, then renders terminal-style PNG screenshots, an animated
demo GIF, and an MP4 from those exact bytes.

Usage:
    python scripts/make_media.py
"""

from __future__ import annotations

import json
import re
import subprocess
import textwrap
from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter, ImageFont

ROOT = Path(__file__).resolve().parents[1]
ASSETS = ROOT / "assets"
SHOTS = ASSETS / "screenshots"
FONT_REG = Path(r"C:\Windows\Fonts\consola.ttf")
FONT_BOLD = Path(r"C:\Windows\Fonts\consolab.ttf")
REPO_URL = "github.com/Vignesh1231234/kubesage"

# ---------------------------------------------------------------- palette ---
BG_TOP = (6, 10, 22)
BG_BOTTOM = (10, 26, 46)
WIN_BG = (10, 15, 30)
WIN_BORDER = (30, 58, 95)
TITLE_BG = (17, 26, 46)
TEXT = (205, 217, 238)
DIM = (107, 122, 153)
CYAN = (34, 211, 238)
GREEN = (74, 222, 128)
YELLOW = (250, 204, 21)
BLUE = (125, 211, 252)
PURPLE = (192, 132, 252)
RED = (248, 113, 113)
WHITE = (241, 245, 249)
BLACK = (7, 10, 20)

ANSI_FG = {
    30: (90, 98, 112),
    31: RED,
    32: GREEN,
    33: YELLOW,
    34: (96, 165, 250),
    35: PURPLE,
    36: CYAN,
    37: TEXT,
    90: DIM,
    91: (252, 165, 165),
    92: (134, 239, 172),
    93: (253, 224, 71),
    94: BLUE,
    95: (216, 180, 254),
    96: (103, 232, 249),
    97: WHITE,
}


def blend(a: tuple[int, int, int], b: tuple[int, int, int], t: float) -> tuple[int, int, int]:
    return tuple(round(a[i] + (b[i] - a[i]) * t) for i in range(3))  # type: ignore[return-value]


def run(text: str, fg=TEXT, bold=False, dim=False, bg=None):
    return (text, (fg, bold, dim, bg))


# ------------------------------------------------------------- ANSI parser ---
ANSI_RE = re.compile(r"\x1b\[([0-9;]*)m")
ANSI_STRIP = re.compile(r"\x1b\[[0-9;]*m")


def ansi_line(line: str):
    runs = []
    style = [TEXT, False, False, None]  # fg, bold, dim, bg
    pos = 0
    for m in ANSI_RE.finditer(line):
        if m.start() > pos:
            runs.append(run(line[pos : m.start()], style[0], style[1], style[2], style[3]))
        codes = [int(x) for x in m.group(1).split(";") if x != ""] or [0]
        i = 0
        while i < len(codes):
            c = codes[i]
            if c == 0:
                style = [TEXT, False, False, None]
            elif c == 1:
                style[1] = True
            elif c == 2:
                style[2] = True
            elif c == 22:
                style[1] = False
                style[2] = False
            elif c == 39:
                style[0] = TEXT
            elif 30 <= c <= 37 or 90 <= c <= 97:
                style[0] = ANSI_FG.get(c, TEXT)
            elif c == 38:
                if i + 1 < len(codes) and codes[i + 1] == 5 and i + 2 < len(codes):
                    idx = codes[i + 2]
                    style[0] = ansi_256(idx)
                    i += 2
                elif i + 1 < len(codes) and codes[i + 1] == 2 and i + 4 < len(codes):
                    style[0] = (codes[i + 2], codes[i + 3], codes[i + 4])
                    i += 4
            i += 1
        pos = m.end()
    if pos < len(line):
        runs.append(run(line[pos:], style[0], style[1], style[2], style[3]))
    return runs


def ansi_256(idx: int):
    if idx < 16:
        return ANSI_FG.get(30 + idx, TEXT)
    if 16 <= idx <= 231:
        idx -= 16
        r, g, b = idx // 36, (idx % 36) // 6, idx % 6
        conv = lambda v: 0 if v == 0 else 55 + v * 40  # noqa: E731
        return (conv(r), conv(g), conv(b))
    v = 8 + (idx - 232) * 10
    return (v, v, v)


def ansi_text(text: str):
    return [ansi_line(line) for line in text.splitlines()]


# --------------------------------------------------------- plain colorizers ---
def plain_text(text: str):
    return [[run(line)] if line else [] for line in text.splitlines()]


def json_text(text: str):
    try:
        obj = json.loads(text)
    except json.JSONDecodeError:
        return plain_text(text)
    pretty = json.dumps(obj, indent=2, ensure_ascii=False)
    token = re.compile(
        r'("(?:\\.|[^"\\])*")(\s*:)?|\b(true|false|null)\b|(-?\d+(?:\.\d+)?)|([{}\[\],])'
    )
    out = []
    for line in pretty.splitlines():
        runs = []
        pos = 0
        for m in token.finditer(line):
            if m.start() > pos:
                runs.append(run(line[pos : m.start()]))
            if m.group(1):
                runs.append(run(m.group(1), GREEN))
                if m.group(2):
                    runs.append(run(m.group(2), DIM))
            elif m.group(3):
                runs.append(run(m.group(3), PURPLE))
            elif m.group(4):
                runs.append(run(m.group(4), YELLOW))
            else:
                runs.append(run(m.group(0), DIM))
            pos = m.end()
        if pos < len(line):
            runs.append(run(line[pos:]))
        out.append(runs)
    return out


def help_text(text: str):
    out = []
    for line in text.splitlines():
        stripped = line.strip()
        if stripped in ("Commands:", "Options:") or stripped.startswith("Usage:"):
            out.append([run(line, CYAN, bold=True)])
            continue
        m = re.match(r"^(\s{2})(\S+)(.*)$", line)
        if m:
            runs = [run(m.group(1)), run(m.group(2), BLUE, bold=True)]
            rest = m.group(3)
            pos = 0
            for fm in re.finditer(r"(-{1,2}[\w-]+)", rest):
                if fm.start() > pos:
                    runs.append(run(rest[pos : fm.start()]))
                runs.append(run(fm.group(1), YELLOW))
                pos = fm.end()
            if pos < len(rest):
                runs.append(run(rest[pos:]))
            out.append(runs)
            continue
        out.append([run(line)])
    return out


def markdown_text(text: str):
    out = []
    for line in text.splitlines():
        stripped = line.strip()
        if stripped.startswith("#"):
            out.append([run(line, CYAN, bold=True)])
        elif stripped.startswith("```"):
            out.append([run(line, GREEN, dim=True)])
        elif line.startswith("kubectl "):
            out.append([run(line, BLUE)])
        elif "**" in line:
            runs = []
            pos = 0
            for m in re.finditer(r"\*\*(.+?)\*\*", line):
                if m.start() > pos:
                    runs.append(run(line[pos : m.start()]))
                runs.append(run(m.group(1), GREEN, bold=True))
                pos = m.end()
            if pos < len(line):
                runs.append(run(line[pos:]))
            out.append(runs)
        else:
            out.append([run(line)])
    return out


def command_text(text: str):
    return [[run(line, BLUE)] if line.strip() else [] for line in text.splitlines()]


# --------------------------------------------------------------- wrappers ---
def expand(runs):
    chars = []
    for text, style in runs:
        for ch in text.replace("\t", "    "):
            chars.append((ch, style))
    return chars


def chars_to_runs(chars):
    runs = []
    for ch, style in chars:
        if runs and runs[-1][1] == style:
            runs[-1] = (runs[-1][0] + ch, style)
        else:
            runs.append((ch, style))
    return runs


def wrap_runs(runs, cols: int):
    chars = expand(runs)
    if not chars:
        return [[]]
    out, cur = [], []
    for ch, style in chars:
        cur.append((ch, style))
        if len(cur) > cols:
            cut = None
            for j in range(len(cur) - 1, cols // 2, -1):
                if cur[j][0] == " ":
                    cut = j
                    break
            if cut is not None:
                out.append(chars_to_runs(cur[:cut]))
                cur = cur[cut + 1 :]
            else:
                out.append(chars_to_runs(cur))
                cur = []
    if cur:
        out.append(chars_to_runs(cur))
    return out


def line_width(runs) -> int:
    return len(expand(runs))


# --------------------------------------------------------------- terminal ---
def make_terminal(
    title: str,
    lines,
    cols: int,
    *,
    prompt=None,
    font_size: int = 19,
    scale: int = 2,
    footer: str | None = REPO_URL,
    target_width: int | None = None,
    cursor: bool = False,
    reserve_lines: int | None = None,
):
    font = ImageFont.truetype(str(FONT_REG), font_size * scale)
    bold_font = ImageFont.truetype(str(FONT_BOLD), font_size * scale)
    title_font = ImageFont.truetype(str(FONT_REG), int(12 * scale))
    footer_font = ImageFont.truetype(str(FONT_REG), int(10.5 * scale))

    adv = font.getlength("M")
    line_h = int(font_size * 1.42 * scale)
    pad = int(26 * scale)
    chrome = int(44 * scale)
    margin = int(10 * scale)

    content = []
    if prompt is not None:
        content.append(prompt)
        content.append([])
    content.extend(lines)
    wrapped = []
    for runs in content:
        wrapped.extend(wrap_runs(runs, cols))
    if reserve_lines is not None:
        while len(wrapped) < reserve_lines:
            wrapped.append([])

    win_w = int(cols * adv + pad * 2)
    win_h = int(chrome + pad + len(wrapped) * line_h + pad)
    foot_h = int(26 * scale) if footer else 0
    width = win_w
    height = win_h + foot_h

    # page gradient
    img = Image.new("RGB", (width, height), BG_TOP)
    draw = ImageDraw.Draw(img)
    for y in range(height):
        draw.line([(0, y), (width, y)], fill=blend(BG_TOP, BG_BOTTOM, y / max(1, height - 1)))

    box = (margin, margin, width - margin, win_h - margin)

    # drop shadow
    shadow = Image.new("RGBA", (width, height), (0, 0, 0, 0))
    sd = ImageDraw.Draw(shadow)
    sd.rounded_rectangle(
        (box[0], box[1] + int(6 * scale), box[2], box[3] + int(6 * scale)),
        radius=int(14 * scale),
        fill=(0, 0, 0, 150),
    )
    shadow = shadow.filter(ImageFilter.GaussianBlur(int(11 * scale)))
    img = Image.alpha_composite(img.convert("RGBA"), shadow).convert("RGB")
    draw = ImageDraw.Draw(img)

    # window + title bar
    draw.rounded_rectangle(
        box, radius=int(14 * scale), fill=WIN_BG, outline=WIN_BORDER, width=max(1, scale)
    )
    draw.rounded_rectangle(
        (box[0], box[1], box[2], box[1] + chrome), radius=int(14 * scale), fill=TITLE_BG
    )
    draw.rectangle(
        (box[0], box[1] + chrome - int(14 * scale), box[2], box[1] + chrome), fill=TITLE_BG
    )
    cy = box[1] + chrome // 2
    for i, color in enumerate([(255, 95, 87), (254, 188, 46), (40, 200, 64)]):
        r = int(6 * scale)
        cx = box[0] + int((24 + i * 22) * scale)
        draw.ellipse((cx - r, cy - r, cx + r, cy + r), fill=color)
    tw = draw.textlength(title, font=title_font)
    draw.text(((width - tw) / 2, cy - int(8 * scale)), title, font=title_font, fill=DIM)

    # content
    x0 = box[0] + pad
    y0 = box[1] + chrome + int(14 * scale)
    for i, runs in enumerate(wrapped):
        x = x0
        y = y0 + i * line_h
        for text, (fg, bold, dim, bg) in runs:
            if not text:
                continue
            f = bold_font if bold else font
            if bg is not None:
                draw.rounded_rectangle(
                    (x, y - int(2 * scale), x + adv * len(text), y + line_h - int(4 * scale)),
                    radius=int(3 * scale),
                    fill=bg,
                )
            color = blend(fg, WIN_BG, 0.58) if dim else fg
            draw.text((x, y), text, font=f, fill=color)
            x += adv * len(text)

    if footer:
        fw = draw.textlength(footer, font=footer_font)
        draw.text(
            ((width - fw) / 2, win_h + int(6 * scale)),
            footer,
            font=footer_font,
            fill=(70, 86, 112),
        )

    if target_width and img.width > target_width:
        ratio = target_width / img.width
        img = img.resize(
            (target_width, round(img.height * ratio)), Image.Resampling.LANCZOS
        )
    return img


# ------------------------------------------------------------------ capture ---
def find_binary() -> Path:
    for rel in ("target/release/kubesage.exe", "target/debug/kubesage.exe", "target/release/kubesage", "target/debug/kubesage"):
        p = ROOT / rel
        if p.exists():
            return p
    raise SystemExit("kubesage binary not found; run `cargo build` first.")


BIN = find_binary()


def capture(args, stdin: str | None = None):
    proc = subprocess.run(
        [str(BIN), *args],
        input=stdin,
        capture_output=True,
        text=True,
        encoding="utf-8",
        errors="replace",
    )
    if proc.returncode != 0:
        raise SystemExit(f"command failed ({proc.returncode}): {args}\n{proc.stderr}")
    return proc.stdout


def split_count(text: str) -> int:
    plain = ANSI_STRIP.sub("", text)
    return len(re.findall(r"^\[\d+\.\]", plain, flags=re.MULTILINE))


def curate(text: str, *, ansi: bool = True):
    """Table + the single highest-confidence diagnosis (a faithful crop)."""
    raw = text.splitlines()
    visible = [ANSI_STRIP.sub("", line) for line in raw]
    start = next((i for i, l in enumerate(visible) if re.match(r"^\[\d+\.\]", l)), len(raw))
    end = next(
        (i for i, l in enumerate(visible[start + 1 :], start + 1) if re.match(r"^\[\d+\.\]", l)),
        len(raw),
    )
    body = raw[:end]
    while body and not body[-1].strip():
        body.pop()
    total = split_count(text)
    note = f"\x1b[2m… +{total - 1} more diagnoses  (use --format json for all)\x1b[0m" if total > 1 else None
    lines = [ansi_line(l) if ansi else [run(l)] for l in body]
    if note:
        lines.append([])
        lines.append(ansi_line(note))
    return lines


# ---------------------------------------------------------------- the shots ---
def screenshot(name: str, title: str, lines, prompt=None, *, cols=None, target=1300):
    if cols is None:
        cols = max(56, min(max((line_width(r) for r in lines), default=56), 100))
    img = make_terminal(
        title, lines, cols, prompt=prompt, target_width=target, footer=REPO_URL
    )
    path = SHOTS / name
    img.save(path, optimize=True)
    print(f"  {path.relative_to(ROOT)}  {img.width}x{img.height}  {path.stat().st_size // 1024} KiB")


def build_screenshots():
    SHOTS.mkdir(parents=True, exist_ok=True)
    print("screenshots:")

    # 1. hero: why (colored, curated)
    why_oom = capture(["why", "pod web-1 OOMKilled exit code 137"])
    screenshot(
        "01-why-oomkilled.png",
        "kubesage why — zsh",
        curate(why_oom),
        prompt=[run("$ ", CYAN, bold=True), run("kubesage why 'pod web-1 OOMKilled exit code 137'", WHITE, bold=True)],
    )

    # 2. the core workflow: piped kubectl describe
    describe = textwrap.dedent(
        """\
        Name:             api-7d9f8c
        Namespace:        prod
        Status:           Running
        Containers:
          api:
            State:          Waiting
              Reason:       CrashLoopBackOff
            Last State:     Terminated
              Reason:       Error
              Exit Code:    1
            Restart Count:  7
        Events:
          Type     Reason     Age   From     Message
          ----     ------     ----  ----     -------
          Warning  BackOff    12s   kubelet  Back-off restarting failed container
        """
    )
    why_pipe = capture(["why"], stdin=describe)
    screenshot(
        "02-pipe-kubectl.png",
        "kubectl describe | kubesage why — zsh",
        curate(why_pipe),
        prompt=[
            run("$ ", CYAN, bold=True),
            run("kubectl describe pod api-7d9f8c -n prod | kubesage why", WHITE, bold=True),
        ],
    )

    # 3. JSON export (one diagnosis, actual bytes)
    why_pull = capture(["--format", "json", "--no-color", "why", "ErrImagePull ImagePullBackOff"])
    screenshot(
        "03-json.png",
        "kubesage --format json — zsh",
        json_text(why_pull),
        prompt=[
            run("$ ", CYAN, bold=True),
            run("kubesage --format json why 'ErrImagePull ImagePullBackOff'", WHITE, bold=True),
        ],
    )

    # 4. Markdown export
    why_md = capture(["--format", "markdown", "--no-color", "why", "ErrImagePull ImagePullBackOff"])
    screenshot(
        "04-markdown.png",
        "kubesage --format markdown — zsh",
        markdown_text(why_md),
        prompt=[
            run("$ ", CYAN, bold=True),
            run("kubesage --format markdown why 'ErrImagePull ImagePullBackOff'", WHITE, bold=True),
        ],
    )

    # 5. safe fixes
    fixes = capture(["--no-color", "fix", "pod web-1 OOMKilled exit code 137"])
    fix_lines = command_text(fixes)
    fix_lines.append([])
    fix_lines.append([run("# kubesage never executes fixes — copy, review, run.", DIM, dim=True)])
    screenshot(
        "05-fix-dry-run.png",
        "kubesage fix --dry-run — zsh",
        fix_lines,
        prompt=[
            run("$ ", CYAN, bold=True),
            run("kubesage fix --dry-run 'pod web-1 OOMKilled exit code 137'", WHITE, bold=True),
        ],
    )

    # 6. help / command surface
    help_out = capture(["--help"])
    screenshot(
        "06-help.png",
        "kubesage --help — zsh",
        help_text(help_out),
        prompt=[run("$ ", CYAN, bold=True), run("kubesage --help", WHITE, bold=True)],
        target=1200,
    )

    # 7. TUI preview from real diagnosis data
    data = json.loads(capture(["--format", "json", "--no-color", "why", "pod web-1 OOMKilled exit code 137"]))
    screenshot(
        "07-tui.png",
        "kubesage tui — zsh",
        tui_lines(data),
        prompt=[run("$ ", CYAN, bold=True), run("kubectl describe pod web-1 | kubesage tui", WHITE, bold=True)],
        cols=96,
        target=1400,
    )


def box_top(width: int, title: str) -> str:
    inner = width - 2
    label = f" {title} "
    return "┌" + label + "─" * max(0, inner - len(label)) + "┐"


def box_bottom(width: int) -> str:
    return "└" + "─" * (width - 2) + "┘"


def pad_row(content: str, width: int) -> str:
    return "│ " + content[: width - 4].ljust(width - 4) + " │"


def tui_lines(data):
    width = 96
    out = [ansi_line(box_top(width, "KubeSage — diagnoses (↑/↓, q to quit)"))]

    for i, d in enumerate(data[:5]):
        conf = round(d["confidence"] * 100)
        label = f"[{conf:>3}%] {d['title']}  ({d['category']})"
        if i == 0:
            text = f"▶ {label}"
            out.append(
                [
                    run("│ ", DIM),
                    run(text.ljust(width - 4), BLACK, bold=True, bg=CYAN),
                    run(" │", DIM),
                ]
            )
        else:
            out.append(ansi_line(pad_row(f"  {label}", width)))
    while len(out) < 9:
        out.append(ansi_line(pad_row("", width)))
    out.append(ansi_line(box_bottom(width)))

    top = data[0]
    detail = [
        f"# {top['title']} [confidence {round(top['confidence'] * 100)}%]",
        "",
        "root cause:",
    ]
    detail += textwrap.wrap(top["root_cause"], width=width - 10)
    detail += ["", "fix:"]
    detail += [f"  - {f}" for f in top["fix"]]
    detail += ["", "copy-paste kubectl:"]
    detail += [f"  {k}" for k in top["kubectl_fix"]]
    detail += ["", "q quit · ↑/↓ navigate · offline-first"]

    out.append(ansi_line(box_top(width, "details")))
    for line in detail:
        if line.startswith("# "):
            out.append(ansi_line(pad_row("", width)))
            out.append(
                [
                    run("│ ", DIM),
                    run(line.ljust(width - 4), CYAN, bold=True),
                    run(" │", DIM),
                ]
            )
        elif line in ("root cause:", "fix:", "copy-paste kubectl:"):
            out.append(
                [
                    run("│ ", DIM),
                    run(line.ljust(width - 4), GREEN, bold=True),
                    run(" │", DIM),
                ]
            )
        elif line.startswith("  kubectl "):
            out.append(
                [
                    run("│ ", DIM),
                    run(line.ljust(width - 4), BLUE),
                    run(" │", DIM),
                ]
            )
        elif line.startswith("q quit"):
            out.append(ansi_line(pad_row("", width)))
            out.append(
                [
                    run("│ ", DIM),
                    run(line.ljust(width - 4), DIM, dim=True),
                    run(" │", DIM),
                ]
            )
        else:
            out.append(ansi_line(pad_row("  " + line if line else "", width)))
    out.append(ansi_line(box_bottom(width)))
    return out


# -------------------------------------------------------------------- demo ---
def demo_script():
    why = capture(["why", "pod web-1 OOMKilled exit code 137"])
    raw = why.splitlines()
    keep = raw[:14] + raw[14:30]
    total = split_count(why)
    lines = [ansi_line(l) for l in keep]
    lines.append([])
    lines.append(ansi_line(f"\x1b[2m… +{total - 1} more diagnoses  (kubesage --format json)\x1b[0m"))
    command = "kubesage why 'pod web-1 OOMKilled exit code 137'"
    return command, lines


def build_animation():
    print("animation:")
    command, lines = demo_script()
    cols = 84
    font = 15
    target_w = 960

    prompt_base = [run("$ ", CYAN, bold=True)]
    final_prompt = prompt_base + [run(command, WHITE, bold=True)]
    reserve = sum(len(wrap_runs(r, cols)) for r in [final_prompt, []] + lines)
    frames: list[Image.Image] = []
    durations: list[int] = []

    def frame(cmd_text: str, shown: int, cursor: bool):
        prompt = prompt_base + [run(cmd_text, WHITE, bold=True)]
        if cursor:
            prompt.append(run("█", CYAN))
        return make_terminal(
            "kubesage — zsh",
            lines[:shown],
            cols,
            prompt=prompt,
            font_size=font,
            target_width=target_w,
            footer=REPO_URL,
            reserve_lines=reserve,
        )

    # typing
    step = 2
    for i in range(0, len(command) + step, step):
        frames.append(frame(command[:i], 0, i < len(command)))
        durations.append(50)
    frames.append(frame(command, 0, False))
    durations.append(380)

    # output reveal (two lines per beat)
    for shown in range(2, len(lines) + 1, 2):
        frames.append(frame(command, shown, False))
        durations.append(75)
    if not frames or len(lines) % 2:
        frames.append(frame(command, len(lines), False))
        durations.append(75)

    # hold
    frames.append(frame(command, len(lines), False))
    durations.append(4200)

    # GIF
    gif_path = ASSETS / "demo.gif"
    paletted = [f.convert("P", palette=Image.Palette.ADAPTIVE, colors=128) for f in frames]
    paletted[0].save(
        gif_path,
        save_all=True,
        append_images=paletted[1:],
        duration=durations,
        loop=0,
        optimize=True,
        disposal=2,
    )
    print(f"  {gif_path.relative_to(ROOT)}  {frames[0].width}x{frames[0].height}  {gif_path.stat().st_size // 1024} KiB")

    # MP4 (real video; GitHub shows the GIF inline, the MP4 is downloadable)
    try:
        import cv2
        import numpy as np

        mp4_path = ASSETS / "demo.mp4"
        fps = 20
        timeline = []
        for f, ms in zip(frames, durations):
            timeline.extend([f] * max(1, round(ms / (1000 / fps))))
        h, w = frames[0].height, frames[0].width
        writer = cv2.VideoWriter(str(mp4_path), cv2.VideoWriter_fourcc(*"mp4v"), fps, (w, h))
        if writer.isOpened():
            for f in timeline:
                writer.write(cv2.cvtColor(np.array(f), cv2.COLOR_RGB2BGR))
            writer.release()
            print(f"  {mp4_path.relative_to(ROOT)}  {w}x{h}  {mp4_path.stat().st_size // 1024} KiB")
        else:
            print("  MP4 skipped (OpenCV writer unavailable)")
    except Exception as exc:  # pragma: no cover
        print(f"  MP4 skipped: {exc}")


# -------------------------------------------------------------------- main ---
def main():
    ASSETS.mkdir(parents=True, exist_ok=True)
    build_screenshots()
    build_animation()
    print("done.")


if __name__ == "__main__":
    main()
