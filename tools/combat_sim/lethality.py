"""combat_sim.lethality — where each bullet K places the bishop in the roster.

Cone shot selection at five kill rates against every roster unit's
per-man melee output at both flat-kill rates; the placement table for
the battery-versus-line trade.
"""

from __future__ import annotations

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from cone import run_case
from model import LADDER, Params, p_hit, p_kill
from report import f1, f2, md_table

BATTERY = 80
KILLS = (0.15, 0.20, 0.25, 0.30, 0.35)
FLAT = (0.03, 0.05)
TARGET = "light_pawn"


def melee_line(attacker: str, kr: float, defender: str = TARGET) -> float:
    """Per-man melee kills per minute of a unit into a cohesion-1 target."""
    p = Params(kill_bonus=0.0, kill_base=kr)
    a = LADDER[attacker]
    d = LADDER[defender]
    da = d.defense + (100.0 if d.kind != "cav" else 0.0)
    margin = float(a.attack) - da
    return 60.0 * p_hit(margin, p) * p_kill(margin, p)


def roster_table() -> str:
    """Per-man melee kills/min for the whole roster at both kill rates."""
    rows = []
    for name in LADDER:
        rows.append([name, f2(melee_line(name, 0.03)), f2(melee_line(name, 0.05))])
    return md_table(["unit (vs cohesion-1 light pawn)", "kills/min @ 3%", "kills/min @ 5%"], rows)


def bishop_rows() -> list[str]:
    """The battery at each K: per-man output and the placement verdict."""
    rows = []
    for k in KILLS:
        r = run_case(d=120.0, theta=4.0, k=k, seed=90)
        end_s = r["broke_at"] if r["broke_at"] is not None else 200.0
        per_min = r["e_kills"] / (end_s / 60.0) / BATTERY
        per_shot = r["p_enemy"] * k
        rows.append([
            f"K={k:.0%}",
            f2(per_shot * 3.0),
            f1(r["e_kills"]),
            f1(end_s),
            f2(per_min),
        ])
    return rows


def main() -> None:
    """Print the roster melee table and the bishop's placement at each K."""
    print("## Roster per-man melee output (vs a cohesion-1 light pawn)\n")
    print(roster_table())
    print("\n## Bishop battery at each K (80 barrels, cone selection, cost 10)\n")
    print(md_table(
        ["K", "kills/min/barrel (analytic)", "kills per engagement", "engagement s", "kills/min/barrel (measured)"],
        bishop_rows(),
    ))
    print("\nPlacement: compare the bishop's kills/min/barrel column against the")
    print("roster's per-man column — reach and safety are the trade, not raw lethality.")


if __name__ == "__main__":
    main()