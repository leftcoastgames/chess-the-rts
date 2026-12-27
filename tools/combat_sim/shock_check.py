"""combat_sim.shock_check — the momentum-exemption validation, one page.

Runs the charge battery and the mutual-pass carousel under the shock
exemption (momentum hits bypass the 3/s gain cap) and prints whether
solo breaking returns and how carousels end.
"""

from __future__ import annotations

import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from endurance import cav_cav_row
from report import md_table


def main() -> None:
    """Print the cav-vs-cav row under the exemption (charge.py carries the rest)."""
    print("## Cav vs cav under the shock exemption\n")
    print(md_table(
        ["engagement", "fresh window s", "spent/empty s", "notes 1", "notes 2", "notes 3"],
        [cav_cav_row()],
    ))


if __name__ == "__main__":
    main()