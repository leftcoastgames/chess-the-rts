from __future__ import annotations

import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from model import LADDER, Cohort, Params, resolve_attack, run_fight
from report import f1, f2, md_table, med

RIDERS = 30
FOOT = 40
SEEDS = 20
FOOT_RANKS = 2
KNIGHT_RANKS = 3
WALK = {"light_knight": 82.0, "heavy_knight": 88.0}
PITCH = {"light_knight": 20.0, "heavy_knight": 22.0}
FOOT_PITCH = {"light_pawn": 14.0, "heavy_pawn": 14.0, "heavy_rook": 15.0}
GALLOP = 1.35
RUNUP_FULL = 260.0
TERRAIN = {"plains": 1.0, "hill": 0.85, "forest": 0.6}
EXIT_S = 1.0
GAPS = (80.0, 130.0, 170.0, 260.0)


def geometry(cav_name: str, foot_name: str) -> tuple[float, float, float, float]:
    """Block depths and paces: (foot_depth, knight_depth, walk, gallop)."""
    foot_depth = FOOT_RANKS * FOOT_PITCH[foot_name]
    knight_depth = KNIGHT_RANKS * PITCH[cav_name]
    walk = WALK[cav_name]
    return foot_depth, knight_depth, walk, walk * GALLOP


def charge_fight(
    cav_name: str,
    foot_name: str,
    foot_coh: float,
    gap: float,
    phi: float,
    seed: int,
    params: Params | None = None,
    terrain: float = 1.0,
    max_passes: int = 60,
) -> dict:
    """One run-through engagement measured in pixels and seconds.

    Each cycle: the pass through the block, the exit overhead, the
    wheel-out to `gap` px at walk pace, and the charge-back at gallop;
    contact momentum is min(1, gap * terrain / 260). Rough ground
    shortens the effective run-up and stretches the cycle. Riders pay
    the charge-fatigue cost per blow and stop charging once spent.
    """
    rng = random.Random(5000 + seed + int(gap) + int(10 * foot_coh) + int(100 * terrain))
    p = params or Params()
    cav = Cohort.muster(LADDER[cav_name], RIDERS, team=0, params=p)
    foot = Cohort.muster(LADDER[foot_name], FOOT, team=1, coherence=foot_coh, params=p)
    foot_depth, knight_depth, walk0, gallop0 = geometry(cav_name, foot_name)
    walk, gallop = walk0 * terrain, gallop0 * terrain
    pass_t = (foot_depth + knight_depth) / gallop
    mom = min(1.0, gap * terrain / RUNUP_FULL)
    cycle = pass_t + EXIT_S + gap / walk + gap / gallop
    dt_out = cycle - pass_t
    kills = 0
    passes = 0
    spent_pass = None
    t = 0.0
    foot_broke_t = None
    for _ in range(max_passes):
        riders = [m for m in cav.living() if m.fatigue >= p.charge_fatigue]
        if not riders:
            spent_pass = passes
            break
        passes += 1
        for m in riders:
            m.blows = 0
        cav.mom_scale = mom
        rng.shuffle(riders)
        for m in riders:
            if not foot.living():
                break
            resolve_attack(cav, m, foot, rng, t, cost=p.charge_fatigue)
        if phi > 0.0:
            for fm in foot.living():
                if not cav.living():
                    break
                if rng.random() < phi:
                    resolve_attack(foot, fm, cav, rng, t)
        kills = FOOT - len(foot.living())
        if foot.pressure >= foot.press_cap and not foot.broken:
            foot.broken = True
            foot_broke_t = t
            break
        if not foot.living() or not cav.living():
            break
        for fm in foot.living():
            fm.fatigue = min(fm.capacity, fm.fatigue + p.rest_rate * dt_out)
        foot.pressure = max(0.0, foot.pressure - p.press_boil * dt_out)
        t += cycle
    return {
        "momentum": mom,
        "cycle": cycle,
        "passes": passes,
        "spent_pass": spent_pass,
        "kills": kills,
        "kills_per_pass": kills / max(1, passes),
        "foot_broke_t": foot_broke_t,
        "riders_alive": len(cav.living()),
        "rider_fatigue": med([m.fatigue for m in cav.living()]) if cav.living() else 0.0,
        "foot_alive": len(foot.living()),
    }


# PART2



def terrain_matrix() -> str:
    """Momentum, cycle and break time: ground x wheel-out room."""
    rows = []
    for terr_name, terr in TERRAIN.items():
        row = [terr_name]
        for gap in GAPS:
            rs = [charge_fight("heavy_knight", "heavy_pawn", 1.0, gap, 0.3, s, terrain=terr) for s in range(SEEDS)]
            mom = min(1.0, gap * terr / RUNUP_FULL)
            br = [r["foot_broke_t"] for r in rs if r["foot_broke_t"] is not None]
            cyc = med([r["cycle"] for r in rs])
            row.append(f"m{mom:.2f} c{f1(cyc)} brk {f1(med(br)) if br else '-'} ({len(br)}/{SEEDS})")
        rows.append(row)
    return md_table(["terrain", "gap 80", "gap 130", "gap 170", "gap 260"], rows)


def confined_targets() -> list[str]:
    """The confined-ground verdict: 130 px of wheel room on three grounds."""
    rows = []
    for terr_name, terr in TERRAIN.items():
        for foot_name, coh in (
            ("light_pawn", 1.0),
            ("heavy_pawn", 1.0),
            ("heavy_rook", 1.0),
            ("heavy_rook", 0.0),
        ):
            rs = [charge_fight("heavy_knight", foot_name, coh, 130.0, 0.3, s, terrain=terr) for s in range(SEEDS)]
            br = [r["foot_broke_t"] for r in rs if r["foot_broke_t"] is not None]
            rows.append([
                terr_name,
                f"{foot_name} coh={coh:.0f}",
                f2(med([r["momentum"] for r in rs])),
                f1(med([float(r["kills"]) for r in rs])),
                f1(med(br)) if br else "-",
                str(len(br)),
                f1(med([float(r["riders_alive"]) for r in rs])),
                f1(med([r["rider_fatigue"] for r in rs])),
            ])
    return rows


def target_sweep() -> list[str]:
    """Both knight tiers through every foot target at the full-momentum gap."""
    rows = []
    for cav_name in ("light_knight", "heavy_knight"):
        for foot_name, coh in (
            ("light_pawn", 1.0),
            ("heavy_pawn", 1.0),
            ("heavy_rook", 1.0),
            ("heavy_rook", 0.0),
        ):
            rs = [charge_fight(cav_name, foot_name, coh, 260.0, 0.3, s) for s in range(SEEDS)]
            br = [r["foot_broke_t"] for r in rs if r["foot_broke_t"] is not None]
            rows.append([
                cav_name,
                f"{foot_name} coh={coh:.0f}",
                f1(med([float(r["kills"]) for r in rs])),
                f2(med([r["kills_per_pass"] for r in rs])),
                f1(med([float(r["passes"]) for r in rs])),
                f1(med(br)) if br else "-",
                str(len(br)),
                f1(med([float(r["riders_alive"]) for r in rs])),
            ])
    return rows


def melee_reference() -> list[str]:
    """Control: the same cav forced to stand and grind (the old sin)."""
    rows = []
    for cav_name, foot_name in (
        ("light_knight", "heavy_pawn"),
        ("heavy_knight", "heavy_pawn"),
        ("heavy_knight", "heavy_rook"),
    ):
        rs = []
        for s in range(SEEDS):
            rng = random.Random(6000 + s)
            ca = Cohort.muster(LADDER[cav_name], RIDERS, team=0)
            cb = Cohort.muster(LADDER[foot_name], FOOT, team=1)
            rs.append(run_fight([ca, cb], rng, max_t=2400.0))
        ra = med([float(r.per[0].kills) for r in rs])
        rb = med([float(r.per[1].kills) for r in rs])
        rows.append([f"{cav_name} standing vs {foot_name}", f1(ra), f1(rb)])
    return rows


def main() -> None:
    """Run the charge sweeps and print the tables."""
    p = Params()
    print("## Ground x wheel-out room (heavy knight vs heavy pawns, coh 1)\n")
    print(terrain_matrix())
    print(f"\n## Confined ground: 130 px of wheel room, {int(100.0 / p.charge_fatigue)}-pass battery\n")
    print(md_table(
        ["terrain", "target", "momentum", "kills_med", "foot broke at", "of seeds", "riders alive", "rider fatigue"],
        confined_targets(),
    ))
    print(f"\n## Full room (260 px plains) at {int(100.0 / p.charge_fatigue)} passes per battery\n")
    print(md_table(
        ["riders", "target", "kills_med", "kills/pass", "passes used", "foot broke at", "of seeds", "riders alive"],
        target_sweep(),
    ))
    print("\nCharge budget: 100 fatigue / 10 per blow = ten passes per battery;")
    print("riders stop charging once spent.")
    print("\n## Control: cav standing and grinding (the old sin)\n")
    print(md_table(["matchup", "cav kills", "foot kills"], melee_reference()))


if __name__ == "__main__":
    main()

