# 02 — Unit Roster

Combat behavior lives in [01-battlefield-combat.md](01-battlefield-combat.md); strategy-layer roles in [03-strategy-map.md](03-strategy-map.md); the cadence ladders (attack speed per weapon class) are in [01 §1](01-battlefield-combat.md); open items in [07-open-questions.md](07-open-questions.md). Theming ("Chess is Timeless", → 00): the roster is a pastiche of eras of warfare — medieval pawns, arquebus bishops, enlightenment cannons, timeless cavalry, pike rooks.

## 1. Glyph conventions

- **Light vs heavy:** every piece has two power tiers, shown by Unicode's white/black glyph pairs. The **white glyph = "light"** version, the **black glyph = "heavy"** version. Example from the notes: ♘ light knight, ♞ heavy knight; the other core pieces follow the same rule with their standard pairs (♙♟, ♗♝, ♖♜, ♔♚, ♕♛).
- **Faction tint:** units are **tinted a faction color** to tell the players apart.
- Everything on the field renders as **Unicode characters** (→ 06); several glyphs need custom art anyway (§7).
- **Cannons** are borrowed from Xiangqi: 🩥 is the red cannon, 🩬 the black. Under the light/heavy convention: red = light cannon, black = heavy cannon. **Note:** these are hard for Western players to read at a distance — custom graphics are planned (§7).

## 2. The core pieces

| Piece | Glyphs (light / heavy) | Battlefield role | Signature mechanics |
| --- | --- | --- | --- |
| **Pawn** | ♙ / ♟ | Light infantry — the medieval foot of the roster (→ 00); the recruit-tier unit (every soldier starts as a light pawn, → 03 §6) | **Double move** stance with the en passant vulnerability (→ 01 §8); cohesion club |
| **Rook** | ♖ / ♜ | Heavy infantry; the **designated anti-cavalry unit** — pikemen, the timeless answer to cavalry (→ 00) | **Straight bonus** effective against **all momentum-using units** — queens, cataphracts, flying artillery, all of them ("a cavalry bonus is a cavalry bonus"). Slow speed makes rooks vulnerable to bishops locking them down. **Castle** stance → infantry square (→ 01 §8); note the cannon-vs-square weakness |
| **Knight** | ♘ / ♞ | Cavalry — timeless by nature (→ 00) | **Momentum** pressure and shoving (→ 01 §3); no cohesion benefit |
| **Bishop** | ♗ / ♝ | **The skirmisher**; ranged — **arquebusiers**, whose firearms make the LOS requirement and each shot visually legible (→ 00) | Direct **line of sight** required to shoot; **cannot push** without melee support (→ 01 §5); explicitly a member of the **cohesion club** |
| **King** | ♔ / ♚ | The **general the whole fight hangs on**; his death flips morale for his **wing** (→ 01 §6) | His regiment's units are **heavy-pawn/light-rook equivalents**; can shelter inside a castled rook; **fielded in command regiments, never generated** — a side needs a king present to initiate a battle (→ 03 §5); the melee benchmark ("roughly as good as a king in melee" describes the grenadier). **Two kings may share one command regiment** — each loyal only to itself, neither breaks if the other does (→ 01 §6). A king cohort costs **size 8** of a regiment's budget (→ 03 §2) |
| **Queen** | ♕ / ♛ | **Elite cavalry** commander; "a regiment that can dominate the field" | Momentum user; a max-veterancy queen converts into an **Amazon** (§4) |

## 3. Artillery

- **Cannon** 🩥 (light) / 🩬 (heavy): enlightenment-era artillery (→ 00); a **high-impact ranged attack on a long cooldown** — some kills plus a **massive cohesion/pressure/momentum penalty** on the target. Commit shots to important fights; they can turn the tide by peaking a steady opponent's pressure. **More effective against a castled rook** (→ 01 §5). Auto-fire allowed but sloppy; **shoots over friendly units** (→ 01 §5).
- **Flying Artillery** (knight-cannon): lighter shells and faster movement; a bit anachronistic, but fun. The proper fairy name now, not just a descriptor (→ 00 glossary). Needs a custom graphic (§7). Hit by rooks' anti-cavalry bonus like any cavalry.

## 4. Fairy chess units

| Unit | Glyphs (light / heavy) | Name | Identity | Notes |
| --- | --- | --- | --- | --- |
| **Knight-rook** | 🩏 / 🩒 | **Cataphracts** | Very heavy cavalry | Slower than other cavalry; a half step between knights and elephants; **anti-cavalry bonus like rooks**. Hard to tell from regular knights at a glance → custom sprite (§7) |
| **Knight-bishop** | 🩐 / 🩓 | **Dragoons** | Ranged cavalry; the ultimate skirmisher | Same constraint as bishops: cannot push enemy units without melee support (→ 01 §5). On the ranged cadence ladder (→ 01 §1). Hard to distinguish from knights at a glance → custom sprite (§7) |
| **Knight-queen** | 🩎 / 🩑 | **Amazons** | Superelite cavalry — the best single unit in the game | **Cannot be built.** Earned only by **maxing out veterancy on a queen** |
| **Rook-bishop** | *(none — custom graphic required)* | **Grenadiers** | The ultimate **"flex" infantry** | Roughly **as good as a king in melee**, can also **shoot** — the only unit on both the melee and ranged cadence ladders (→ 01 §1) — and has an **anti-cavalry bonus**. **Deals extra pressure on its first melee attack of a battle** (shock training and bomb-throwing), giving it a **one-per-battle momentum shock** where cavalry's is all-game (→ 01 §2). **Matchups:** **outright beats cavalry**, but **loses in a straight fight to a specialist** — better than pawns in melee yet weaker than equivalent-weight rooks, and **less range than bishops** — unless it uses its flexibility: **it beats bishops in melee and rooks at range** |
| **Knight-cannon** | *(none — custom graphic required)* | **Flying Artillery** | Mobile light artillery | See §3 |

- **Naming note.** The notes read: "*bishop-knights* are Dragoons, *bishop-rooks* are Grenadiers… Queen-Knights remain 'Amazons', Bishop-Knights remain 'Cataphracts', and Cannon-Knights switch to 'Flying Artillery'." The second "Bishop-Knights" is read as **Rook-Knights** — bishop-knights are Dragoons in the same sentence, and Cataphracts were already the knight-rook ("remain"). **[OPEN → 07]** if the literal reading is intended.

- **Elephant** 𓃰 — a unit in some chess variants; **definitely on the short list** for inclusion. Revision 3 gives it a place in the structure: **size 4** in the regiment budget (→ 03 §2) and **movement 5 (light) / 4 (heavy)** under the working reading — the speed lists name elephants in both the 5 and 4 cavalry bands (§9). Role and mechanics otherwise unspecified **[OPEN → 07]** (cataphracts being "a half step between knights and elephants" implies elephants sit above them in weight).

## 5. Relays

- **⚐ light relay / ⚑ heavy relay.**
- **Strategic role:** each relay projects its own straight LOC ray in six directions (→ 03 §3).
- **Battlefield role:** **a pawn with cavalry-style movement and momentum** — a combination that makes them **useless on the frontlines**:
  - Their **weight is so low** that even at maximum momentum they offer only "a little bit of deformation" on the opponent. That's not nothing, but it won't let a pawn regiment beat a rook regiment.
  - Their **vision is still valuable**, and they can conceivably **run down routing enemies** — not a total waste of space.
- They **head the cavalry cadence ladder** (light relays, heavy relays — → 01 §1): the fastest cavalry cadence under the fastest-first reading, attached to the weakest shove. Vision, not shock.
- **Build choice (strategy layer):** field a **small number of isolated relays** on the command map, **or** build a **fully integrated relay system** as cohorts inside full-size regiments and legions — more protected but more expensive. Also a lever to **distinguish army types** from one another (→ 03 §3).
- **Relay sniping is tempo-expensive:** under mover-picks-battles (→ 03 §4), sniping a relay requires setting it up with your own relays *and* spending your one battle initiation of the turn on it. Viable, but the player must make sure they're getting value from it (→ 03 §4).

## 6. Props and terrain glyphs

- **Shogi pieces** ☖ / ☗ / ⛉ / ⛊ — **barriers and walls**. Gameplay behavior unspecified **[OPEN → 07]**. (Shogi *drops* as a mechanic are rejected; only the glyphs are borrowed.)
- **♣ / ♧** — bushes and trees; they make sight "difficult" (→ 01 §9).
- **Hieroglyphs and misc** — "a bunch of hieroglyphics and stuff" flagged as further art sources; nothing specified yet **[OPEN → 07]**.

## 7. Counter web (who beats whom)

- **Rooks → all cavalry.** The designated anti-cavalry unit; the straight bonus applies to **every momentum-using unit** — queens, cataphracts, flying artillery, all of them.
- **Bishops → rooks.** Rooks' slow speed makes them vulnerable to bishops locking them down.
- **Ranged → nothing alone.** No ranged unit can push; ranged fire needs a melee partner (→ 01 §5).
- **Cavalry → formation lines, briefly.** Momentum shoves a line, then cavalry must be supported (hammer and anvil) or it gets pushed back (→ 01 §3).
- **Cataphracts and grenadiers** carry anti-cavalry bonuses like rooks.
- **Grenadiers → openings.** Their first melee attack of a battle deals extra pressure and can shove — the cavalry-lite exploit, once per battle (→ 01 §2).
- **Grenadiers vs specialists.** Straight fights favor the specialist: grenadiers beat pawns in melee but lose to equivalent-weight rooks, and have less range than bishops. The flex wins the indirect fights: **bishops fall to grenadiers in melee, rooks to grenadiers at range** — and cavalry they beat outright.
- **Relays push nobody.** Negligible weight, negligible shove (§5).

## 8. Art debts (custom graphics needed)

- **Cannon** (🩥/🩬 unfamiliar to Western players, hard to read at distance) — draw to its enlightenment theming (→ 00).
- **Flying Artillery** (knight-cannon, no glyph).
- **Cataphracts** (knight-rook, 🩏/🩒) and **dragoons** (knight-bishop, 🩐/🩓) — too easy to confuse with regular knights at a glance.
- **Grenadiers** (rook-bishop, no suitable glyph exists; "have to make my own graphic") — shock training and bomb-throwing are on the table for the silhouette (→ 00, 01 §2).
- **[OPEN → 07]** Faction tint palettes; glyph legibility at gameplay zoom.

## 9. Movement ratings

- Per-unit battlefield speeds, exactly as **bumped** in the revision-3 notes. These feed momentum derivation (→ 01 §3) and the regiment move rating, which is set by the **slowest member** (→ 03 §2):

  | Class | Move 6 | Move 5 | Move 4 | Move 3 |
  | --- | --- | --- | --- | --- |
  | **Cavalry** | light knights, relays, dragoons, queens, amazons | heavy knights, relays, dragoons, queens, amazons; light cataphracts; elephants | heavy cataphracts; elephants | — |
  | **Infantry** | — | — | light pawns, light rooks | heavy pawns, heavy rooks |
  | **Cannons** | — | light flying artillery | heavy flying artillery; light foot cannons | heavy foot cannons |

- Stated intent: **artillery keeps up with the infantry it supports** (light foot cannons match light infantry at 4, heavy foot cannons match heavy infantry at 3), and **flying artillery can be deployed alongside cavalry** (5 and 4 bands).
- **Elephants appear in both the 5 and 4 cavalry bands** — the working reading is light elephants at 5, heavy at 4, matching the light/heavy convention everywhere else **[OPEN → 07]**. **Kings are absent from the lists** — also **[OPEN → 07]**.
