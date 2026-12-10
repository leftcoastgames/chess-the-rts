# 02 — Unit Roster

Combat behavior lives in [01-battlefield-combat.md](01-battlefield-combat.md); strategy-layer roles in [03-strategy-map.md](03-strategy-map.md); open items in [07-open-questions.md](07-open-questions.md).

## 1. Glyph conventions

- **Light vs heavy:** every piece has two power tiers, shown by Unicode's white/black glyph pairs. The **white glyph = "light"** version, the **black glyph = "heavy"** version. Example from the notes: ♘ light knight, ♞ heavy knight; the other core pieces follow the same rule with their standard pairs (♙♟, ♗♝, ♖♜, ♔♚, ♕♛).
- **Faction tint:** units are **tinted a faction color** to tell the players apart.
- Everything on the field renders as **Unicode characters** (→ 06); several glyphs need custom art anyway (§7).
- **Cannons** are borrowed from Xiangqi: 🩥 is the red cannon, 🩬 the black. Under the light/heavy convention: red = light cannon, black = heavy cannon. **Note:** these are hard for Western players to read at a distance — custom graphics are planned (§7).

## 2. The core pieces

| Piece | Glyphs (light / heavy) | Battlefield role | Signature mechanics |
| --- | --- | --- | --- |
| **Pawn** | ♙ / ♟ | Light infantry; the recruit-tier unit (every soldier starts as a light pawn, → 03 §6) | **Double move** stance with the en passant vulnerability (→ 01 §8); cohesion club |
| **Rook** | ♖ / ♜ | Heavy infantry; the **designated anti-cavalry unit** | **Straight bonus** effective against **all momentum-using units** — queens, cataphracts, knight-cannons, all of them ("a cavalry bonus is a cavalry bonus"). Slow speed makes rooks vulnerable to bishops locking them down. **Castle** stance → infantry square (→ 01 §8) |
| **Knight** | ♘ / ♞ | Cavalry | **Momentum** pressure and shoving (→ 01 §3); no cohesion benefit |
| **Bishop** | ♗ / ♝ | **The skirmisher**; ranged | Direct **line of sight** required to shoot; **cannot push** without melee support (→ 01 §5); explicitly a member of the **cohesion club** |
| **King** | ♔ / ♚ | The **general the whole fight hangs on**; his death flips morale (→ 01 §6) | His regiment's units are **heavy-pawn/light-rook equivalents**; can shelter inside a castled rook; granted even to kingless armies on the strategy layer (→ 03 §5); the melee benchmark ("roughly as good as a king in melee" describes the rook-bishop) |
| **Queen** | ♕ / ♛ | **Elite cavalry** commander; "a regiment that can dominate the field" | Momentum user; a max-veterancy queen converts into a knight-queen (§4) |

## 3. Artillery

- **Cannon** 🩥 (light) / 🩬 (heavy): a **high-impact ranged attack on a long cooldown** — some kills plus a **massive cohesion/pressure/momentum penalty** on the target. Commit shots to important fights; they can turn the tide by peaking a steady opponent's pressure. Auto-fire allowed but sloppy; **shoots over friendly units** (→ 01 §5).
- **Knight-cannon** — "**flying artillery**": lighter shells and faster movement; a bit anachronistic, but fun. Needs a custom graphic (§7). Hit by rooks' anti-cavalry bonus like any cavalry.

## 4. Fairy chess units

| Unit | Glyphs (light / heavy) | Identity | Notes |
| --- | --- | --- | --- |
| **Knight-rook** | 🩏 / 🩒 | **Cataphracts** | Very heavy; slower than other cavalry; a half step between knights and elephants; **anti-cavalry bonus like rooks**. Hard to tell from regular knights at a glance → custom sprite (§7) |
| **Knight-bishop** | 🩐 / 🩓 | **Ranged cavalry; the ultimate skirmisher** | Same constraint as bishops: cannot push enemy units without melee support (→ 01 §5). Hard to distinguish from knights at a glance → custom sprite (§7) |
| **Knight-queen** | 🩎 / 🩑 | **Superelite cavalry — the best single unit in the game** | **Cannot be built.** Earned only by **maxing out veterancy on a queen** |
| **Rook-bishop** | *(none — custom graphic required)* | The ultimate **"flex" infantry** | Roughly **as good as a king in melee**, can also **shoot**, and has an **anti-cavalry bonus** |
| **Knight-cannon** | *(none — custom graphic required)* | **Flying artillery** | See §3 |

- **Elephant** 𓃰 — a unit in some chess variants; **definitely on the short list** for inclusion. Role and mechanics unspecified **[OPEN → 07]** (cataphracts being "a half step between knights and elephants" implies elephants sit above them in weight).

## 5. Relays

- **⚐ light relay / ⚑ heavy relay.**
- **Strategic role:** each relay projects its own straight LOC ray in six directions (→ 03 §3).
- **Battlefield role:** **a pawn with cavalry-style movement and momentum** — a combination that makes them **useless on the frontlines**:
  - Their **weight is so low** that even at maximum momentum they offer only "a little bit of deformation" on the opponent. That's not nothing, but it won't let a pawn regiment beat a rook regiment.
  - Their **vision is still valuable**, and they can conceivably **run down routing enemies** — not a total waste of space.
- **Build choice (strategy layer):** field a **small number of isolated relays** on the command map, **or** build a **fully integrated relay system** as cohorts inside full-size regiments and legions — more protected but more expensive. Also a lever to **distinguish army types** from one another (→ 03 §3).
- **Relay sniping is tempo-expensive:** with one battle per strategic turn, sniping a relay requires setting it up with your own relays *and* giving up your attack for the turn. Viable, but the player must make sure they're getting value from it (→ 03 §4).

## 6. Props and terrain glyphs

- **Shogi pieces** ☖ / ☗ / ⛉ / ⛊ — **barriers and walls**. Gameplay behavior unspecified **[OPEN → 07]**. (Shogi *drops* as a mechanic are rejected; only the glyphs are borrowed.)
- **♣ / ♧** — bushes and trees; they make sight "difficult" (→ 01 §9).
- **Hieroglyphs and misc** — "a bunch of hieroglyphics and stuff" flagged as further art sources; nothing specified yet **[OPEN → 07]**.

## 7. Counter web (who beats whom)

- **Rooks → all cavalry.** The designated anti-cavalry unit; the straight bonus applies to **every momentum-using unit** — queens, rook-knights (cataphracts), knight-cannons, all of them.
- **Bishops → rooks.** Rooks' slow speed makes them vulnerable to bishops locking them down.
- **Ranged → nothing alone.** No ranged unit can push; ranged fire needs a melee partner (→ 01 §5).
- **Cavalry → formation lines, briefly.** Momentum shoves a line, then cavalry must be supported (hammer and anvil) or it gets pushed back (→ 01 §3).
- **Cataphracts and rook-bishops** carry anti-cavalry bonuses like rooks.
- **Relays push nobody.** Negligible weight, negligible shove (§5).

## 8. Art debts (custom graphics needed)

- **Cannon** (🩥/🩬 unfamiliar to Western players, hard to read at distance).
- **Knight-cannon** (no glyph).
- **Knight-rook** (🩏/🩒) and **knight-bishop** (🩐/🩓) — too easy to confuse with regular knights at a glance.
- **Rook-bishop** (no suitable glyph exists; "have to make my own graphic").
- **[OPEN → 07]** Faction tint palettes; glyph legibility at gameplay zoom.
