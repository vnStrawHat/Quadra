"""The tables of the dashboard bench (specs/14, "A dashboard that grows"), from the samples
tools/dashboard.sh wrote: python tools/dashboard.py .tmp/bench/dashboard.jsonl

Capacity, slope, the percentile and the compact counts are computed as gui-bench's plots do
(its plots/capacity.py, slope.py and common.py at commit 09e4a1f), so that a number here means
what a number there means.
"""

import json
import math
import sys

BUDGET = 1000 / 144  # a frame of 144 Hz, in ms
RESPONSES = [  # the probe, and its title in the benchmark's capacity table
    ("hover-row", "Hover row"), ("hover-nav", "Hover nav"), ("key-type", "Type"),
    ("click-compare", "Toggle"), ("click-menu", "Menu"), ("click-sort", "Sort"),
    ("click-filter", "Filter"), ("key-search", "Search"), ("page-messages", "Messages"),
    ("page-overview", "Overview"),
]
PACED = [("scroll", "Glide"), ("scroll-fling", "Fling"), ("live", "Live")]


def percentile(values, q):
    ordered = sorted(values)
    return ordered[min(len(ordered) - 1, max(0, round((len(ordered) - 1) * q)))]


def compact(value):
    if value >= 1_000_000:
        return f"{value / 1_000_000:g}M"
    if value >= 10_000:
        return f"{value / 1000:.0f}k"
    if value >= 1000:
        return f"{value / 1000:.1f}k".replace(".0k", "k")
    return f"{value:.0f}"


def crossing(points, passes, budget):
    """The size up to which every value of (size, value) points passes."""
    if not points:
        return "–"
    held = 0
    while held < len(points) and passes(points[held][1]):
        held += 1
    if held == 0:
        return f"< {compact(points[0][0])}"
    if held == len(points):
        return f"≥ {compact(points[-1][0])}"
    (x0, y0), (x1, y1) = points[held - 1], points[held]
    if budget is None or y0 <= 0 or y1 <= y0:
        return compact(x0)
    t = (math.log(budget) - math.log(y0)) / (math.log(y1) - math.log(y0))
    return compact(math.exp(math.log(x0) + t * (math.log(x1) - math.log(x0))))


def slope(points):
    """The least-squares slope of the medians, in ms per 1,000 elements."""
    points = [(x / 1000, y) for x, y in points]
    if len(points) < 2:
        return "–"
    mx, my = (sum(p[i] for p in points) / len(points) for i in (0, 1))
    spread = sum((x - mx) ** 2 for x, _ in points)
    fit = sum((x - mx) * (y - my) for x, y in points) / spread
    return "< 0.01" if fit < 0.01 else f"{fit:.2f}" if fit < 10 else f"{fit:.0f}"


def missed(ms):
    """The share of refreshes without a new frame, were the frames shown at 144 Hz: a frame
    that takes k refreshes misses k - 1 of them."""
    took = [max(1, math.ceil(v / BUDGET)) for v in ms]
    return (sum(took) - len(took)) / sum(took)


def table(head, rows):
    print("| " + " | ".join(head) + " |")
    print("|" + "---|" * len(head))
    for row in rows:
        print("| " + " | ".join(str(cell) for cell in row) + " |")
    print()


def main(path):
    runs = [json.loads(line) for line in open(path, encoding="utf-8") if line.strip()]
    for gpu, title in ((True, "to the end of the GPU's work"), (False, "the CPU alone")):
        of = lambda scenario: [r for r in runs if r["gpu"] == gpu and r["scenario"] == scenario]
        app, rows = of("app"), of("list")
        if not app:
            continue
        sizes = sorted({r["elements"] for r in app})
        nodes = {r["elements"]: r["nodes"] for r in app if r["probe"] == "hover-row"}
        curve = lambda probe, f: [(r["elements"], f(r["ms"])) for r in sorted(app, key=lambda r: r["elements"]) if r["probe"] == probe]
        print(f"## A response, {title}\n")
        print("Elements as the spec counts them (Quadra's nodes): " + ", ".join(f"{compact(s)} ({nodes[s]:,})" for s in sizes) + "\n")
        head = ["Probe"] + [f"{compact(s)}: median (p95) ms" for s in sizes] + ["Slope ms/1k", "Capacity at 144 Hz"]
        body = []
        for probe, name in RESPONSES:
            median, p95 = curve(probe, lambda ms: percentile(ms, 0.5)), dict(curve(probe, lambda ms: percentile(ms, 0.95)))
            cells = [f"{m:.1f} ({p95[s]:.1f})" for s, m in median]
            capacity = crossing(sorted(p95.items()), lambda v: v <= BUDGET, BUDGET)
            body.append([name] + cells + [slope(median), capacity])
        table(head, body)
        # A toggle's two ways, apart: the way there is every other sample from the first.
        for probe, there, back in (("key-search", "hides every order", "brings them back"), ("click-filter", "hides a status", "shows it"), ("click-sort", "sorts", "unsorts")):
            ways = [(s, percentile(ms[0::2], 0.5), percentile(ms[1::2], 0.5)) for s, ms in curve(probe, list)]
            print(f"{probe}: " + "; ".join(f"{compact(s)}: {there} {a:.1f} ms, {back} {b:.1f} ms" for s, a, b in ways) + "\n")
        print(f"## Refreshes missed at 144 Hz (modelled), {title}\n")
        head = ["Measurement"] + [compact(s) for s in sizes] + ["Holds 144 Hz up to"]
        body = []
        for probe, name in PACED:
            # The median of the rounds' shares, as the benchmark takes it.
            had = {s: percentile([share for at, share in curve(probe, missed) if at == s], 0.5) for s, _ in curve(probe, missed)}
            shares = sorted(had.items())
            cells = [f"{had[s] * 100:.1f} %" if s in had else "–" for s in sizes]
            body.append([name] + cells + [crossing(shares, lambda v: v <= 0.01, None)])
        table(head, body)
        print(f"## The virtual list, {title}\n")
        head = ["Rows", "Nodes", "Hover row: median (p95) ms", "Sort: median ms, there / back", "Glide missed", "Fling missed"]
        body = []
        for count in sorted({r["rows"] for r in rows}):
            at = {r["probe"]: r for r in rows if r["rows"] == count}
            hover, sort = at["hover-row"]["ms"], at["click-sort"]["ms"]
            share = lambda probe: percentile([missed(r["ms"]) for r in rows if r["rows"] == count and r["probe"] == probe], 0.5)
            body.append([f"{count:,}", at["hover-row"]["nodes"], f"{percentile(hover, 0.5):.1f} ({percentile(hover, 0.95):.1f})",
                         f"{percentile(sort[0::2], 0.5):.1f} / {percentile(sort[1::2], 0.5):.1f}",
                         f"{share('scroll') * 100:.1f} %", f"{share('scroll-fling') * 100:.1f} %"])
        table(head, body)


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")  # the signs of the tables, on any console
    main(sys.argv[1] if len(sys.argv) > 1 else ".tmp/bench/dashboard.jsonl")
