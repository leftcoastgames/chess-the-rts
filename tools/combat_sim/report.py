"""combat_sim.report — shared markdown table and percentile helpers.

Runners print markdown built here so sweep output pastes straight into
docs and chat.

Aggregations are seed-fair: p10 / median / p90 over fixed seeds.
"""

from __future__ import annotations

from typing import Iterable, Sequence


def pctiles(xs: Iterable[float]) -> tuple[float, float, float]:
    """Return (p10, median, p90) of a sample."""
    vs = sorted(xs)
    if not vs:
        return (0.0, 0.0, 0.0)

    def q(p: float) -> float:
        """The nearest-rank percentile of the sorted sample."""
        i = min(len(vs) - 1, max(0, round(p * (len(vs) - 1))))
        return vs[i]

    return q(0.10), q(0.50), q(0.90)


def med(xs: Iterable[float]) -> float:
    """The median of a sample."""
    return pctiles(xs)[1]


def md_table(headers: Sequence[str], rows: Sequence[Sequence[str]]) -> str:
    """Format aligned markdown for the given headers and string rows."""
    widths = [len(h) for h in headers]
    for row in rows:
        for i, cell in enumerate(row):
            widths[i] = max(widths[i], len(cell))
    out = ["| " + " | ".join(h.ljust(widths[i]) for i, h in enumerate(headers)) + " |"]
    out.append("|" + "|".join("-" * (w + 2) for w in widths) + "|")
    for row in rows:
        out.append("| " + " | ".join(c.ljust(widths[i]) for i, c in enumerate(row)) + " |")
    return "\n".join(out)


def f1(x: float) -> str:
    """One decimal place, as a table cell."""
    return f"{x:.1f}"


def f2(x: float) -> str:
    """Two decimal places, as a table cell."""
    return f"{x:.2f}"
