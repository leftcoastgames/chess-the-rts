"""combat_sim.equation3 — flat-kill rates (3% vs 5%) x cap-collapse modes.

Both rulings land together: kills flat (no margin scaling) and the
formation meter shrinking as men fall, measured against nominal
strength. At nominal-80 cohorts: cross-tier ends with the
rout-vs-annihilation split, mirrors, the D2 gang battery, and the
merge-value scenario — a merged 32-man remnant (nominal 80, cap 52
under linear) against the same men fighting unmerged (two 16-man
fragments at cap 36 each).
"""

from __future__ import annotations

import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from model import LADDER, Cohort, Params, run_fight
from report import f1, md_table, med

MEN = 80
SEEDS = 8
MAX_T = 1200.0
KILLS = (0.03, 0.05)
MODES = ("fixed", "linear", "collapse60", "proportional", "sqrt")

CROSS = [
    ("heavy_rook", "light_pawn"),
    ("heavy_rook", "heavy_pawn"),
    ("heavy_queen", "light_pawn"),
    ("heavy_pawn", "light_pawn"),
    ("light_rook", "light_pawn"),
    ("heavy_knight", "light_pawn"),
    ("heavy_pawn", "light_bishop"),
]


def cohort(name: str, n: int, team: int, params: Params, nominal: int | None = None) -> Cohort:
    """A cohort at its organizational strength (nominal may exceed the men)."""
    return Cohort.muster(LADDER[name], n, team=team, params=params, nominal=nominal)


def cross_cell(a: str, d: str, params: Params) -> str:
    """Median end seconds plus the rout-vs-annihilation split."""
    durs, broke, annih = [], 0, 0
    for s in range(SEEDS):
        rng = random.Random(60000 + s)
        ca = cohort(a, MEN, 0, params)
        cb = cohort(d, MEN, 1, params)
        r = run_fight([ca, cb], rng, max_t=MAX_T)
        durs.append(r.duration)
        rd = r.per[1]
        if rd.broke_t is not None:
            broke += 1
        elif rd.annihilated_t is not None:
            annih += 1
    tag = f"{broke}b/{annih}a" if (broke or annih) else "held"
    return f"{f1(med(durs))} ({tag})"


def mirror_cell(name: str, params: Params) -> str:
    """Median mirror duration (the equal-fight grind under the option)."""
    durs = []
    for s in range(SEEDS):
        rng = random.Random(65000 + s)
        ca = cohort(name, MEN, 0, params)
        cb = cohort(name, MEN, 1, params)
        durs.append(run_fight([ca, cb], rng, max_t=MAX_T).duration)
    return f1(med(durs))


def gang_cell(n_att: int, params: Params) -> str:
    """Median defender break time for the D2 gang battery."""
    durs, broke = [], 0
    for s in range(SEEDS):
        rng = random.Random(68000 + s)
        cohorts = [cohort("light_pawn", MEN, 0, params) for _ in range(n_att)]
        cohorts.append(cohort("light_pawn", MEN, 1, params))
        r = run_fight(cohorts, rng, max_t=MAX_T)
        rd = r.per[-1]
        if rd.broke_t is not None or rd.annihilated_t is not None:
            broke += 1
            durs.append(r.duration)
    return f"{f1(med(durs))} ({broke}/{SEEDS})" if durs else "-"

def merge_rows(kr: float, mode: str) -> list[str]:
    """The merge-value scenario: merged remnant vs the same men as fragments.

    Both sides field 32 light pawns of nominal 80 — the merged side as one
    cohort (cap collapsed once), the other as two 16-man fragments (each
    collapsing at half the casualties). Same men, different organization.
    """
    params = Params(kill_bonus=0.0, kill_base=kr, press_collapse=mode)
    merged_wins = 0
    times = []
    for s in range(SEEDS):
        rng = random.Random(72000 + s)
        ca = cohort("light_pawn", 32, 0, params, nominal=80)
        cb1 = cohort("light_pawn", 16, 1, params, nominal=80)
        cb2 = cohort("light_pawn", 16, 1, params, nominal=80)
        r = run_fight([ca, cb1, cb2], rng, max_t=180.0, stop_on_break=False)
        merged_alive = r.per[0].alive
        frag_alive = r.per[1].alive + r.per[2].alive
        if merged_alive > frag_alive:
            merged_wins += 1
        times.append(r.duration)
    return [
        f"{kr:.0%} + {mode}",
        f"{merged_wins}/{SEEDS}",
        f1(med(times)) if times else "-",
    ]


def main() -> None:
    """Run both kill rates across the collapse modes and print."""
    for kr in KILLS:
        rows = []
        for mode in MODES:
            params = Params(kill_bonus=0.0, kill_base=kr, press_collapse=mode)
            row = [f"{kr:.0%} + {mode}"]
            for a, d in CROSS:
                row.append(cross_cell(a, d, params))
            row.append(mirror_cell("light_pawn", params))
            row.append(mirror_cell("heavy_pawn", params))
            row.append(gang_cell(2, params))
            row.append(gang_cell(3, params))
            rows.append(row)
        print(f"## Kill flat {kr:.0%}: median end seconds (rout split), nominal-80 cohorts\n")
        print(md_table(
            ["mode", "rook/lp", "rook/hp", "queen/lp", "hp/lp", "lrook/lp", "hknight/lp", "hp/lbish", "mirror lp", "mirror hp", "gang2", "gang3"],
            rows,
        ))
        print()
    mrows = []
    for kr in KILLS:
        for mode in MODES:
            mrows.append(merge_rows(kr, mode))
    print("## Merge value: 32 merged (nom 80, cap 52 linear) vs 16+16 fragments (caps 36)\n")
    print(md_table(["option", "merged wins", "fight time"], mrows))
    print("\nReads: rout split b/a on cross cells; the merge rows show whether")
    print("re-organizing remnants into one nominal unit fights better than fragments.")


if __name__ == "__main__":
    main()
