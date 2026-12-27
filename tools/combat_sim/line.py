"""combat_sim.line — width versus depth at equal manpower.

Shapes fight at the same headcount: the wide cohort fields more men at
the front (envelopment by numbers), the deep cohort benches reserves
that restore while the front fights. The sweep finds which the system
favors and where depth stops paying.
"""

from __future__ import annotations

import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from model import LADDER, Cohort, FightResult, Params, run_fight
from report import f1, md_table, med

SEEDS = 30
TYPE = "heavy_pawn"
MAX_T = 2400.0
SHAPES = [(40, 1), (20, 2), (10, 4), (8, 5)]
PAIRS = [((40, 1), (20, 2)), ((40, 1), (10, 4)), ((40, 1), (8, 5)), ((20, 2), (10, 4)), ((20, 2), (8, 5)), ((10, 4), (8, 5))]
ETAS = (1.0,)
METER_MODES = [("meter on (D2)", None), ("meter off", 1e9)]
SEEDS = 30
TYPE = "heavy_pawn"
MAX_T = 2400.0


def eff_front(w_self: int, w_opp: int, total_self: int, eta_e: float) -> int:
    """Front men fighting: head-on files plus wrap-engaged extras in full.

    Ruled: envelopment keeps its cohesion — it is an intentional
    movement, and the physical cohesion test (optimal neighbour
    distance, nothing in between) still passes on the wrapped files.
    So the wrapped extras fight at full effectiveness and eta_e is 1.0.
    """
    excess = max(0, w_opp - w_self)
    extras = min(excess, total_self - w_self)
    return round(w_self + extras * eta_e)


def fight_shape(wa: int, da: int, wb: int, db: int, eta_e: float, cap_base: float | None, s: int) -> FightResult:
    """One shape-vs-shape fight under a meter mode and an envelopment penalty."""
    rng = random.Random(9000 + s + 17 * (wa * 10 + da) + 31 * (wb * 10 + db) + int(100 * eta_e) + (7 if cap_base else 0))
    p = Params(press_cap_base=cap_base) if cap_base is not None else Params()
    fa = eff_front(wa, wb, wa * da, eta_e)
    fb = eff_front(wb, wa, wb * db, eta_e)
    ca = Cohort.muster(LADDER[TYPE], wa * da, team=0, front_size=fa, params=p)
    cb = Cohort.muster(LADDER[TYPE], wb * db, team=1, front_size=fb, params=p)
    return run_fight([ca, cb], rng, max_t=MAX_T)


def pair_row(sa: tuple[int, int], sb: tuple[int, int], eta_e: float, cap_base: float | None) -> list[str]:
    """One pair row: who wins, how long, and the survivors on both sides."""
    rs = [fight_shape(*sa, *sb, eta_e, cap_base, s) for s in range(SEEDS)]
    a_wins, grind = 0, 0
    durs, alive_a, alive_b = [], [], []
    for r in rs:
        ra, rb = r.per
        a_lost = ra.broke_t is not None or ra.annihilated_t is not None
        b_lost = rb.broke_t is not None or rb.annihilated_t is not None
        if b_lost and not a_lost:
            a_wins += 1
        elif not b_lost and not a_lost:
            grind += 1
        durs.append(r.duration)
        alive_a.append(ra.alive)
        alive_b.append(rb.alive)
    lab_a = f"{sa[0]}x{sa[1]}"
    lab_b = f"{sb[0]}x{sb[1]}"
    return [
        f"{lab_a} vs {lab_b}",
        f"{a_wins}/{SEEDS - grind}",
        f1(med(durs)),
        f1(med(alive_a)),
        f1(med(alive_b)),
        str(grind),
    ]


def main() -> None:
    """Run the shape sweep across eta_e and meter modes, and print."""
    for label, cap_base in METER_MODES:
        for eta_e in ETAS:
            rows = [pair_row(a, b, eta_e, cap_base) for a, b in PAIRS]
            print(f"## {label}, envelopment penalty eta_e={eta_e}: 40 men a side\n")
            print(md_table(
                ["shapes (w x d)", "a_wins/decided", "dur_med", "a_alive", "b_alive", "grinds"],
                rows,
            ))
            print()


if __name__ == "__main__":
    main()
