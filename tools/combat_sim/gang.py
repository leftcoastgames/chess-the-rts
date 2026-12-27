"""combat_sim.gang — multi-cohort engagements: 2v1, 3v1 and vet-vs-numbers.

The defender's meter climbs from every attacker's hits while venting
only through its own — the "losing a fight you're outnumbered in" timer,
measured against the same matchup fought 1v1.
"""

from __future__ import annotations

import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from model import LADDER, Cohort, FightResult, run_fight
from report import f1, md_table, med

MEN = 30
SEEDS = 30
MAX_T = 1200.0

SCENARIOS = [
    ("light_pawn", ["light_pawn"]),
    ("light_pawn", ["light_pawn", "light_pawn"]),
    ("light_pawn", ["light_pawn", "light_pawn", "light_pawn"]),
    ("heavy_pawn", ["heavy_pawn"]),
    ("heavy_pawn", ["light_pawn", "light_pawn"]),
    ("heavy_pawn", ["light_pawn", "light_pawn", "light_pawn"]),
    ("heavy_knight", ["light_pawn", "light_pawn"]),
    ("heavy_rook", ["light_knight", "light_knight"]),
]


def fight(def_name: str, att_names: list[str], seeds: int, vet: int = 0) -> list[FightResult]:
    """Run one scenario across seeds and return the raw results."""
    out = []
    for s in range(seeds):
        rng = random.Random(7000 + s + 97 * len(att_names) + 13 * vet)
        cohorts = [Cohort.muster(LADDER[n], MEN, team=0, vet=vet) for n in att_names]
        cohorts.append(Cohort.muster(LADDER[def_name], MEN, team=1, vet=vet))
        out.append(run_fight(cohorts, rng, max_t=MAX_T))
    return out


def scenario_row(def_name: str, att_names: list[str], vet: int = 0) -> list[str]:
    """Summarize one scenario: defender fate, duration, and attacker cost."""
    label = f"{def_name}{' (vet3)' if vet else ''} vs {'+'.join(att_names)}"
    rs = fight(def_name, att_names, SEEDS, vet)
    base = med([r.duration for r in fight(def_name, [att_names[0]], SEEDS)]) if len(att_names) > 1 else None
    durs, alive_sum = [], []
    def_fate: dict[str, int] = {}
    for r in rs:
        durs.append(r.duration)
        rd = r.per[-1]
        if rd.broke_t is not None:
            def_fate["broke"] = def_fate.get("broke", 0) + 1
        elif rd.annihilated_t is not None:
            def_fate["died"] = def_fate.get("died", 0) + 1
        else:
            def_fate["held"] = def_fate.get("held", 0) + 1
        alive_sum.append(sum(c.alive for c in r.per[:-1]))
    base_txt = f1(base) if base else "-"
    return [
        label,
        f"{def_fate.get('broke', 0)}b/{def_fate.get('died', 0)}d/{def_fate.get('held', 0)}h",
        f1(med(durs)),
        base_txt,
        f1(med(alive_sum)),
        str(sum(len(a) for a in att_names) * MEN),
    ]


def main() -> None:
    """Run every gang scenario and print the table."""
    rows = [scenario_row(d, a) for d, a in SCENARIOS]
    rows.append(scenario_row("heavy_pawn", ["light_pawn", "light_pawn"], vet=3))
    print("## Gang fights: 2v1 / 3v1 / vet-vs-numbers\n")
    print(md_table(
        ["scenario", "defender fate b/d/h", "dur_med", "1v1 baseline", "attackers alive", "attackers fielded"],
        rows,
    ))
    print("\nfate: broke = pressure break, died = annihilated, held = timeout.")


if __name__ == "__main__":
    main()
