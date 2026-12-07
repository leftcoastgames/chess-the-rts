#!/usr/bin/env python3
"""Build the work-in-progress engine into a SEPARATE page, so the verified turn-3 build
(download/unicode-field-battle.html) is not overwritten by sources that do not yet pass
the course bars.  Same build as scripts/build.py, different output name.

   python3 -I scripts/build_wip.py
"""
import pathlib

ROOT = pathlib.Path("/home/z/my-project")
src = (ROOT / "scripts" / "build.py").read_text(encoding="utf-8")
OLD = 'OUT = ROOT / "download" / "unicode-field-battle.html"'
NEW = 'OUT = ROOT / "download" / "unicode-field-battle-turn4-wip.html"'
if src.count(OLD) != 1:
    raise SystemExit("build.py: the OUT line was not found once — update build_wip.py")
exec(compile(src.replace(OLD, NEW), "build.py (as build_wip.py)", "exec"))
