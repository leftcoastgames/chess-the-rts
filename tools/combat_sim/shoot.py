"""combat_sim.shoot — the bishop battery: flat-K bullets at three per minute.

Sweeps the bullet kill chance K against every roster tier, fresh and
spent, in both pressure interpretations (per contact vs per kill), and
prints the melee reliability lines the bullets must thread.
"""

from __future__ import annotations

import heapq
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from model import LADDER, TIER_ORDER, Cohort, Params, p_hit, p_kill, refresh_pressure_clocks
from report import f1, f2, md_table, med

BATTERY = 80
TARGETS = 40
SEEDS = 20
MAX_T = 600.0
SHOT_COSTS = (4.0, 10.0, 20.0)
TARGET_TIERS = ("light_pawn", "light_knight", "heavy_pawn", "light_rook", "heavy_knight", "heavy_queen", "heavy_rook")


def bullet_odds(defense: float, p: Params) -> tuple[float, float]:
    """Per-shot P(hit) and P(kill|hit) for a bullet vs a raw defense stat."""
    margin = p.bullet_attack - max(1.0, defense)
    return p_hit(margin, p), p_kill(margin, p)


def battery_fight(
    target_name: str,
    shot_cost: float,
    seed: int,
    n_battery: int = BATTERY,
    spent: bool = False,
) -> dict:
    """One battery-vs-cohort engagement with equation-resolved bullets.

    A bullet is a flat-256 attack resolved through the standard curves
    against the target's raw defense; every hit presses, every hit rolls
    the kill curve, and each shot costs the battery's fatigue.
    """
    rng = random.Random(8000 + seed + TIER_ORDER.index(target_name) * 7 + int(shot_cost))
    p = Params(shot_fatigue=shot_cost)
    battery = Cohort.muster(LADDER["heavy_bishop"], n_battery, team=0, params=p)
    if spent:
        for m in battery.men:
            m.fatigue = 0.0
    target = Cohort.muster(LADDER[target_name], TARGETS, team=1, params=p)
    events: list[tuple[float, int]] = []
    for i, m in enumerate(battery.men):
        first = 0.0 if spent else rng.uniform(0.0, p.bishop_reload)
        m.next_attack = first
        events.append((first, i))
    heapq.heapify(events)
    kills = 0
    shots = 0
    end_t = MAX_T
    broke_t = None
    annihilated_t = None
    while events:
        t, i = heapq.heappop(events)
        if t > MAX_T:
            break
        man = battery.men[i]
        if not man.alive or not target.living():
            continue
        shots += 1
        man.fatigue = max(0.0, man.fatigue - p.shot_fatigue)
        dfm = rng.choice(target.living())
        d = float(target.utype.defense)
        if target.broken:
            d -= p.vulnerable_def
        margin = p.bullet_attack - max(1.0, d)
        if rng.random() < p_hit(margin, p):
            refresh_pressure_clocks(battery, t)
            refresh_pressure_clocks(target, t)
            gain = p.press_gain
            if p.press_gain_max_s is not None:
                gain = min(gain, target.press_budget)
                target.press_budget = max(0.0, target.press_budget - gain)
            target.pressure = min(target.press_cap, target.pressure + gain)
            battery.pressure = max(0.0, battery.pressure - p.press_vent)
            if rng.random() < p_kill(margin, p):
                dfm.alive = False
                kills += 1
        if target.pressure >= target.press_cap and not target.broken:
            target.broken = True
            broke_t = t
            end_t = t
            break
        if not target.living():
            annihilated_t = t
            end_t = t
            break
        nxt = t + p.bishop_reload / man.mult
        if nxt <= MAX_T:
            heapq.heappush(events, (nxt, i))
    minutes = end_t / 60.0
    return {
        "kills_min": kills / minutes if minutes > 0 else 0.0,
        "shots_min": shots / minutes if minutes > 0 else 0.0,
        "kills": kills,
        "broke_t": broke_t,
        "annihilated_t": annihilated_t,
        "target_alive": len(target.living()),
        "battery_fatigue": med([m.fatigue for m in battery.living()]),
    }


# PART2

def melee_lines() -> str:
    """The melee reliability lines (kills/s) the bullets must thread."""
    rows = []
    for a_name in ("light_pawn", "heavy_pawn", "heavy_rook"):
        a = LADDER[a_name]
        row = [a_name]
        for d_name in ("light_pawn", "heavy_pawn", "heavy_rook"):
            d = LADDER[d_name]
            m = float(a.attack) - float(d.defense)
            v = 100.0 * p_hit(m, Params()) * p_kill(m, Params())
            row.append(f2(v) + "%/s")
        rows.append(row)
    return md_table(["attacker \\ defender", "l_pawn D50", "h_pawn D100", "h_rook D200"], rows)


def bullet_table() -> str:
    """Per-tier bullet odds and battery output at the nominal 3 shots/min."""
    rows = []
    for name in TARGET_TIERS:
        t = LADDER[name]
        h, k = bullet_odds(float(t.defense), Params())
        per_bishop = 3.0 * h * k
        rows.append([
            name,
            str(t.defense),
            f"{h:.0%}",
            f"{k:.1%}",
            f"{h * k:.1%}",
            f2(per_bishop),
            f1(per_bishop * BATTERY),
        ])
    return md_table(
        ["target", "raw D", "P(hit)", "P(kill|hit)", "kill/shot", "kills/min/bishop", "kills/min x80"],
        rows,
    )


def tier_sweep(shot_cost: float) -> list[str]:
    """Battery vs every tier at one shot cost: breaks and annihilation."""
    rows = []
    for name in TARGET_TIERS:
        rs = [battery_fight(name, shot_cost, s) for s in range(SEEDS)]
        br = [r["broke_t"] for r in rs if r["broke_t"] is not None]
        an = [r["annihilated_t"] for r in rs if r["annihilated_t"] is not None]
        rows.append([
            name,
            f1(med([r["kills_min"] for r in rs])),
            f1(med([r["shots_min"] for r in rs])),
            f1(med(br)) if br else "-",
            f1(med(an)) if an else "-",
            str(med([r["target_alive"] for r in rs])),
        ])
    return rows


def cost_sweep() -> list[str]:
    """Shot-fatigue cost: volleys per barrel and what it does to output."""
    rows = []
    for cost in SHOT_COSTS:
        for name in ("light_pawn", "heavy_pawn"):
            rs = [battery_fight(name, cost, s) for s in range(SEEDS)]
            br = [r["broke_t"] for r in rs if r["broke_t"] is not None]
            an = [r["annihilated_t"] for r in rs if r["annihilated_t"] is not None]
            rows.append([
                f"cost {cost:.0f} vs {name}",
                f"{100.0 / cost:.0f}",
                f1(med([r["kills_min"] for r in rs])),
                f1(med(br)) if br else "-",
                f1(med(an)) if an else "-",
                str(med([r["target_alive"] for r in rs])),
                f1(med([r["battery_fatigue"] for r in rs])),
            ])
    return rows


def main() -> None:
    """Run the battery sweeps and print all tables."""
    print("## Bullets: flat-256 attack vs raw defense\n")
    print(bullet_table())
    print("\n" + melee_lines())
    print("\nBullet output is graded by DEFENSE tier only: the heavier the man,")
    print("the more resistant; formation state does not stop lead.")
    print("\n## Battery of 80 vs 40-man cohorts, shot cost 10 (10 volleys/barrel)\n")
    print(md_table(
        ["target", "kills/min", "shots/min", "broke at", "annihilated at", "alive"],
        tier_sweep(10.0),
    ))
    print("\n## Shot-fatigue cost sweep\n")
    print(md_table(
        ["scenario", "shots/barrel", "kills/min", "broke at", "annihilated at", "alive", "battery fatigue"],
        cost_sweep(),
    ))
    print("\nBattery fatigue: 100/cost shots per bishop, then the reload stretches")
    print("toward 40 s as the barrel slows (speed curve on the cycle).")


if __name__ == "__main__":
    main()
