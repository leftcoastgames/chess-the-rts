"""combat_sim.cone — the bishop volley as ray-cast geometry.

The front rank fires: one ray per front-rank bishop, aimed at the target
block's centre with angular noise, walking until it strikes a man (any
man — the battery's own ranks never block their own volley) or reaches
max range. What a ray touches dies at the flat kill rate; bullets don't
care. Volleys every 5 s (four ranks rotating on 20 s reloads), a battery
budget of 20 volleys (five shots per barrel at the ruled cost of 20
fatigue per shot).

The sweep checks the four hypotheses: dense blocks eat more shots, a
friendly screen eats the ally risk, high ground clears the screen, and
miss rates grow with range.
"""

from __future__ import annotations

import math
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from report import f1, f2, md_table, med

FRONT = 20
RANKS = 4
PITCH_B = 17.0
BODY_R_PAWN = 5.46
VOLLEY_S = 5.0
SHOT_COST = 10.0
VOLLEYS = int(100.0 / SHOT_COST) * RANKS
MAX_RANGE = 185.0
THETA_DEG = 4.0
KILL = 0.25
PRESS_CAP_VOLLEY = 15.0
PRESS_CAP = 100.0
FACING = math.pi / 2.0


def block(n_files: int, n_ranks: int, pitch: float, cx: float, cy: float, rng: random.Random) -> list[list[float]]:
    """A standing block: rows of [x, y, radius, alive] men, jittered off the grid."""
    men = []
    for row in range(n_ranks):
        for col in range(n_files):
            jx = rng.uniform(-pitch / 4.0, pitch / 4.0)
            jy = rng.uniform(-pitch / 4.0, pitch / 4.0)
            men.append([cx + (col - (n_files - 1) / 2.0) * pitch + jx, cy + row * pitch + jy, BODY_R_PAWN, 1.0])
    return men


def ray_nearest(ox: float, oy: float, ang: float, groups: list[tuple[list, int]], max_range: float) -> tuple[int, int] | None:
    """Nearest living man any group puts on this ray within max_range."""
    dx, dy = math.cos(ang), math.sin(ang)
    best_t = None
    best = None
    for gi, men in groups:
        for i, man in enumerate(men):
            if man[3] <= 0.0:
                continue
            fx, fy = man[0] - ox, man[1] - oy
            proj = fx * dx + fy * dy
            if proj <= 0.0:
                continue
            perp2 = fx * fx + fy * fy - proj * proj
            rr = man[2]
            if perp2 > rr * rr:
                continue
            t = proj - math.sqrt(max(0.0, rr * rr - perp2))
            if 0.0 < t <= max_range and (best_t is None or t < best_t):
                best_t = t
                best = (gi, i)
    return best


def run_case(
    d: float,
    theta: float,
    k: float = KILL,
    pitch: float = 14.0,
    screen_mode: str | None = None,
    seed: int = 0,
) -> dict:
    """One battery engagement: 20 volleys of front-rank rays at a 40-man block."""
    rng = random.Random(3000 + seed + int(d) + int(theta * 10) + int(100 * k) + int(pitch))
    battery_x = [(i - (FRONT - 1) / 2.0) * PITCH_B for i in range(FRONT)]
    target = block(20, 2, pitch, 0.0, d, rng)
    screen = block(20, 2, 14.0, 0.0, d / 2.0, rng) if screen_mode else None
    theta_rad = math.radians(theta)
    shots = e_hits = a_hits = misses = e_kills = a_kills = 0
    target_press = 0.0
    screen_press = 0.0
    broke_at = None
    fired = 0
    vk_trace: list[int] = []
    for v in range(VOLLEYS):
        fired = v + 1
        budget = PRESS_CAP_VOLLEY
        ek0 = e_kills
        for bx0 in battery_x:
            ang = FACING + rng.gauss(0.0, theta_rad)
            groups: list[tuple[list, int]] = [(0, target)]
            if screen is not None and screen_mode != "high":
                groups.append((1, screen))
            hit = ray_nearest(bx0, 0.0, ang, groups, MAX_RANGE)
            shots += 1
            if hit is None:
                misses += 1
                continue
            gi, mi = hit
            if gi == 0:
                e_hits += 1
                man = target[mi]
                man[3] = 0.0 if rng.random() < k else man[3]
                if man[3] <= 0.0:
                    e_kills += 1
                applied = min(1.0, budget)
                budget -= applied
                target_press = min(PRESS_CAP, target_press + applied)
            else:
                a_hits += 1
                man = screen[mi]
                man[3] = 0.0 if rng.random() < k else man[3]
                if man[3] <= 0.0:
                    a_kills += 1
                screen_press = min(PRESS_CAP, screen_press + 1.0)
        vk_trace.append(e_kills - ek0)
        if target_press >= PRESS_CAP:
            broke_at = (v + 1) * VOLLEY_S
            break
        if not any(m[3] > 0.0 for m in target):
            broke_at = (v + 1) * VOLLEY_S
            break
    alive = sum(1 for m in target if m[3] > 0.0)
    denom = max(1, shots)
    return {
        "p_enemy": e_hits / denom,
        "p_ally": a_hits / denom,
        "p_miss": misses / denom,
        "kills_volley": e_kills / max(1, fired),
        "e_kills": e_kills,
        "a_kills": a_kills,
        "volley_kills": vk_trace,
        "volleys_fired": fired,
        "broke_at": broke_at,
        "alive": alive,
    }


SEEDS = 10


def case_row(label: str, **kw) -> list[str]:
    """One scenario row averaged over seeds: hit fractions, kills, break time."""
    base = kw.pop("seed", 0)
    rows = [run_case(seed=base + 100 * s, **kw) for s in range(SEEDS)]
    p_e = med([r["p_enemy"] for r in rows])
    p_a = med([r["p_ally"] for r in rows])
    p_m = med([r["p_miss"] for r in rows])
    brk = med([r["broke_at"] for r in rows if r["broke_at"] is not None])
    return [
        label,
        f"{p_e:.0%}",
        f"{p_a:.0%}",
        f"{p_m:.0%}",
        f1(med([float(r["e_kills"]) for r in rows])),
        f1(med([float(r["a_kills"]) for r in rows])),
        f1(brk) if brk else "-",
        str(med([r["alive"] for r in rows])),
    ]


HEADERS = ["scenario", "P(enemy)", "P(ally)", "P(miss)", "enemy kills", "ally kills", "broke at", "alive"]


def main() -> None:
    """Run the hypothesis sweeps and print the tables."""
    print("## Density: 40-man blocks at three pitches (d 120, theta 4deg, K 25%)\n")
    rows = [case_row(f"pitch {p}", d=120.0, theta=4.0, pitch=p, seed=10 + i) for i, p in enumerate((10.0, 14.0, 21.0))]
    print(md_table(HEADERS, rows))
    print("\n## Ally screen at half range (d 120, theta 4deg, K 25%)\n")
    rows = [
        case_row("no screen", d=120.0, theta=4.0, seed=20),
        case_row("screen, level ground", d=120.0, theta=4.0, screen_mode="level", seed=21),
        case_row("screen, high ground", d=120.0, theta=4.0, screen_mode="high", seed=22),
    ]
    print(md_table(HEADERS, rows))
    print("\n## Range sweep (theta 4deg, K 25%, max range 185)\n")
    rows = [case_row(f"d {int(dd)}", d=dd, theta=4.0, seed=30 + i) for i, dd in enumerate((60.0, 120.0, 170.0))]
    print(md_table(HEADERS, rows))
    print("\n## Angular spread (d 120, K 25%)\n")
    rows = [case_row(f"theta {t}deg", d=120.0, theta=t, seed=40 + i) for i, t in enumerate((2.0, 4.0, 8.0))]
    print(md_table(HEADERS, rows))
    print("\n## Flat kill rate (d 120, theta 4deg)\n")
    rows = [case_row(f"K {int(kk * 100)}%", d=120.0, theta=4.0, k=kk, seed=50 + i) for i, kk in enumerate((0.20, 0.25, 0.30))]
    print(md_table(HEADERS, rows))
    print(f"\nBattery: 20 front-rank rays per {VOLLEY_S:.0f} s volley, {VOLLEYS} volleys ({int(100.0 / SHOT_COST)} shots")
    print(f"per barrel at cost {SHOT_COST:.0f}). A volley's pressure gain is capped at 15 (D2).")


if __name__ == "__main__":
    main()
