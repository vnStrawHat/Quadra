"""The tables of tools/guibench.py's measurements (specs/14, "The benchmark's apps on
Windows"): python tools/guibench_report.py .tmp/bench/guibench.jsonl
"""

import json
import sys

from dashboard import compact, percentile, slope, table

PROBES = [
    ("hover-row", "Hover row"), ("hover-nav", "Hover nav"), ("key-type", "Type"), ("click-compare", "Toggle"),
    ("click-menu", "Menu"), ("click-sort", "Sort"), ("click-filter", "Filter"), ("key-search", "Search"),
    ("page-messages", "Messages"), ("page-overview", "Overview"),
]


# The benchmark's flag on an app whose `app` results it does not rank against the others'.
FLAGGED = {"nsh": "culling", "nsh-rs": "culling"}


def elements(rows):
    return 228 + 11 * rows


def main(path):
    runs = [json.loads(line) for line in open(path, encoding="utf-8") if line.strip()]
    apps = list(dict.fromkeys(r["app"] for r in runs))
    sizes = sorted({r["rows"] for r in runs if r["scenario"] == "app"})
    lists = sorted({r["rows"] for r in runs if r["scenario"] == "list"})
    pick = lambda app, scenario, rows, probe: [r for r in runs if (r["app"], r["scenario"], r["rows"], r["probe"]) == (app, scenario, rows, probe)]
    one = lambda app, scenario, rows, probe, key: next((r[key] for r in pick(app, scenario, rows, probe) if key in r), None)
    cell = lambda value, digits=1: "–" if value is None else f"{value:.{digits}f}"
    median = lambda values: None if not values else percentile(values, 0.5)
    # A probe's two ways: its own input and the one that brings the state back, which for a
    # toggle is the same input again (every other sample).
    pair = lambda there, back: "–" if not there or not back else f"{percentile(there, 0.5):.1f} / {percentile(back, 0.5):.1f}"
    ways = lambda cpu, undo=None: pair(cpu, undo) if undo else pair((cpu or [])[0::2], (cpu or [])[1::2])
    large = compact(elements(sizes[-1]))

    slow = sum(1 for r in runs if r["probe"] == "session" and r.get("window_s"))
    if slow:
        print(f"{slow} of {sum(r['probe'] == 'session' for r in runs)} cells were measured with a slow compositor (the display off):")
        print("a sample is then the processor used in the 2 s after the input and until the app rests, less its idle.\n")
    covered = sum(1 for r in runs if r["probe"] == "session" and r.get("covered"))
    if covered:
        print(f"{covered} cells were measured under another window (a locked screen): a wheel may not have reached the app.\n")
    dead = [f"{r['app']} {r['scenario']} {r['rows']}" for r in runs if r["probe"] == "end" and not r["alive"]]
    if dead:
        print(f"The app ended before its cell did, whose numbers are then of no app: {', '.join(dead)}.\n")
    flagged = [f"{app} (`{FLAGGED[app]}`)" for app in apps if app in FLAGGED]
    if flagged:
        print(f"Flagged by the benchmark, which does not rank their `app` results against the others': {', '.join(flagged)}.\n")
    print("## What an interaction costs the process (processor ms until it rests, the median)\n")
    print("Seen: at how many of the sizes the window's picture showed the response and its way back;")
    print("`–` where the toolkit gives no picture. `!n`: n responses never came to rest.\n")
    for probe, title in PROBES:
        body = []
        for app in apps:
            points = [(elements(n), median(one(app, "app", n, probe, "cpu_ms"))) for n in sizes]
            had = [(x, y) for x, y in points if y is not None]
            if not had:
                continue
            seen = [one(app, "app", n, probe, "seen") for n in sizes]
            mark = "–" if all(s is None for s in seen) else f"{sum(s is True for s in seen)}/{len(sizes)}"
            capped = sum(one(app, "app", n, probe, "capped") or 0 for n in sizes)
            both = ways(one(app, "app", sizes[-1], probe, "cpu_ms"), one(app, "app", sizes[-1], probe, "undo_ms"))
            body.append([app] + [cell(y) for _, y in points] + [slope(had), both, mark + (f" !{capped}" if capped else "")])
        if body:
            print(f"**{title}** (`{probe}`)\n")
            head = ["App"] + [compact(elements(n)) for n in sizes]
            table(head + ["Slope ms/1k", f"There / back at {large}", "Seen"], body)

    print("## A second of scrolling and of the live updates (processor ms a second)\n")
    body = []
    for app in apps:
        for probe in ("scroll", "live"):
            values = [median([r["cpu_ms_per_s"] for r in pick(app, "app", n, probe)]) for n in sizes]
            body.append([f"{app}, {probe}"] + [cell(v, 0) for v in values])
    table(["App"] + [compact(elements(n)) for n in sizes], body)

    print("## Startup, memory and idle\n")
    small, big = sizes[0], sizes[-1]
    head = ["App", f"Window ms ({small} rows)", "At rest after ms", "Processor ms", f"At rest after ms ({big} rows)",
            f"Private MB ({small})", f"Private MB ({big})", "KB a row", "Idle processor ms/s", "Binary MB"]
    body = []
    for app in apps:
        at = lambda rows, key: one(app, "app", rows, "startup", key)
        low, high = at(small, "private_mb"), at(big, "private_mb")
        a_row = None if None in (low, high) or big == small else (high - low) * 1024 / (big - small)
        body.append([app, cell(at(small, "window_ms"), 0), cell(at(small, "ready_ms"), 0), cell(at(small, "cpu_ms"), 0),
                     cell(at(big, "ready_ms"), 0), cell(low), cell(high), cell(a_row), cell(one(app, "app", small, "idle", "cpu_ms_per_s"), 2),
                     cell(at(small, "binary_mb"))])
    table(head, body)

    if lists:
        print("## The virtual list\n")
        head = ["App"] + [f"{n:,} rows: {what}" for n in lists for what in ("private MB", "at rest after ms", "sort ms (there / back)", "scroll ms/s")]
        body = []
        for app in apps:
            row = [app]
            for n in lists:
                scroll = median([r["cpu_ms_per_s"] for r in pick(app, "list", n, "scroll")])
                row += [cell(one(app, "list", n, "startup", "private_mb")), cell(one(app, "list", n, "startup", "ready_ms"), 0),
                        ways(one(app, "list", n, "click-sort", "cpu_ms")), cell(scroll, 0)]
            body.append(row)
        table(head, body)


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    main(sys.argv[1] if len(sys.argv) > 1 else ".tmp/bench/guibench.jsonl")
