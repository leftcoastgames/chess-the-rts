"""combat_sim.fatigue — the stamina clock in practice versus in theory.

Questions: does a mirror grind actually run ~139 s to empty; does the
maniple rotation engine keep DPS up; does "rest 1 → fight 2" hold; and
how decisive is catching a spent cohort (the ambush).
"""

from __future__ import annotations

import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from model import LADDER, Cohort, Params, run_fight
from report import f1, f2, md_table, med

MEN = 40
SEEDS = 20
TYPE = "heavy_pawn"


def kill_curve(rs: list, bin_s: float) -> list[float]:
    """Kills per second per bin, averaged over runs (side 0's output)."""
    n_bins = len(rs[0].kill_bins[f"{TYPE}@0"])
    per_bin = [0.0] * n_bins
    for r in rs:
        bins = r.kill_bins[f"{TYPE}@0"]
        for i, v in enumerate(bins):
            per_bin[i] += v
    return [v / (bin_s * len(rs)) for v in per_bin]


def scenario_grind() -> list[str]:
    """A: mirror grind to annihilation — the 139 s prediction in practice."""
    rs = []
    for s in range(SEEDS):
        rng = random.Random(1000 + s)
        ca = Cohort.muster(LADDER[TYPE], MEN, team=0)
        cb = Cohort.muster(LADDER[TYPE], MEN, team=1)
        rs.append(run_fight([ca, cb], rng, max_t=2400.0, bin_s=20.0, stop_on_break=False))
    durs = [r.duration for r in rs]
    curve = kill_curve(rs, 20.0)
    row = ["A: grind to annihilation", f1(med(durs))]
    row += [f2(v) for v in curve[:12]]
    return row


def scenario_rotation(front: int, label: str) -> list[str]:
    """B: mirror grind with a bench — the rotation engine versus none."""
    rs = []
    for s in range(SEEDS):
        rng = random.Random(2000 + s + front)
        ca = Cohort.muster(LADDER[TYPE], MEN, team=0, front_size=front)
        cb = Cohort.muster(LADDER[TYPE], MEN, team=1, front_size=front)
        rs.append(run_fight([ca, cb], rng, max_t=2400.0, bin_s=20.0, stop_on_break=False))
    durs = [r.duration for r in rs]
    curve = kill_curve(rs, 20.0)
    row = [f"B: {label}", f1(med(durs))]
    row += [f2(v) for v in curve[:12]]
    return row


def scenario_rest_cycle(fight_s: float) -> list[str]:
    """C: fight, disengage, restore — does rest 1 fight 2 hold."""
    full_fats, full_press = [], []
    for s in range(SEEDS):
        rng = random.Random(3000 + s)
        ca = Cohort.muster(LADDER[TYPE], MEN, team=0)
        cb = Cohort.muster(LADDER[TYPE], MEN, team=1)
        r = run_fight([ca, cb], rng, max_t=fight_s, stop_on_break=False)
        for co in (ca, cb):
            men = co.living()
            if not men:
                continue
            cap = men[0].capacity
            t_fat = max((cap - m.fatigue) / Params().rest_rate for m in men)
            full_fats.append(t_fat)
            full_press.append(co.pressure / Params().press_boil)
    row = [
        f"C: {fight_s:.0f}s fight then rest",
        f1(fight_s),
        f1(med(full_fats)),
        f1(med(full_press)),
        f1(fight_s + med(full_fats)),
    ]
    return row


def scenario_ambush() -> list[str]:
    """D: fresh cohort catches a spent one — the exchange ratio."""
    fresh_wins, durs, ka, kd = 0, [], [], []
    for s in range(SEEDS):
        rng = random.Random(4000 + s)
        ca = Cohort.muster(LADDER[TYPE], MEN, team=0)
        cb = Cohort.muster(LADDER[TYPE], MEN, team=1, spent=True)
        r = run_fight([ca, cb], rng, max_t=2400.0)
        rf, rsp = r.per
        if rsp.broke_t is not None or rsp.annihilated_t is not None:
            fresh_wins += 1
        durs.append(r.duration)
        ka.append(float(rf.kills))
        kd.append(float(rsp.kills))
    row = [
        "D: fresh vs spent (ambush)",
        f"{fresh_wins}/{SEEDS}",
        f1(med(durs)),
        f1(med(ka)),
        f1(med(kd)),
    ]
    return row


def main() -> None:
    """Run every fatigue scenario and print the tables."""
    print("## Fatigue in practice\n")
    curve_head = ["kills/s by 20s bin"] + [f"t={20 * i}-{20 * i + 20}" for i in range(12)]
    rows = [scenario_grind(), scenario_rotation(MEN, "no bench (all fight)")]
    rows.append(scenario_rotation(MEN // 2, "2 ranks (rotation)"))
    rows.append(scenario_rotation(MEN // 4, "4 ranks (deep rotation)"))
    print(md_table(["scenario", "dur_med"] + curve_head, rows))
    print("\nTheory: 40 men drain to empty at C·ln2 ≈ 69 s (cost 2/attack); DPS halves as fatigue falls.")
    rc = [scenario_rest_cycle(60.0), scenario_rest_cycle(120.0), scenario_rest_cycle(139.0)]
    print("\n## Rest cycle: fight, then withdraw and recover\n")
    print(md_table(
        ["scenario", "fight", "rest to full fat", "boil pressure clear", "cycle total"],
        rc,
    ))
    print("\nTheory: full fatigue restore ≈ 33 s stationary (rest 3/s); pressure boils")
    print("in 100 s out of contact even while marching.")
    amb = [scenario_ambush()]
    print("\n## Ambush: fresh catches spent\n")
    print(md_table(["scenario", "fresh wins", "dur_med", "kills_fresh", "kills_spent"], amb))


if __name__ == "__main__":
    main()

