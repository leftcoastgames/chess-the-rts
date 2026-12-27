"""combat_sim.endurance — how long each engagement keeps men fresh.

Fatigue restores only while the whole cohort is out of contact, so an
engagement is a pure pool drain: the front spends, the bench freezes,
and rotation only spreads the spend. Five engagements, one clock: the
fresh window (fighting men above half capacity) and time to spent.
"""

from __future__ import annotations

import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from charge import charge_fight
from cone import run_case, VOLLEY_S
from model import LADDER, Cohort, Params, resolve_attack, run_fight
from report import f1, md_table, med

MEN = 80
FRONT = 20
SEEDS = 6
FRESH_FRAC = 0.5
MAX_T = 600.0
VOLLEYS_BUDGET = 40


def front_mean_fatigue(co: Cohort, front: int) -> float:
    """Mean fatigue of the living front-rank men, as a fraction of capacity."""
    men = [m for m in co.men[:front] if m.alive]
    if not men:
        return 0.0
    return sum(m.fatigue / m.capacity for m in men) / len(men)


def melee_row(label: str, front: int | None, kr: float) -> list[str]:
    """A mirror grind sampled at 20 s steps: fresh window and empty time."""
    steps = list(range(20, int(MAX_T) + 1, 20))
    fresh = None
    empty = None
    samples = {}
    for t in steps:
        fracs, alive = [], 0
        for s in range(SEEDS):
            rng = random.Random(20000 + s + int(kr * 100))
            p = Params(kill_bonus=0.0, kill_base=kr)
            ca = Cohort.muster(LADDER["heavy_pawn"], MEN, team=0, front_size=front, params=p)
            cb = Cohort.muster(LADDER["heavy_pawn"], MEN, team=1, front_size=front, params=p)
            r = run_fight([ca, cb], rng, max_t=float(t), stop_on_break=False)
            fracs.append(front_mean_fatigue(ca, front or MEN))
            alive += r.per[0].alive
        frac = sum(fracs) / len(fracs)
        samples[t] = (frac, alive / SEEDS)
        if fresh is None and frac < FRESH_FRAC:
            fresh = t
        if empty is None and alive == 0:
            empty = t
    return [label, f1(float(fresh)) if fresh is not None else "-", f1(float(empty)) if empty is not None else "-", f1(samples[60][0]), f1(samples[180][0]), f1(samples[360][0])]


def cav_row(cav_name: str, foot_name: str) -> list[str]:
    """Cav vs foot: the pass clock under the ruled cost of 10 per blow."""
    rs = [charge_fight(cav_name, foot_name, 1.0, 260.0, 0.3, s) for s in range(SEEDS)]
    passes = med([float(r["passes"]) for r in rs])
    cyc = med([r["cycle"] for r in rs])
    spent = med([float(r["spent_pass"]) for r in rs if r["spent_pass"] is not None]) if any(r["spent_pass"] is not None for r in rs) else None
    brk = med([r["foot_broke_t"] for r in rs if r["foot_broke_t"] is not None]) if any(r["foot_broke_t"] is not None for r in rs) else None
    return [
        f"{cav_name} vs {foot_name}",
        f1(passes * cyc * 0.5) if passes else "-",
        f1(passes * cyc) if passes else "-",
        f1(passes * cyc * 0.5) if passes else "-",
        f"{spent:.0f}" if spent is not None else "-",
        f1(brk) if brk else "-",
    ]


def cav_cav_row() -> list[str]:
    """Cav vs cav: mutual passes, both paying, neither resting."""
    p = Params()
    spent_t = []
    kills_a, kills_b = [], []
    for s in range(SEEDS):
        rng = random.Random(77000 + s)
        ca = Cohort.muster(LADDER["heavy_knight"], 30, team=0, params=p)
        cb = Cohort.muster(LADDER["heavy_knight"], 30, team=1, params=p)
        cycle = 6.9
        t = 0.0
        for _ in range(40):
            ra = [m for m in ca.living() if m.fatigue >= p.charge_fatigue]
            rb = [m for m in cb.living() if m.fatigue >= p.charge_fatigue]
            if not ra or not rb:
                break
            for m in ra + rb:
                m.blows = 0
            rng.shuffle(ra)
            rng.shuffle(rb)
            for m in ra:
                resolve_attack(ca, m, cb, rng, t, cost=p.charge_fatigue)
            for m in rb:
                resolve_attack(cb, m, ca, rng, t, cost=p.charge_fatigue)
            t += cycle
        spent_t.append(t)
        kills_a.append(float(30 - len(cb.living())))
        kills_b.append(float(30 - len(ca.living())))
    fresh = med(spent_t) * 0.5 if spent_t else 0.0
    return [
        "heavy knights vs heavy knights",
        f1(fresh),
        f1(med(spent_t)),
        f"{med(spent_t):.0f} passes",
        f1(med(kills_a)) + " / " + f1(med(kills_b)),
        "mutual exhaustion",
    ]


def battery_row() -> list[str]:
    """Bishop battery: the ten-shot barrel budget and what it lands."""
    r = run_case(d=120.0, theta=4.0, seed=77)
    fresh_s = (VOLLEYS_BUDGET * VOLLEY_S) * 0.5
    fired = r["volleys_fired"]
    spent_s = min(fired, VOLLEYS_BUDGET) * VOLLEY_S
    return [
        "battery (80 heavy bishops)",
        f1(fresh_s),
        f1(spent_s),
        f"{fired}/{VOLLEYS_BUDGET} volleys",
        f"{r['e_kills']:.0f} kills to break",
        "reloads stretch as barrels slow",
    ]


def main() -> None:
    """Run every engagement's fatigue clock and print the comparison."""
    rows = [
        melee_row("melee, 4-rank rotation (80)", FRONT, 0.05),
        melee_row("melee, no bench (all 80)", None, 0.05),
        cav_row("heavy_knight", "heavy_pawn"),
        cav_row("heavy_knight", "light_pawn"),
        cav_cav_row(),
        battery_row(),
    ]
    print("## Fatigue clocks: fresh window and time to spent (cost 2 melee, 10 shots/charges)\n")
    print(md_table(
        ["engagement", "fresh window s", "spent/empty s", "notes 1", "notes 2", "notes 3"],
        rows,
    ))
    print("\nFatigue restores only while the whole cohort is out of contact:")
    print("a fight is a pure pool drain and depth only paces the burn.")


if __name__ == "__main__":
    main()

