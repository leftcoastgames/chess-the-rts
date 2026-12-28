# chess-the-rts

Chess but it's an RTS, with dreams of absoutely massive battles powered by
Bevy ECS

[![Documentation Status](https://readthedocs.org/projects/chess-the-rts/badge/?version=latest)](https://chess-the-rts.readthedocs.io/en/latest/)

Status: experimental

## CI/CD

<!-- Put the exact commands to CI/CD the repo here. -->

    ./tools/check.sh

## Usage

Quick start:

    ./tools/check.sh        # the gate: fmt, clippy, tests, boundary audit, headless smoke
    ./tools/demo.sh         # build the bridge and run the battle demo (F5 in the Godot editor)
    ./tools/build_demo.sh   # refresh the editor's library after Rust changes

## Credits

Third-party assets keep their own license (documented in LICENSE.ASSETS).

AI tooling: [GLM](https://z.ai) by z-ai: code and tooling assistance throughout.

Special thanks to Creative Assembly: the Total War series, the original
chess armies fought as field battles.

## Licenses

All code is GPL-3.0-or-later.  All creative work made by LCG is CC-BY-SA-4.0.
