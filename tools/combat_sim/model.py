"""combat_sim.model — the plan-03 v2 resolution core, headless and abstract.

Re-implements the ruled spec without geometry: cohorts of men trade
pairwise attacks at one per second while per-man fatigue and
per-formation pressure decide breaks.

Scenario runners layer frontage, pass geometry and batteries on top of
this module's primitives.
"""

from __future__ import annotations

import math
import random
from dataclasses import dataclass, field
from heapq import heappop, heappush

FOOT = "foot"
CAV = "cav"
BISHOP = "bishop"


@dataclass(frozen=True)
class UnitType:
    """One roster entry: attack, defense, and its maneuver kind."""

    name: str
    attack: int
    defense: int
    kind: str
    anti_cav: bool = False


LADDER: dict[str, UnitType] = {
    "light_pawn": UnitType("light_pawn", 50, 50, FOOT),
    "light_bishop": UnitType("light_bishop", 50, 50, BISHOP),
    "heavy_pawn": UnitType("heavy_pawn", 100, 100, FOOT),
    "light_knight": UnitType("light_knight", 100, 75, CAV),
    "light_king": UnitType("light_king", 100, 75, FOOT),
    "heavy_bishop": UnitType("heavy_bishop", 100, 100, BISHOP),
    "light_rook": UnitType("light_rook", 150, 125, FOOT, anti_cav=True),
    "light_queen": UnitType("light_queen", 150, 125, FOOT),
    "heavy_knight": UnitType("heavy_knight", 150, 150, CAV),
    "heavy_king": UnitType("heavy_king", 150, 150, FOOT),
    "heavy_queen": UnitType("heavy_queen", 200, 175, FOOT),
    "heavy_rook": UnitType("heavy_rook", 200, 200, FOOT, anti_cav=True),
}

TIER_ORDER = [
    "light_pawn", "light_bishop", "heavy_pawn", "light_knight",
    "light_king", "heavy_bishop", "light_rook", "light_queen",
    "heavy_knight", "heavy_king", "heavy_queen", "heavy_rook",
]

VET_FATIGUE = (100.0, 150.0, 200.0, 250.0)
VET_PRESSURE = (100.0, 150.0, 200.0, 250.0)


@dataclass
class Params:
    """Every tuning constant of the v2 spec, at its current draft value."""

    hit_span: float = 400.0
    hit_floor: float = 0.05
    hit_ceil: float = 0.95
    kill_base: float = 0.03
    kill_bonus: float = 0.30
    kill_full: float = 225.0
    cohesion_max: float = 100.0
    momentum_max: float = 100.0
    momentum_decay: float = 0.25
    vulnerable_def: float = 75.0
    melee_fatigue: float = 2.0
    rest_rate: float = 3.0
    press_gain: float = 1.0
    press_vent: float = 1.0
    press_boil: float = 1.0
    press_boil_contact: float = 0.0
    press_gain_max_s: float | None = 3.0
    press_cap_base: float | None = None
    press_cap_scale: bool = False
    press_collapse: str = "fixed"
    momentum_uncapped: bool = True
    attack_interval: float = 1.0
    bishop_reload: float = 20.0
    shot_fatigue: float = 10.0
    charge_fatigue: float = 10.0
    bullet_attack: float = 256.0
    kill_margin_clamp: float | None = None
    kill_curve_pow: float = 1.0


@dataclass
class Man:
    """One combatant: his fatigue clock, momentum blows and liveness."""

    fatigue: float
    capacity: float
    alive: bool = True
    next_attack: float = 0.0
    blows: int = 0

    @property
    def mult(self) -> float:
        """Speed multiplier from fatigue: 1.0 fresh falling to 0.5 spent."""
        return 0.5 + 0.5 * self.fatigue / self.capacity


@dataclass
class Cohort:
    """A formation: men, its pressure meter, coherence and rotation state."""

    utype: UnitType
    men: list[Man]
    team: int = 0
    vet: int = 0
    coherence: float = 1.0
    broken: bool = False
    pressure: float = 0.0
    front_size: int | None = None
    swap_low: float = 0.3
    swap_high: float = 0.9
    mom_scale: float = 0.0  ## the missing cavalry gate (slice 10): standing = base stats; charge.py raises it for the pass
    press_clock: float = 0.0
    press_budget: float = 0.0
    nominal: int = 0
    params: Params = field(default_factory=Params)

    @classmethod
    def muster(
        cls,
        utype: UnitType,
        n: int,
        team: int = 0,
        vet: int = 0,
        coherence: float = 1.0,
        spent: bool = False,
        params: Params | None = None,
        front_size: int | None = None,
        nominal: int | None = None,
    ) -> "Cohort":
        """Build n men of one type, fresh or pre-spent (fatigue zero)."""
        cap = VET_FATIGUE[vet]
        f = 0.0 if spent else cap
        return cls(
            utype=utype,
            men=[Man(fatigue=f, capacity=cap) for _ in range(n)],
            team=team,
            vet=vet,
            coherence=coherence,
            front_size=front_size,
            nominal=nominal if nominal is not None else n,
            params=params or Params(),
        )

    @property
    def press_cap(self) -> float:
        """Break threshold: base by vet/override, then the collapse mode.

        Collapse reads casualties against the cohort's nominal strength —
        merging re-musters at the standard size, so the debt persists in
        organizational terms, not per original man.
        """
        p = self.params
        if p.press_cap_base is not None:
            base = p.press_cap_base
        elif p.press_cap_scale:
            base = 100.0 * len(self.men) / 40.0 * (1.0 + 0.5 * self.vet)
        else:
            base = VET_PRESSURE[self.vet]
        nominal = self.nominal or len(self.men)
        dead = max(0, nominal - len(self.living()))
        if p.press_collapse == "linear":
            return max(10.0, base - 1.0 * dead)
        if p.press_collapse == "collapse60":
            return base * 0.5 if dead >= 0.6 * nominal else base
        if p.press_collapse == "proportional":
            return max(10.0, base * (1.0 - dead / nominal))
        if p.press_collapse == "sqrt":
            return max(10.0, base * math.sqrt(max(0.0, 1.0 - dead / nominal)))
        return base

    def living(self) -> list[Man]:
        """The men still standing."""
        return [m for m in self.men if m.alive]


def p_hit(margin: float, p: Params) -> float:
    """Landing chance from the stat margin."""
    v = 0.5 + margin / p.hit_span
    return min(p.hit_ceil, max(p.hit_floor, v))


def p_kill(margin: float, p: Params) -> float:
    """Kill-given-hit from the stat margin: base plus margin bonus."""
    m = margin
    if p.kill_margin_clamp is not None:
        m = min(p.kill_margin_clamp, max(-p.kill_margin_clamp, margin))
    u = min(1.0, max(0.0, m / p.kill_full)) ** p.kill_curve_pow
    return p.kill_base + p.kill_bonus * u


def cohesion_bonus(co: Cohort, other: Cohort, p: Params) -> float:
    """Cohesion's contribution, doubled vs cav when the unit is anti-cav."""
    if co.utype.kind == CAV:
        return 0.0
    base = p.cohesion_max * co.coherence
    if co.utype.anti_cav and other.utype.kind == CAV:
        return base * 2.0
    return base


def momentum_bonus(co: Cohort, man: Man, p: Params) -> float:
    """Momentum's contribution: per-blow decay scaled by the charge state."""
    return co.mom_scale * p.momentum_max * max(0.0, 1.0 - p.momentum_decay * man.blows)


def eff_attack(att: Cohort, man: Man, dfd: Cohort) -> float:
    """Attacker's effective attack for this blow."""
    p = att.params
    a = float(att.utype.attack)
    if att.utype.kind == CAV:
        a += momentum_bonus(att, man, p)
    else:
        a += cohesion_bonus(att, dfd, p)
    return a


def eff_defense(co: Cohort, man: Man, attacker: Cohort) -> float:
    """Defender's effective defense against this attacker."""
    p = co.params
    d = float(co.utype.defense)
    if co.utype.kind == CAV:
        d += momentum_bonus(co, man, p)
    else:
        d += cohesion_bonus(co, attacker, p)
    if co.broken:
        d -= p.vulnerable_def
    return max(1.0, d)


def refresh_pressure_clocks(co: Cohort, now: float) -> None:
    """Lazy per-cohort clocks: the in-contact boil and the per-second gain budget."""
    dt = now - co.press_clock
    if dt <= 0.0:
        return
    p = co.params
    if p.press_boil_contact > 0.0:
        co.pressure = max(0.0, co.pressure - p.press_boil_contact * dt)
    if p.press_gain_max_s is not None:
        co.press_budget = min(p.press_gain_max_s, co.press_budget + p.press_gain_max_s * dt)
    co.press_clock = now


def resolve_attack(
    att: Cohort,
    man: Man,
    dfd: Cohort,
    rng: random.Random,
    now: float,
    cost: float | None = None,
) -> str:
    """Roll one blow at a random living defender; returns miss/hit/kill."""
    p = att.params
    living = dfd.living()
    if not living:
        return "none"
    dfm = rng.choice(living)
    margin = eff_attack(att, man, dfd) - eff_defense(dfd, dfm, att)
    outcome = "miss"
    if rng.random() < p_hit(margin, p):
        outcome = "hit"
        refresh_pressure_clocks(att, now)
        refresh_pressure_clocks(dfd, now)
        gain = p.press_gain
        # Shock pressure: momentum hits bypass the rate cap (D53).
        shock = p.momentum_uncapped and momentum_bonus(att, man, p) > 0.0
        if p.press_gain_max_s is not None and not shock:
            gain = min(gain, dfd.press_budget)
            dfd.press_budget = max(0.0, dfd.press_budget - gain)
        dfd.pressure = min(dfd.press_cap, dfd.pressure + gain)
        att.pressure = max(0.0, att.pressure - p.press_vent)
        if rng.random() < p_kill(margin, p):
            dfm.alive = False
            outcome = "kill"
    spend = p.melee_fatigue if cost is None else cost
    man.fatigue = max(0.0, man.fatigue - spend)
    man.blows += 1
    man.next_attack = now + p.attack_interval / man.mult
    return outcome


def maybe_rotate(co: Cohort, now: float) -> None:
    """Swap the most spent front man for the freshest bench man if allowed.

    Rotation is a pure swap — fatigue never restores while any man of the
    cohort is in contact, so the bench freezes rather than refills and
    depth only paces the pool's burn.
    """
    if co.front_size is None:
        return
    bench = co.men[co.front_size:]
    if not bench:
        return
    front = co.men[:co.front_size]
    cap = front[0].capacity
    low = min(front, key=lambda m: m.fatigue)
    high = max(bench, key=lambda m: m.fatigue)
    if low.fatigue < co.swap_low * cap and high.fatigue > co.swap_high * cap:
        low.fatigue, high.fatigue = high.fatigue, low.fatigue


@dataclass
class CohortEnd:
    """End-state line for one cohort in a finished fight."""

    name: str
    kills: int
    alive: int
    broke_t: float | None = None
    annihilated_t: float | None = None
    mean_fatigue: float = 0.0
    pressure: float = 0.0


@dataclass
class FightResult:
    """Outcome record for one simulated engagement."""

    duration: float
    end_reason: str
    first_kill_t: float | None
    per: list[CohortEnd]
    kill_bins: dict[str, list[int]] | None = None


def run_fight(
    cohorts: list[Cohort],
    rng: random.Random,
    max_t: float = 1200.0,
    bin_s: float | None = None,
    stop_on_break: bool = True,
) -> FightResult:
    """Fight cohorts in mutual contact until a break, an annihilation or max_t.

    Only front-line men attack (all men when front_size is None); bench men
    lazily restore out of contact, and rotating cohorts swap spent men for
    fresh ones every couple of seconds when the hysteresis window allows.
    """
    p = cohorts[0].params
    idx = {id(c): i for i, c in enumerate(cohorts)}
    heap: list[tuple[float, int, int, int]] = []
    seq = 0
    kills = [0] * len(cohorts)
    broke: list[float | None] = [None] * len(cohorts)
    dead_t: list[float | None] = [None] * len(cohorts)
    rotate_at = [0.0] * len(cohorts)
    first_kill_t: float | None = None
    kill_bins: dict[str, list[int]] | None = None
    bin_count = 0
    if bin_s is not None:
        bin_count = int(max_t / bin_s) + 1
        kill_bins = {
            f"{c.utype.name}@{i}": [0] * bin_count
            for i, c in enumerate(cohorts)
        }
    for ci, co in enumerate(cohorts):
        active = len(co.men) if co.front_size is None else co.front_size
        for mi in range(active):
            man = co.men[mi]
            man.next_attack = rng.uniform(0.0, p.attack_interval)
            heappush(heap, (man.next_attack, seq, ci, mi))
            seq += 1
    t_end = max_t
    reason = "timeout"
    while heap:
        t, _, ci, mi = heappop(heap)
        if t > max_t:
            break
        att = cohorts[ci]
        if att.broken:
            continue
        man = att.men[mi]
        if not man.alive:
            continue
        if t >= rotate_at[ci]:
            maybe_rotate(att, t)
            rotate_at[ci] = t + 2.0
        refresh_pressure_clocks(att, t)
        enemies = [c for c in cohorts if c.team != att.team and any(m.alive for m in c.men)]
        if not enemies:
            continue
        dfd = rng.choice(enemies)
        outcome = resolve_attack(att, man, dfd, rng, t)
        di = idx[id(dfd)]
        if outcome == "kill":
            kills[ci] += 1
            if first_kill_t is None:
                first_kill_t = t
            if kill_bins is not None:
                key = f"{att.utype.name}@{ci}"
                kill_bins[key][min(bin_count - 1, int(t / bin_s))] += 1
            if not dfd.living():
                dead_t[di] = t
                t_end, reason = t, "annihilated"
                break
        if dfd.pressure >= dfd.press_cap and not dfd.broken:
            dfd.broken = True
            broke[di] = t
            if stop_on_break:
                t_end, reason = t, "broken"
                break
        nxt = man.next_attack
        if nxt <= max_t:
            heappush(heap, (nxt, seq, ci, mi))
            seq += 1
    per: list[CohortEnd] = []
    for ci, co in enumerate(cohorts):
        liv = co.living()
        per.append(CohortEnd(
            name=co.utype.name,
            kills=kills[ci],
            alive=len(liv),
            broke_t=broke[ci],
            annihilated_t=dead_t[ci],
            mean_fatigue=(sum(m.fatigue for m in liv) / len(liv)) if liv else 0.0,
            pressure=co.pressure,
        ))
    return FightResult(
        duration=t_end,
        end_reason=reason,
        first_kill_t=first_kill_t,
        per=per,
        kill_bins=kill_bins,
    )


