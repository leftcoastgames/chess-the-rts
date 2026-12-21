#!/usr/bin/env python3
"""Build the work-in-progress engine into a SEPARATE page, so the verified turn-3 build
(unicode-field-battle.html) is not overwritten by sources that do not yet pass
the course bars.  Same build as build.py (this dir), different output name.

   python3 -I docs/reference/js-prototype/build_wip.py
"""
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
src = (HERE / "build.py").read_text(encoding="utf-8")
OLD = 'OUT = ROOT / "unicode-field-battle.html"'
NEW = 'OUT = ROOT / "unicode-field-battle-turn4-wip.html"'
if src.count(OLD) != 1:
    raise SystemExit("build.py: the OUT line was not found once — update build_wip.py")
# the real path goes in as the filename so build.py's own __file__-relative
# ROOT resolves inside the exec, exactly as it does when run directly
exec(compile(src.replace(OLD, NEW), str(HERE / "build.py"), "exec"))
