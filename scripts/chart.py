"""Render the README comparison from the recorded nanosecond medians."""
import csv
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
