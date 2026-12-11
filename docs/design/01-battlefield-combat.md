# 01 — Battlefield Combat

Covers everything resolved inside a single battle scene. Unit definitions: [02-unit-roster.md](02-unit-roster.md). Strategic context: [03-strategy-map.md](03-strategy-map.md). Unresolved items: [07-open-questions.md](07-open-questions.md).

## 1. Resolution model

- Battles resolve **autobattler-like**: units fight automatically; the player commands at the **cohort** level — Total War-style fronts, formations, splits, and groups (§10) — and shapes outcomes through positioning, stances, and commitments (e.g., cannon timing), not per-soldier orders.
- Until a king falls, a battle is a **low-lethality pushing game**. Victory is killing or capturing the king (§6); the shove game is how you create the conditions to do it.
- Core resolution, per unit in contact:
  1. **To-hit roll.** Attack hit chance is driven by **unit type, veterancy, and cohesion — for the attacker and the defender both**. (The original "skill vs skill" roll decomposes into these drivers.)
  2. **Pressure per attack.** A hit produces a **result scaled by the attacker/target relative weight** and applies **pressure** driven by the **attacker's unit type**, the **target's unit type** — this is where the anti-cavalry bonus and the rest of the counter web live (→ 02 §7) — and **other modifiers**: the **en passant bonus** against a double-moving pawn (§8), and **cannons being more effective against a castled rook** (§5, §8).
  3. **Lethality check.** Every hit has a **small chance to kill**, scaling off the **pressure per attack** with two multipliers: **low in normal fighting**, and high at the **vulnerable rate** against routing **and pressure-broken** targets alike (§2, §6, §7). Pressure remains the main product of a hit.
- **Attack cadence** — how often a unit attacks — is **weight and weapon derived**. The **attack-speed drop is gone** along with stamina (§2): a fighting unit keeps its steady cadence, and what moves is its *effectiveness*, driven by **cohesion and relative unit quality**. With no hidden stamina gauge, a unit's effectiveness is **readable at a glance** (→ 00, pillar 7). Cadence ordering per weapon class, exactly as given in the notes:

  | Ladder | Order (as listed) |
  | --- | --- |
  | **Ranged** | light dragoons → light bishops → light grenadiers → heavy dragoons → heavy bishops → heavy grenadiers → light flying artillery → light cannons → heavy flying artillery → heavy cannons |
  | **Melee** | light pawns → heavy pawns → light kings → light grenadiers → light rooks → heavy kings → heavy grenadiers → heavy rooks |
  | **Cavalry** | light relays → heavy relays → light cavalry → light queens → light amazons → heavy cavalry → light cataphracts → heavy cavalry → heavy queens → heavy amazons → heavy cataphracts |

  *(The notes give the orders but not the direction; **fastest-first** is the working reading — light acts faster than heavy within each class. **[OPEN → 07]** The cavalry ladder names "heavy cavalry" twice; preserved as written.)*
- **Geometry bounds lethality.** Melee units must be **in contact** with an enemy formation to roll to hit, and ranged units need a **clear line of sight** to shoot; taken together, there is a **functional upper limit to the lethality any individual unit can be subjected to**. Across a massive 20,000-strong battle line lots of units may be dying, but every individual unit is only subject to the same kills-per-second under fire as it would be in a small battle (→ 06 §2).
- **[OPEN → 07]** Exact roll mechanics (how unit type, veterancy, and cohesion combine), result scaling, and kill-chance values.

## 2. Pressure and shoving

- **Pressure** is a per-unit gauge. A unit **can absorb an amount of pressure based on its weight**.
- While below the cap, pressure expresses as displacement: **the formation with more pressure gets pushed by the formation with less**, scaled by the relative pressure difference and the units' weight (heavy rooks are harder to push than light bishops).
- **Pressure break** *(working label)*: when a unit's pressure maxes out, **the lethality dial turns up** for it — the unit now dies at the **vulnerable rate**, the same increased rate as routers (§1, §6, §7). The broken unit also changes behavior: it **gives ground rapidly** in an attempt to recover its pressure — which reads as a mini-rout — and only **dies where it stands if it is surrounded**. A dramatic discrete event, explicitly conceived as a miniature version of the king-death morale check (§6). Below critical mass: the shove game. At critical mass: real killing.
- **Fighting retreat** *(toggleable stance)*: the player can relieve pressure deliberately by giving ground. The retreat relieves pressure but moves the unit backwards *faster* — potentially off the field edge (§7) if nothing supports it. This is the intended pressure-management skill. It exists mainly to protect a losing unit, but there is **no reason not to turn it on proactively to bait a chase** — perhaps into a **Cannae-style double envelopment** (§8).
- **Recovery:** a unit that is deliberately pulled off a fight **recovers its pressure gauge**.
- **Readable at a glance — the "cracking glass" effect.** The more pressure a regiment is under, the more **cracked** it appears on the field. The exact value sits behind a **pressure meter visible on select/hover**. **Cohesion and casualties are visible from the formation itself** — no hidden panels required (→ 06 §3; pillar 7 in 00). The effect has confirmed **glass-crack audio** — procedural if possible, else a sourced sound effect (→ 08 §9).
- **Grenadier shock attack** *(working label)*: **grenadiers deal extra pressure on their first melee attack of a battle** — their shock training and bomb-throwing — which gives them a **"cavalry-lite" capability to shove enemies and exploit openings** (→ 02 §4). It is a **one-per-battle momentum shock** — cavalry's momentum is an all-game resource, the grenadier's is a single pulse (§3). They are not momentum users; the shove is this attack, not a movement resource.
- **[SUPERSEDED] Stamina.** An earlier draft gave units stamina that drained while fighting and set attack speed. Stamina is **cut as a stat** — redundant with pressure; pressure recovery covers its role. Its **attack-speed drop** is gone with it: cadence is steady and weight/weapon derived (§1).
- **[OPEN → 07]** Pressure accumulation per hit, caps, the give-ground specifics of a pressure break (retreat speed, recovery curve, the mechanical definition of "surrounded"), recovery rates, push formula, the grenadier shock attack's magnitude.

## 3. Momentum and cavalry

- Cavalry generates **bonus pressure based on its momentum**.
- **Momentum** is derived from the unit's **weight and its movement speed in the moments leading up to the attack**.
- Consequences the design is built around:
  - Cavalry can **shove units around** on contact, but **runs out of momentum quickly**; without a supporting unit (the **hammer and anvil** pattern) it finds itself being pushed back instead.
  - Cavalry does **not benefit from cohesion** — momentum is its formation stat. Players should keep knights and queens on the move as much as possible.
- **Relays** share cavalry-style movement and momentum, but their weight is so low that even max momentum offers only "a little bit of deformation" on the opponent (→ 02 §5). They head the cavalry cadence ladder (§1).
- **Grenadiers** are the infantry exception that proves the rule: their "cavalry-lite" shove comes from the first-melee-attack pressure bonus (§2), not from momentum — and it fires **once per battle**, where cavalry's momentum is an all-game resource.
- **[OPEN → 07]** Momentum window and decay; whether the fairy cavalry (cataphracts, dragoons, flying artillery) are formally momentum users.

## 4. Cohesion

- **Cohesion is tracked per formation** and measures how well members currently conform to their **desired formation positions**.
- Both density errors punish it:
  - Packed **too tight** → cohesion drops: members can't effectively fight (**crowd crush**).
  - Spread **too thin** → cohesion drops: members can't support one another in the melee (**scattered**).
- Cohesion grants a **fighting bonus** to members of the **cohesion club** (the non-momentum units — see glossary, → 00). **Cavalry is excluded by design.**
- **Flanking is diegetic.** Units occupy real space and the shove game physically squeezes formations; a flank hit naturally drops cohesion because the formation is squeezed from multiple sides. There is no scripted flank bonus — the squeezing *is* the bonus.
- **Moving through other units costs cohesion** at the point of movement. The movement system also has an **open ranks** behavior that lets units move through each other efficiently, so pulling a skirmish line back should read as a skill, not an annoyance.
- **[OPEN → 07]** Desired-formation definitions per unit type, cohesion curves, open-ranks spec.

## 5. Ranged combat

- Ranged attacks (bishops, cannons, dragoons, grenadiers' shot, flying artillery):
  - Apply **pressure** to affected units,
  - **Slow the movement** of affected units,
  - And **rarely kill**, as all attacks do.
- **The ranged constraint:** a ranged unit **cannot push** enemy units by itself. Ranged fire converts into ground gained only **in conjunction with a melee unit doing the pushing**. This is the guard against ranged-only armies — the design deliberately mirrors chess: **two bishops need the help of a king to checkmate; same here.**
- **Bishops require direct line of sight** to shoot, making them a positioning puzzle (§9). The theme explains it visually: **bishops fire arquebuses** — an arquebusier plainly cannot shoot through a hill or a forest, and the shot reads as a dramatic, deliberate event rather than weather (→ 00, theme).
- **Cannons can shoot over friendly units** just fine.
- Firing into **routing** units is more effective: routers' increased kills-per-hit ratio — the **vulnerable rate** (§1) — applies to ranged fire too, and **pressure-broken units share that rate** (§2).
- **Cannons** are the special case (unit details → 02 §3): a **high-impact ranged attack on a long cooldown** — some kills plus a **massive cohesion, pressure, and momentum penalty** on the target. Commit cannon shots deliberately to important fights: a well-timed shot can turn a battle by pushing a steady opponent's pressure over its threshold. **Auto-shooting is allowed but sloppy**; the design intent is manual commitment. **[REJECTED]** Continuous "cannon screens".
- **Cannons are more effective against a castled rook** — a pressure-per-attack modifier (§1). The defensive square is strong against shoves (§8) but exposed to artillery.
- **[OPEN → 07]** Duration/magnitude of the ranged movement slow. Whether **line of sight is universal for ranged fire** — the lethality-geometry rule (§1) states ranged units need a clear LOS, but only bishops say so explicitly, and cannons "shoot over friendly units" (→ 02 §3); what that means for LOS is unspecified.

## 6. Morale and the king

- **Morale** keeps units from running away — but **before a king dies, units make no morale checks at all**. Combat losses and **cavalry shocks** force morale tests only once the morale system is on (after king death); before that, the only mid-battle collapse is the pressure break, whose give-ground reads as a mini-rout but is recoverable (§2).
- The load-bearing rule — the **king-death morale check**: the low-lethality pushing game continues until a king is **captured or killed**. At that moment, **the morale system "turns on" for the slain king's wing**:
  - Units of that army that are **losing their fights break and run**; when a unit's **morale drops to zero** it **true-routs** — the classic **white flash** — and is gone for good, with **no possibility of return** (§7);
  - **Fleeing units are much more susceptible to death** than fighting units — they die at the **vulnerable rate** (§1), which ranged fire into routers exploits (§5);
  - The winning side's army never rolls morale — *"their units are rolling morale and the enemy's aren't."*
- **Wings (multi-king battles).** Each king is **assigned an equal share of units** — their **wing**. A king's death rolls morale for **their wing only**, not the entire army; the rest of the side keeps fighting under its living kings. Regiments are assigned to wings at battle assembly (→ 03 §4), and a regiment that **contains a king is always loyal to that king** — with one exception: the **two-king command regiment** (→ 03 §5), where **both kings are loyal only to themselves**, so **neither breaks if the other does**. When that regiment joins a battle, its side's regiments can be assigned to **either** king — enabling a powerful **bluff play**: assign everyone to one king, then "show" the other king as commanding nobody.
- **The no-king disadvantage.** Kings are not generated (→ 03 §5): a battle initiated against a side with **no king present** starts with that side under the no-king disadvantage **from the first second** — the kingless state the notes describe as "every second without their king is a massive disadvantage". Part of the bundle is now fixed: **returns require a living king** (§7), so a kingless side gets **no returns**; whether its morale is active from turn zero is still **[OPEN → 07]**.
- A kingless player **can still conceivably win** through numerical advantage and superior positioning — but **every second without their king is a massive disadvantage**.
- **Permanently routed:** while your king lives, units pushed off the field **always** return (§7). Once your king is gone, **no returns** — every routed unit is gone for good. This is the primary snowball after king death.
- **[OPEN → 07]** Morale-test mechanics (what rolls, thresholds, what counts as a "cavalry shock", rally); kill vs capture of the king; what ends the battle after the king falls; whether the kingless side's morale is active from turn zero; **returns for a wing** whose king died while the side's other kings live — whether "the king is alive" tracks that wing's own (dead) king or any living king on the side (§7).

## 7. Routing and the field edge

- A unit **pushed off the map is temporarily routed**.
- **While its king lives, it always comes back** — a unit that goes off the map returns, whatever pushed it there.
- It **returns after a minute or two** (depending on map size) **from the map edge nearest to its own side's king**.
- **True routs are the exception:** a unit whose **morale drops to zero** (possible only after king death, §6) flashes **white** and is eliminated **permanently** — a one-way affair with no possibility of return.
- Consequences:
  - The shove game has value even before kills: shoving enemy regiments off the field costs them time and position.
  - With the king dead, the same shove becomes permanent elimination (§6).
- **[OPEN → 07]** Return-time rule and whether returning units reset pressure/cohesion state.

## 8. Stances (all abilities, no spells)

- Design rule: **avoid "spells" as much as possible**; every unit ability is a **stance with a specific trade-off**. **[REJECTED]** Spells, auras.
- **Double move (pawns):** a pawn may double move. In exchange, its **cohesion drops** (the original note also listed a stamina cost; stamina is cut, §2) and it becomes **highly vulnerable — the en passant hook**: enemy attacks against a double-moving pawn gain the **en passant bonus** (a pressure-per-attack modifier, §1). The stance reads from context: enemy pawns moving fast are visibly double-moving (§9). **[OPEN → 07]** En passant bonus magnitude and its window.
- **Castle (rooks):** a rook may castle, forming an **infantry square**. The **king can stand inside it for protection**. The whole block then moves **very slowly**. The square's **interior cannot be seen until you get very close** — a castled rook *probably* contains the king, **but not necessarily**, which builds a mind game into castling (§9). The trade-off now has a sharp edge: **cannons are more effective against a castled rook** (§1, §5) — the square that resists shoving is exactly what artillery punishes.
- **Discovered attack** *(working label; the pursuit toggle)* — inverted from Total War's "defensive mode": when **on**, units **automatically pursue routing and pressure-broken enemies**; when **off**, units stay put. **On by default.** Turning it off has a hidden cost: a unit that out-pressures an opponent and pushes it back **does not take the ground it just opened up** — and the combat model's assumption of taking ground requires pursuit. Leaving it on is **standard operating procedure**; it is switched off only in specific situations (the fighting-retreat bait of §2 is the classic case).

## 9. Vision and information

- **Not a perfect information game.** You **can see your opponent's army makeup** — but **pre-battle deployment is Total War-style**: each side places its cohorts within a **deployment zone**, and the enemy army is **revealed only at battle start** (→ 03 §4). Unlike classic chess, information is explicitly hidden.
- **Vision reveal is line-of-sight based at all times.** If the opponent deployed into a forest, or is starting the battle castled, that information is **hidden from the first second** (§8).
- Vision is deliberately simple:
  - **Rolling hills and treelines block sight.**
  - **Enemy regiments block sight** of other regiments directly behind them.
  - Hill geometry blocks sight via **LOS rays**; trees and regiments make sight **"difficult"** — you can see *a bit* inside a treeline or *a bit* inside an enemy regiment, but not all the way to the back of a forest or all the way through a dense regiment.
- **Scouting** is therefore plain movement skill: run a unit around the side, or up onto a hill for a better vantage point.
- **You don't see enemy orders**, but you can tell **stances from context**:
  - Pawns moving fast are double-moving.
  - Rooks in a square are castling — and probably have a king inside them, **but not necessarily** (§8); you can't see "inside" the rook formation until very close.
- Props that affect sight: bushes/trees (♣ ♧) and walls/barriers (shogi glyphs) — → 02 §6.
- **Terrain is "tabletop legible"** and glyph-driven the same way units are (→ 02 §6):
  - **Forests slow but do not stop** movement; **mountains and rivers are impassable**.
  - Some terrain **responds to player actions** — **bishops shooting into a treeline damage the trees too** (destructible terrain).

## 10. Command and control (battle UX)

- The model is **"Rome: Total War remastered"**. Unit cards show **your cohorts**; command operates on cohorts (→ 00 glossary — the pre-revision-3 "regiments only" claim is corrected, 07 §10).
- Controls, exactly as listed in the notes:
  - **Spacebar** — see in-flight commands.
  - **Right-click and drag** — create a front.
  - **Alt+click and drag** — move a selected formation without breaking it up.
  - **Right-click an enemy** — move and attack.
  - **WASD** camera, **QE** rotate, **ZX** zoom.
  - **RF** — formation changes (castling, double moving, and the other stances, §8).
  - **Ctrl+1–0** assign command groups; **1–0** select an assigned group.
  - **Ctrl+box select** — "split" the selected individuals into a new unit (cohort).
  - **G** — group multiple cohorts into a single new cohort.
- **[OPEN → 07]** Exact selection semantics for the split control (individuals vs cohort fragments) and how fronts interact with formations.
