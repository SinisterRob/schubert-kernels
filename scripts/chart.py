"""Render README charts from recorded latency samples."""
import csv
import math
import statistics
from html import escape
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def duration(ns):
    if ns < 1000:
        return f"{ns} ns"
    if ns < 1_000_000:
        return f"{ns / 1000:.3g} µs"
    return f"{ns / 1_000_000:.3g} ms"


def chart(file, title, header, rows, footer, comparison=False):
    ratio = "C / RUST" if comparison else "SPEEDUP"
    height = 140 + 43 * len(rows)
    svg = [
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 920 {height}" width="920" height="{height}" role="img" aria-labelledby="title desc">',
        f'<title id="title">{title}</title>',
        f'<desc id="desc">Time per input or batch. Each pair of bars uses a separate linear scale. Orange shows {header[2]}, blue shows {header[1]}.</desc>',
        '<style>text{font-family:"Segoe UI",Helvetica,Arial,sans-serif;fill:#e6edf3;font-size:13px}.note{fill:#a6b1bf;font-size:12px}.head{fill:#98a5b5;font-size:10px;letter-spacing:.8px;font-weight:bold}.num{font-family:Consolas,"DejaVu Sans Mono",monospace;font-size:11px}.new{fill:#ffba72}.old{fill:#80d9ff}.ratio{font-size:13px;font-weight:bold;fill:#ff922f}</style>',
        f'<rect x=".5" y=".5" width="919" height="{height-1}" rx="12" fill="#0d1117" stroke="#30363d"/>',
        f'<text x="26" y="36" style="font-size:17px;font-weight:bold">{title}</text>',
        '<text class="note" x="26" y="56">Linear scale per benchmark · lower is faster</text>',
        '<path d="M26 72H894" stroke="#262c36"/>',
        '<text class="head" x="26" y="91">WORKLOAD</text>',
        '<text class="head" x="282" y="91">MEDIAN TIME</text>',
        f'<text class="head" x="893" y="91" text-anchor="end">{ratio}</text>',
    ]
    series = [(2, "#ff7900", "new"), (1, "#38bdf8", "old")]
    for x, (index, color, _) in zip((660, 785) if comparison else (735, 825), series):
        svg.append(f'<rect x="{x}" y="26" width="10" height="10" rx="2" fill="{color}"/>')
        svg.append(f'<text x="{x+17}" y="36">{header[index]}</text>')

    for i, row in enumerate(rows):
        y = 121 + 43*i
        old, new = row[1:]
        if i % 2:
            svg.append(f'<rect x="18" y="{y-20}" width="884" height="40" rx="6" fill="#12181f"/>')
        svg.append(f'<text x="26" y="{y+5}">{escape(row[0])}</text>')
        for dy, (index, color, cls) in zip((-7, 7), series):
            ns = row[index]
            width = 423 * ns / max(old, new)
            svg.append(f'<rect x="282" y="{y+dy-4}" width="{width:.2f}" height="8" rx="2" fill="{color}"/>')
            svg.append(f'<text x="{290+width:.2f}" y="{y+dy+4}" class="num {cls}">{duration(ns)}</text>')
        color = ' style="fill:#80d9ff"' if old < new else ''
        svg.append(f'<text class="num ratio"{color} x="893" y="{y+5}" text-anchor="end">{old/new:.2f}×</text>')

    svg.extend([
        f'<text class="note" x="26" y="{height-15}">Intel Core i9-14900K · Rust 1.97.0 · single thread · {footer}</text>',
        '</svg>',
    ])
    (ROOT / f"assets/{file}.svg").write_text("\n".join(svg) + "\n", encoding="utf-8")


with (ROOT / "docs/timings.tsv").open(encoding="utf-8") as f:
    header, *times = csv.reader(f, delimiter="\t")
chart("benchmarks", "Steady-State Kernel Latency", header,
      [(label, int(a), int(b)) for label, a, b in times],
      "median of nine samples · 352-query rows time the full batch")

with (ROOT / "docs/staircases.tsv").open(encoding="utf-8") as f:
    entries = list(csv.DictReader(f, delimiter="\t"))

rows = []
for k in sorted({int(row["rows"]) for row in entries}):
    group = [row for row in entries if int(row["rows"]) == k]
    answers = {int(row["coefficient"]) for row in group}
    if len(answers) != 1:
        raise ValueError(f"Different coefficients for {k} rows")
    label = f"{k} rows · coefficient {answers.pop():,}"
    medians = [statistics.median(float(row["ns"]) for row in group if row["method"] == m)
               for m in ("C", "Rust")]
    rows.append((label, *medians))
chart("staircases", "Littlewood–Richardson Staircases",
      ("Workload", "LRCalc 2.1 (C)", "v0.1.7 (Rust)"), rows,
      "median of seven one-second windows · C / Rust above 1 favors Rust", True)


def tournaments():
    with (ROOT / "docs/tournaments.tsv").open(encoding="utf-8") as f:
        samples = list(csv.DictReader(f, delimiter="\t"))
    svg = [
        '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 920 548" width="920" height="548" role="img" aria-labelledby="title desc">',
        '<title id="title">Balanced staircase squares · v0.1.8</title>',
        '<desc id="desc">Time per coefficient on a logarithmic scale. Orange shows Rust on 5–15 rows, blue shows LRCalc C on 5–10 rows.</desc>',
        '<style>text{font:13px "Segoe UI",Helvetica,Arial,sans-serif;fill:#e6edf3}.note{fill:#a6b1bf;font-size:12px}.head{fill:#a6b1bf;font-size:10px;letter-spacing:.7px;font-weight:bold}.num{font:12px Consolas,"DejaVu Sans Mono",monospace}.rust{fill:#ffad62}.c{fill:#80d9ff}</style>',
        '<rect x=".5" y=".5" width="919" height="547" rx="12" fill="#0d1117" stroke="#30363d"/>',
        '<text x="25" y="34" style="font-size:18px;font-weight:bold">Balanced staircase squares</text>',
        '<text x="25" y="55" class="note">Time per exact coefficient · logarithmic scale · lower is faster</text>',
        '<circle cx="633" cy="33" r="5" fill="#ff7900"/><text x="646" y="37">Rust v0.1.8</text>',
        '<circle cx="754" cy="33" r="5" fill="#38bdf8"/><text x="767" y="37">LRCalc 2.1 (C)</text>',
        '<path d="M25 70H895M25 500H895" stroke="#30363d"/>',
    ]

    def label(x, y, text, cls="num", anchor="end"):
        svg.append(f'<text class="{cls}" x="{x}" y="{y}" text-anchor="{anchor}">{text}</text>')

    for x, title in [(59, "ROWS"), (244, "COEFFICIENT"), (707, "RUST"), (797, "C"), (893, "C / RUST")]:
        label(x, 92, title, "head")
    for i, tick in enumerate(["100 ns", "1 µs", "10 µs", "100 µs", "1 ms", "10 ms", "100 ms", "1 s"]):
        x = 282 + i*47
        label(x, 92, tick, "head", "middle")
        svg.append(f'<path d="M{x} 103V493" stroke="#29323e" stroke-dasharray="3 4"/>')
    for n in range(5, 16):
        group = [r for r in samples if int(r["rows"]) == n]
        values = {int(r["coefficient"]) for r in group}
        if len(values) != 1:
            raise ValueError(f"Check {n}-row results")
        y = 120 + (n-5)*36
        if n % 2 == 0:
            svg.append(f'<rect x="17" y="{y-17}" rx="5" width="886" height="34" fill="#8195ac" opacity=".055"/>')
        label(56, y+4, n)
        label(244, y+4, f"{values.pop():,}")
        positions = []
        medians = []
        for method, x, cls in [("Rust", 707, "rust"), ("C", 797, "c")]:
            times = [float(r["ns"]) for r in group if r["method"] == method]
            if method == "C" and n > 10:
                label(x, y+4, "—", "note")
                continue
            if len(times) != 7:
                raise ValueError(f"Expected seven {method} windows for {n} rows")
            ns = statistics.median(times)
            medians.append(ns)
            label(x, y+4, duration(ns), "num "+cls)
            positions.append(282 + 47*math.log10(ns/100))
        if len(medians) == 2:
            label(893, y+4, f"{medians[1]/medians[0]:,.2f}×")
            svg.append(f'<path d="M{positions[0]:.2f} {y-4}L{positions[1]:.2f} {y+4}" stroke="#748394" stroke-width="1.5"/>')
        else:
            label(893, y+4, "—", "note")
        for pos, dy, color in zip(positions, [-4, 4], ["#ff7900", "#38bdf8"]):
            svg.append(f'<circle cx="{pos:.2f}" cy="{y+dy}" r="4.2" fill="{color}"/>')
    label(25, 527, "Intel Core i9-14900K · single thread · median of seven one-second windows · C measured through 10 rows", "note", "start")
    svg.append("</svg>")
    (ROOT / "assets/tournaments.svg").write_text("\n".join(svg)+"\n", encoding="utf-8")


tournaments()
