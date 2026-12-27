"""combat_sim.brakes — the pressure-brake matrix over a fixed scenario battery.

Six engagement shapes fight under each brake variant; the readout is the
median defender break time per scenario, judged against the feel targets:
3v1 in 15-30 s, 2v1 in 20-40 s, mirrors 90-240 s, cross-tier 30-90 s.

Brakes: cap overrides, reduced gain, per-second gain limiters, vent per
own hit, constant boil in contact, headcount scaling, attack interval.
"""

from __future__ import annotations

import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from model import LADDER, Cohort, Params, run_fight
from report import f1, md_table, med

MEN = 30
SEEDS = 12
MAX_T = 1200.0

SCENARIOS = [
    ("mirror_lp", [("light_pawn", 0)], [("light_pawn", 1)]),
    ("mirror_hp", [("heavy_pawn", 0)], [("heavy_pawn", 1)]),
    ("gang2", [("light_pawn", 0), ("light_pawn", 0)], [("light_pawn", 1)]),
    ("gang3", [("light_pawn", 0), ("light_pawn", 0), ("light_pawn", 0)], [("light_pawn", 1)]),
    ("quality", [("light_pawn", 0), ("light_pawn", 0)], [("heavy_pawn", 1)]),
    ("cross", [("heavy_rook", 0)], [("light_pawn", 1)]),
]

VARIANTS = [
    ("A baseline", lambda: Params()),
    ("B1 cap 200", lambda: Params(press_cap_base=200.0)),
    ("B2 cap 300", lambda: Params(press_cap_base=300.0)),
    ("C gain 0.5", lambda: Params(press_gain=0.5)),
    ("D1 maxgain 2/s", lambda: Params(press_gain_max_s=2.0)),
    ("D2 maxgain 3/s", lambda: Params(press_gain_max_s=3.0)),
    ("D3 maxgain 5/s", lambda: Params(press_gain_max_s=5.0)),
    ("E1 vent 1.25", lambda: Params(press_vent=1.25)),
    ("E2 vent 1.5", lambda: Params(press_vent=1.5)),
    ("E3 vent 2.0", lambda: Params(press_vent=2.0)),
    ("F1 boil 0.25", lambda: Params(press_boil_contact=0.25)),
    ("F2 boil 0.5", lambda: Params(press_boil_contact=0.5)),
    ("F3 boil 1.0", lambda: Params(press_boil_contact=1.0)),
    ("G scale men", lambda: Params(press_cap_scale=True)),
    ("H1 interval 1.5", lambda: Params(attack_interval=1.5)),
    ("H2 interval 2.0", lambda: Params(attack_interval=2.0)),
    ("X1 D2+F2", lambda: Params(press_gain_max_s=3.0, press_boil_contact=0.5)),
    ("X2 B1+E1", lambda: Params(press_cap_base=200.0, press_vent=1.25)),
    ("X3 D3+F1", lambda: Params(press_gain_max_s=5.0, press_boil_contact=0.25)),
    ("X4 H1+D2", lambda: Params(attack_interval=1.5, press_gain_max_s=3.0)),
]

def run_scenario(defs: list[tuple[str, int]], atts: list[tuple[str, int]], params: Params, seed: int) -> tuple[float, bool]:
    """One scenario fight; returns (duration, defender_broke_or_died)."""
    rng = random.Random(seed)
    cohorts = [
        Cohort.muster(LADDER[n], MEN, team=t, params=params)
        for n, t in atts
    ]
    cohorts += [
        Cohort.muster(LADDER[n], MEN, team=t, params=params)
        for n, t in defs
    ]
    r = run_fight(cohorts, rng, max_t=MAX_T)
    rd = r.per[-1]
    lost = rd.broke_t is not None or rd.annihilated_t is not None
    return r.duration, lost


def variant_row(label: str, factory) -> list[str]:
    """One variant: median defender break time per scenario, with decided share."""
    params = factory()
    row = [label]
    for i, (name, atts, defs) in enumerate(SCENARIOS):
        break_ts = []
        for s in range(SEEDS):
            dur, lost = run_scenario(defs, atts, params, 40000 + i * 97 + s)
            if lost:
                break_ts.append(dur)
        txt = f1(med(break_ts)) if break_ts else "-"
        row.append(f"{txt} ({len(break_ts)}/{SEEDS})")
    return row


def main() -> None:
    """Run every variant over the battery and print the matrix."""
    rows = [variant_row(label, factory) for label, factory in VARIANTS]
    print("## Pressure brakes: defender median break time (decided/total)\n")
    print(md_table(
        ["variant"] + [name for name, _, _ in SCENARIOS],
        rows,
    ))
    print("\nTargets: gang3 15-30 s, gang2 20-40 s, quality 30-60 s, mirrors 90-240 s,")
    print("cross 30-90 s. '-' = defender never broke within the cap.")


if __name__ == "__main__":
    main()

