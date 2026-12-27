"""combat_sim.duel — the 1v1 ladder sweep over every roster pair.

Fights cohort-vs-cohort at full formation modifiers with no geometry and
no rotation, then reports duration, exchange and break behavior.

Mirrors report the equal-fight grind: first-kill timing and how fights
actually end (break vs annihilation vs fatigue timeout).
"""

from __future__ import annotations

import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from model import LADDER, TIER_ORDER, Cohort, FightResult, run_fight
from report import f1, md_table, med, pctiles

MEN = 30
SEEDS = 20
MAX_T = 1200.0


def pair_seed(a: str, d: str, s: int, coh: float) -> int:
    """A stable per-run seed: no salted hash, same numbers every time."""
    ia, idd = TIER_ORDER.index(a), TIER_ORDER.index(d)
    return ((ia * len(TIER_ORDER) + idd) * 1000 + s) * 10 + int(coh * 10)


def fight_pair(a: str, d: str, seeds: int, coherence: float) -> list[FightResult]:
    """Simulate one unordered pair across seeds, a as row and d as column."""
    out = []
    for s in range(seeds):
        rng = random.Random(pair_seed(a, d, s, coherence))
        ca = Cohort.muster(LADDER[a], MEN, team=0, coherence=coherence)
        cd = Cohort.muster(LADDER[d], MEN, team=1, coherence=coherence)
        out.append(run_fight([ca, cd], rng, max_t=MAX_T))
    return out


def pair_row(a: str, d: str, results: list[FightResult]) -> list[str]:
    """One matrix row: winner rate, duration, exchange, first kill, end shape."""
    a_wins = 0
    durs, ka, kd, fks = [], [], [], []
    grind = 0
    for r in results:
        ra, rd = r.per
        a_lost = ra.broke_t is not None or ra.annihilated_t is not None
        d_lost = rd.broke_t is not None or rd.annihilated_t is not None
        if a_lost and d_lost:
            a_end = min(x for x in (ra.broke_t, ra.annihilated_t) if x is not None)
            d_end = min(x for x in (rd.broke_t, rd.annihilated_t) if x is not None)
            if d_end < a_end:
                a_wins += 1
        elif d_lost:
            a_wins += 1
        elif r.end_reason == "timeout":
            grind += 1
        durs.append(r.duration)
        ka.append(float(ra.kills))
        kd.append(float(rd.kills))
        if r.first_kill_t is not None:
            fks.append(r.first_kill_t)
    n = float(len(results))
    _, dmed, _ = pctiles(durs)
    _, kamed, _ = pctiles(ka)
    _, kdmed, _ = pctiles(kd)
    if fks:
        fk_med = med(fks)
        fk_txt = f1(fk_med) if fk_med < MAX_T else "-"
    else:
        fk_txt = "-"
    return [a, d, f"{a_wins}/{int(n) - grind}", f1(dmed), f1(kamed), f1(kdmed), fk_txt, str(grind)]


def main() -> None:
    """Run the full ladder sweep and print the matrices."""
    rows = []
    for i, a in enumerate(TIER_ORDER):
        for d in TIER_ORDER[i:]:
            rows.append(pair_row(a, d, fight_pair(a, d, SEEDS, 1.0)))
    print("## 1v1 ladder, full modifiers (coherence 1.0)\n")
    print(md_table(
        ["side_a", "side_b", "a_wins/decided", "dur_med", "kills_a", "kills_b", "fk_med", "grinds"],
        rows,
    ))
    mrows = []
    for name in TIER_ORDER:
        rs = fight_pair(name, name, SEEDS, 1.0)
        durs = [r.duration for r in rs]
        fks = [r.first_kill_t for r in rs if r.first_kill_t is not None]
        ends: dict[str, int] = {}
        for r in rs:
            ends[r.end_reason] = ends.get(r.end_reason, 0) + 1
        mrows.append([
            name, f1(med(fks)) if fks else "-", f1(med(durs)),
            f"{ends.get('broken', 0)}b/{ends.get('annihilated', 0)}a/{ends.get('timeout', 0)}t",
        ])
    print("\n## Mirror matches: the equal-fight grind\n")
    print(md_table(["type", "first_kill_med", "duration_med", "ends broken/annih/timeout"], mrows))


if __name__ == "__main__":
    main()
