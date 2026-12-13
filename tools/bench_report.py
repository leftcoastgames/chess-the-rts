#!/usr/bin/env python3
"""bench_report.py — the D27 turn-2 movement benchmark report generator.

Reads movement_bench.csv (course × level × style × watch rows, one per
ordered cohort) and produces movement_bench.md: the per-course style
comparison, family rollups, and the final scorecard.  Pure stdlib.

Usage: python3 scripts/bench_report.py <csv> <out.md>
"""
import csv
import sys
from collections import defaultdict

STYLES = ["BASE", "SWARM", "GOVERNED", "YIELD", "DRILL", "GOVDRILL", "SMOOTH"]


def load(path):
    rows = []
    with open(path, newline="") as f:
        for r in csv.DictReader(f):
            r["level"] = int(r["level"])
            r["arrive_s"] = None if r["arrive_s"] == "NA" else float(r["arrive_s"])
            for k in ("v_avg", "v_min", "coh_avg", "coh_min", "stuck_max",
                      "contact_pct", "ms_per_ktick"):
                r[k] = float(r[k])
            rows.append(r)
    return rows


def fmt(v, nd=1):
    return f"{v:.{nd}f}"


def cell_avg(rows, key):
    if not rows:
        return "—"
    return fmt(sum(r[key] for r in rows) / len(rows))


def main(csv_path, md_path):
    rows = load(csv_path)
    by_course = defaultdict(list)
    for r in rows:
        by_course[r["course"]].append(r)
    courses = list(dict.fromkeys(r["course"] for r in rows))  # CSV order
    levels = sorted({r["level"] for r in rows})

    out = []
    out.append("# The movement-style benchmark — D33 regen\n")
    legend = "L1=40 · L2=80 · L3=160 · L4=320"
    if levels and max(levels) < 4:
        legend = " · ".join(
            f"L{l}={40 * (2 ** (l - 1))}" for l in levels
        ) + " (RUN_L34 extends the ladder)"
    out.append(
        f"{len(courses)} stress courses × levels "
        f"{'/'.join(str(l) for l in levels)} ({legend} "
        "men/cohort) × 7 styles (SMOOTH — the product's default march since "
        "D33 — first among equals: D27's six reference laws remain on the "
        "dial as exhibits — the four passage courses and the sidle passage "
        "run against a standing holder, scored against "
        "its CLOSED lattice place).  Metrics per ordered cohort: time to "
        "destination (NA = never completed in the window), the body's mean "
        "pace and worst 1-second pace, mean/lowest cohesion (shape-keeping), "
        "the deepest stuck clock, the share of men in friend-contact (the "
        "push load — collisions stay ON in every style), and wall-clock cost "
        "per 1000 ticks.\n")

    # ---- per course × style table ----
    out.append("## Per course\n")
    out.append(
        "| course | style | arrived | arrive s | v_min (worst 1s) | coh avg | "
        "coh min | stuck max | contact % | ms/ktick |")
    out.append("|---|---|---|---|---|---|---|---|---|---|")
    for c in courses:
        crows = by_course[c]
        for s in STYLES:
            srows = [r for r in crows if r["style"] == s]
            if not srows:
                continue
            n_ok = sum(1 for r in srows if r["arrive_s"] is not None)
            arr = [r["arrive_s"] for r in srows if r["arrive_s"] is not None]
            arr_s = fmt(sum(arr) / len(arr)) if arr else "NA"
            out.append(
                f"| {c} | {s} | {n_ok}/{len(srows)} | {arr_s} | "
                f"{cell_avg(srows, 'v_min')} | {cell_avg(srows, 'coh_avg')} | "
                f"{cell_avg(srows, 'coh_min')} | "
                f"{fmt(max(r['stuck_max'] for r in srows), 2)} | "
                f"{cell_avg(srows, 'contact_pct')} | "
                f"{cell_avg(srows, 'ms_per_ktick')} |"
            )
        out.append("")

    # ---- family rollup ----
    out.append("## Family rollup (mean over courses in the family)\n")
    fam = defaultdict(list)
    for r in rows:
        fam[(r["family"], r["style"])].append(r)
    out.append("| family | style | arrived | coh avg | coh min | stuck max | contact % |")
    out.append("|---|---|---|---|---|---|---|")
    families = list(dict.fromkeys(r["family"] for r in rows))
    for f_ in families:
        for s in STYLES:
            frows = [r for r in rows if r["family"] == f_ and r["style"] == s]
            if not frows:
                continue
            n_ok = sum(1 for r in frows if r["arrive_s"] is not None)
            out.append(
                f"| {f_} | {s} | {n_ok}/{len(frows)} | {cell_avg(frows, 'coh_avg')} | "
                f"{cell_avg(frows, 'coh_min')} | "
                f"{fmt(max(r['stuck_max'] for r in frows), 2)} | "
                f"{cell_avg(frows, 'contact_pct')} |"
            )
        out.append("")

    # ---- scorecard ----
    out.append("## Scorecard (all courses × levels)\n")
    out.append("| style | arrive rate | mean arrive s | coh avg | coh min | "
               "stuck max | contact % | ms/ktick |")
    out.append("|---|---|---|---|---|---|---|---|")
    score = {}
    for s in STYLES:
        srows = [r for r in rows if r["style"] == s]
        if not srows:
            continue
        n_ok = sum(1 for r in srows if r["arrive_s"] is not None)
        arr = [r["arrive_s"] for r in srows if r["arrive_s"] is not None]
        score[s] = (n_ok / len(srows), sum(arr) / len(arr) if arr else None)
        out.append(
            f"| {s} | {n_ok}/{len(srows)} | "
            f"{fmt(sum(arr) / len(arr)) if arr else 'NA'} | "
            f"{cell_avg(srows, 'coh_avg')} | {cell_avg(srows, 'coh_min')} | "
            f"{fmt(max(r['stuck_max'] for r in srows), 2)} | "
            f"{cell_avg(srows, 'contact_pct')} | {cell_avg(srows, 'ms_per_ktick')} |"
        )
    with open(md_path, "w") as f:
        f.write("\n".join(out) + "\n")
    print(f"wrote {md_path} ({len(rows)} rows, {len(courses)} courses)")


if __name__ == "__main__":
    csv_arg = sys.argv[1] if len(sys.argv) > 1 else "movement_bench.csv"
    md_arg = sys.argv[2] if len(sys.argv) > 2 else "movement_bench.md"
    main(csv_arg, md_arg)
