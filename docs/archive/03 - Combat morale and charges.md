# Plan 03 — Combat, morale and charges (03b_battle port)

**Goal:** the armies fight: blows, charges, morale events, inspiration,
generals.

**Scope:** the 03b_battle.js port — attacks (acc × cohesion band ×
inspiration), bishop projectiles, charges (CHARGE_*), brace (BRACE,
BRACE_CHARGE), morale flow (ROUTE/WAVER/RALLY_AT, GENERAL_FALL, inspiration),
live cohesion computation, kills and veterancy, corpse pools (MAX_CORPSES).

**Gate:** a headless battle test — the level-I scenario (seed 20261205, full
chess muster via `chess_sides`) resolves to a rout, reproducibly across runs;
morale events fire in prototype-plausible order.
