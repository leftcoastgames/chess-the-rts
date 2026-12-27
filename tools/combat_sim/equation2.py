"""combat_sim.equation2 — cross-tier compression options for the curves.

The 45 s rule: a two-tier mismatch should end by pressure break inside
the D2 meter's floor (33-45 s), which means attrition must not
annihilate first. Each option reshapes the kill curve (and sometimes the
hit curve) while leaving equal fights untouched; the sweep measures the
cross-tier end times, the reliability of the wins, the mid-tier gaps,
and the D2 gang battery.
"""

from __future__ import annotations

import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from model import LADDER, TIER_ORDER, Cohort, FightResult, Params, run_fight
from report import f1, md_table, med

MEN = 30
SEEDS = 12
MONO_SEEDS = 6
MAX_T = 1200.0

CROSS = [
    ("heavy_rook", "light_pawn"),
    ("heavy_rook", "heavy_pawn"),
    ("heavy_queen", "light_pawn"),
    ("heavy_pawn", "light_pawn"),
    ("light_rook", "light_pawn"),
    ("heavy_knight", "light_pawn"),
    ("heavy_pawn", "light_bishop"),
]

OPTIONS = [
    ("O0 baseline", lambda: Params()),
    ("O1 kill flat 3%", lambda: Params(kill_bonus=0.0)),
    ("O2 kill 1+30/2000", lambda: Params(kill_base=0.01, kill_full=2000.0)),
    ("O3 moderate", lambda: Params(kill_base=0.015, kill_bonus=0.15, kill_full=800.0, hit_span=800.0)),
    ("O4 kill clamp 75", lambda: Params(kill_margin_clamp=75.0)),
    ("O5 squared curve", lambda: Params(kill_curve_pow=2.0)),
]


def fight(a: str, d: str, params: Params, seed: int) -> FightResult:
    """One 30v30 duel under the option's curves."""
    rng = random.Random(seed)
    ca = Cohort.muster(LADDER[a], MEN, team=0, params=params)
    cb = Cohort.muster(LADDER[d], MEN, team=1, params=params)
    return run_fight([ca, cb], rng, max_t=MAX_T)


def option_row(label: str, factory) -> list[str]:
    """One option: cross times, mirrors, gang battery, monotonicity."""
    params = factory()
    row = [label]
    for i, (a, d) in enumerate(CROSS):
        ends = []
        for s in range(SEEDS):
            r = fight(a, d, params, 60000 + i * 131 + s)
            ends.append(r.duration)
        row.append(f1(med(ends)))
    for j, name in enumerate(("light_pawn", "heavy_pawn")):
        ends = [fight(name, name, params, 70000 + j * 50 + s).duration for s in range(SEEDS)]
        row.append(f1(med(ends)))
    for gi, att_n in enumerate((2, 3)):
        ends = []
        for s in range(SEEDS):
            rng = random.Random(80000 + gi * 90 + s)
            cohorts = [Cohort.muster(LADDER["light_pawn"], MEN, team=0, params=params) for _ in range(att_n)]
            cohorts.append(Cohort.muster(LADDER["light_pawn"], MEN, team=1, params=params))
            ends.append(run_fight(cohorts, rng, max_t=MAX_T).duration)
        row.append(f1(med(ends)))
    good = 0
    total = 0
    for ia, a in enumerate(TIER_ORDER):
        for ib, b in enumerate(TIER_ORDER):
            if ib // 2 >= ia // 2:
                continue
            wins = 0
            for s in range(MONO_SEEDS):
                r = fight(a, b, params, 90000 + ia * 37 + ib * 11 + s)
                ra, rb = r.per
                if rb.broke_t is not None or rb.annihilated_t is not None:
                    wins += 1
            total += 1
            if wins >= MONO_SEEDS - 1:
                good += 1
    row.append(f"{good}/{total}")
    return row


def main() -> None:
    """Run every option over the battery and print the matrix."""
    rows = [option_row(label, factory) for label, factory in OPTIONS]
    print("## Cross-tier compression: median end seconds (all with the D2 meter)\n")
    print(md_table(
        ["option", "rook/lp", "rook/hp", "queen/lp", "hp/lp", "lrook/lp", "hknight/lp", "hp/lbish", "mirror lp", "mirror hp", "gang2", "gang3", "monotone"],
        rows,
    ))
    print("\nTargets: rook/lp and queen/lp >= 45 s ending by break (not annihilation);")
    print("mirrors stay 90-240 s; gang3 15-30 s; monotone = higher tier won >= 5/6.")


if __name__ == "__main__":
    main()