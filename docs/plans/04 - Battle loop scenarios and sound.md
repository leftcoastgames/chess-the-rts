# Plan 04 — The battle loop, scenarios and sound

**Goal:** the game: menu → deployment → battle → outcome; three levels; audio.

**Scope:** Army/Battle orchestration; the deployment phase; menu +
victory/defeat screens; scenarios I–III (`chess_sides` × men, fields per
SCENARIOS); the level-III performance budget (the prototype's 33 ms/tick bar
at 15,000 soldiers — measure first, optimize second); music/SFX wiring from
`docs/design/music_notes.md` (re-curate the CC-BY credit strings that were
truncated in recovery).

**Gate:** all three levels playable end to end; level III ≤ 33 ms/tick
average in the headless perf test, or a measured, logged ruling otherwise.
