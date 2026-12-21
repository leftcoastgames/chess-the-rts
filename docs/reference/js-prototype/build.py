#!/usr/bin/env python3
"""Build the single-file game: inline font and all game modules into one self-contained HTML page.

The page is two stacked full-viewport canvases (WebGL field, 2D overlay), a DOM HUD on
top, and no external resources — no Phaser, no network, no build step for the player.
"""
import pathlib

ROOT = pathlib.Path(__file__).resolve().parent      # this dir — the modules sit beside the script
GAME = ROOT
OUT = ROOT / "unicode-field-battle.html"

GAME_FILES = [
    "01_util.js", "02_data.js", "03_sim.js", "03b_battle.js",
    "04_world.js", "04_atlas.js", "05_render.js", "06_input.js", "07_hud.js", "08_main.js",
]


def js_payload(path: pathlib.Path) -> str:
    src = path.read_text()
    # keep inline <script> payloads from terminating the enclosing tag
    return src.replace("</script", "<\\/script").replace("<!--", "<\\!--")


font_js = (ROOT / "vendor" / "00_font.js").read_text()
font_js = font_js.replace("</script", "<\\/script")

game_js = "\n\n".join(js_payload(GAME / f) for f in GAME_FILES)

CSS = """
  :root { --ink: #ece5d2; --dim: #aaa189; --panel: rgba(22, 18, 13, 0.84); --line: rgba(236, 229, 210, 0.22);
          --red: #ff7b6e; --blue: #8da4ff; --gold: #ffd24d;
          --edge: clamp(6px, 1vw, 14px); --cardw: clamp(158px, 17vw, 232px); --mmw: clamp(110px, 18vw, 200px); }
  * { box-sizing: border-box; }
  html, body { margin: 0; padding: 0; height: 100%; background: #14110d; overflow: hidden; }
  body { color: var(--ink); font-family: "GlyphFont", "Segoe UI", "Noto Sans", "DejaVu Sans", sans-serif;
         -webkit-text-size-adjust: 100%; touch-action: none; }
  canvas#gl, canvas#ov { position: fixed; inset: 0; width: 100%; height: 100%; display: block; border: 0; }
  canvas#ov { pointer-events: none; }

  /* the HUD never takes the mouse unless an element is marked interactive */
  #hud { position: fixed; inset: 0; pointer-events: none; user-select: none; -webkit-user-select: none; }
  #hud [data-ui] { pointer-events: auto; }
  button { font: inherit; color: var(--ink); background: rgba(40, 34, 25, 0.92); border: 1px solid var(--line);
           border-radius: 6px; padding: 0.55em 1em; cursor: pointer; letter-spacing: 0.03em; }
  button:hover { background: rgba(70, 60, 42, 0.95); border-color: rgba(236, 229, 210, 0.5); }
  button:active { transform: translateY(1px); }
  button.primary { background: #8c2f25; border-color: #ff9a8c; font-weight: bold; font-size: clamp(14px, 1.2vw + 8px, 18px);
                   white-space: nowrap; }
  button.primary:hover { background: #a63a2d; }

  /* corners: selected formations on the left, strength + minimap on the right */
  #cards { position: absolute; left: var(--edge); top: var(--edge);
           width: var(--cardw); max-height: 62vh; overflow: hidden;
           display: flex; flex-direction: column; gap: 4px; }
  .card { background: var(--panel); border: 1px solid; border-left-width: 4px; border-radius: 4px; padding: 5px 7px 6px;
          font-size: clamp(10px, 0.45vw + 8.5px, 13px); line-height: 1.3;
          display: grid; grid-template-columns: 1.5em auto 1fr; grid-template-areas: "glyph name count" "glyph state state" "m m m" "c c c";
          column-gap: 7px; row-gap: 2px; align-items: baseline; }
  .card .cglyph { grid-area: glyph; font-size: 1.9em; line-height: 1; align-self: center; text-align: center; }
  .card .cname { grid-area: name; font-weight: bold; letter-spacing: 0.05em; white-space: nowrap; }
  .card .ccount { grid-area: count; text-align: right; color: var(--dim); font-size: 0.92em; white-space: nowrap; }
  .card .cstate { grid-area: state; font-size: 0.92em; }
  .card > :nth-child(5) { grid-area: m; }
  .card > :nth-child(6) { grid-area: c; }
  .bar { height: 4px; background: rgba(255, 255, 255, 0.13); border-radius: 2px; overflow: hidden; }
  .bar i { display: block; height: 100%; width: 0; background: #8fd98f; transition: width 0.25s; }
  .card.split { color: var(--dim); font-style: italic; }

  #topright { position: absolute; right: var(--edge); top: var(--edge);
              display: flex; flex-direction: column; align-items: flex-end; gap: 6px; }
  #strength { background: var(--panel); border: 1px solid var(--line); border-radius: 4px; padding: 4px 9px;
              font-size: clamp(12px, 0.6vw + 9px, 16px); display: flex; gap: 0.9em; white-space: nowrap; }
  #strength .red { color: var(--red); }
  #strength .blue { color: var(--blue); }
  #mm { width: var(--mmw); height: auto; border: 1px solid var(--line); border-radius: 3px;
        background: #14110d; display: block; }

  /* top centre, in the strip left free between the two corners: the keys (H hides them)
     and under them the message line for orders and refusals */
  #topmid { position: absolute; top: var(--edge); left: calc(var(--edge) + var(--cardw) + 8px); right: calc(var(--edge) + var(--mmw) + 8px);
            display: flex; flex-direction: column; align-items: center; gap: 6px; }
  #help { background: var(--panel); border: 1px solid var(--line); border-radius: 6px; padding: 6px 10px;
          font-size: clamp(10px, 0.35vw + 8.2px, 12px); line-height: 1.4; color: var(--dim); text-align: center; max-width: 100%; }
  #flash { background: var(--panel); border: 1px solid var(--line); border-radius: 6px; padding: 6px 14px;
           font-size: clamp(12px, 0.5vw + 10px, 16px); max-width: 100%; overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
           opacity: 0; transition: opacity 0.4s; }

  /* mid right edge, below the minimap: the phase banner with the Start battle /
     Resume button.  A chess army fills the whole field height, so every bottom corner
     has block anchors under it; the one region no anchor reaches on any level is the
     right edge between the minimap and the army's north wing (anchors stop at ~67%
     of the width, the banner starts at ~76%). */
  #banner { position: absolute; right: var(--edge); top: clamp(240px, 34vh, 320px);
            width: min(300px, calc(100vw - 2 * var(--edge)));
            display: flex; flex-direction: column; align-items: stretch; gap: 6px;
            background: var(--panel); border: 1px solid var(--line); border-radius: 8px; padding: 6px 8px 6px 14px;
            font-size: clamp(11px, 0.5vw + 9px, 15px); }
  #bannerText { line-height: 1.35; }

  /* full-screen panels: level menu, outcome, load message, fatal error */
  .panel { position: absolute; inset: 0; display: none; flex-direction: column; align-items: center; justify-content: center;
           gap: clamp(10px, 1.6vh, 20px); background: radial-gradient(ellipse at 50% 40%, rgba(46, 37, 24, 0.94), rgba(14, 11, 8, 0.97));
           text-align: center; padding: clamp(12px, 3vw, 40px); }
  .title { font-size: clamp(22px, 4.4vw, 54px); letter-spacing: 0.12em; font-weight: bold; line-height: 1.15; }
  .subtitle { font-size: clamp(12px, 1.4vw, 18px); color: var(--dim); letter-spacing: 0.06em; }
  #levels { display: flex; flex-direction: column; gap: clamp(6px, 1vh, 12px); width: min(420px, 92vw); }
  #levels .level { display: flex; flex-direction: column; align-items: center; gap: 2px; padding: clamp(6px, 1.2vh, 12px);
                   font-size: clamp(14px, 1.6vw, 20px); }
  #levels .lname { font-weight: bold; letter-spacing: 0.08em; }
  #levels .lsub { font-size: 0.8em; color: var(--dim); font-weight: normal; letter-spacing: 0.03em; }
  .keys { font-size: clamp(10px, 1vw, 13px); color: var(--dim); line-height: 1.6; max-width: 640px; }
  .vtitle { font-size: clamp(24px, 4.6vw, 60px); letter-spacing: 0.14em; font-weight: bold; }
  .vsub { color: var(--dim); font-size: clamp(12px, 1.3vw, 17px); }
  .vbtns { display: flex; flex-wrap: wrap; justify-content: center; gap: 10px; }
  #mustering { display: none; position: absolute; inset: 0; align-items: center; justify-content: center;
               background: #14110d; font-size: clamp(14px, 1.6vw, 20px); letter-spacing: 0.1em; color: var(--dim); }
  #fatalMsg { font-family: monospace; font-size: clamp(11px, 1.2vw, 14px); color: #ff9a8c; max-width: 90vw; overflow-wrap: anywhere; }

  #boot { position: fixed; inset: 0; display: flex; align-items: center; justify-content: center;
          color: #8a8070; font: 16px/1.5 monospace; letter-spacing: 0.08em; }

  /* phones in portrait: a strip of cards on top, the minimap bottom right, the Start
     battle banner bottom left; the keys are one tap away (H) instead of on screen, and
     the message line sits just above the banner, clear of both armies */
  @media (max-width: 700px) {
    :root { --cardw: calc(100vw - 2 * var(--edge)); --mmw: clamp(104px, 28vw, 150px); }
    #cards { max-height: 24vh; }
    .card:nth-child(n+3) { display: none; }
    #topmid { top: auto; bottom: calc(var(--edge) + 112px); left: var(--edge); right: calc(var(--edge) + var(--mmw) + 12px); }
    #flash { white-space: normal; text-align: center; }
    #topright { top: auto; bottom: var(--edge); }
    #banner { left: var(--edge); right: auto; top: auto; bottom: var(--edge); transform: none; flex-direction: column; align-items: stretch; gap: 6px;
              width: auto; max-width: calc(100vw - var(--mmw) - 2 * var(--edge) - 12px); }
  }
"""

html = f"""<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Unicode Field Battle — glyph RTS prototype</title>
<style>{CSS}</style>
</head>
<body>
<canvas id="gl"></canvas>
<canvas id="ov"></canvas>
<div id="hud">
  <div id="cards"></div>
  <div id="topright">
    <div id="strength"><span class="red">♙ 0</span><span class="blue">♟ 0</span></div>
    <canvas id="mm"></canvas>
  </div>
  <div id="topmid">
    <div id="help"></div>
    <div id="flash"></div>
  </div>
  <div id="banner" style="display:none">
    <div id="bannerText"></div>
    <button id="startBtn" data-ui>Start battle</button>
  </div>
  <div id="menu" class="panel" data-ui style="display:none">
    <div class="title">UNICODE FIELD BATTLE</div>
    <div class="subtitle">a glyph RTS prototype — muster an army, deploy it, give the word</div>
    <div id="levels"></div>
    <div class="keys">WASD / arrows move the camera · wheel zooms · Q E turn · Z X tilt · middle-drag orbits<br>
      L-drag select · R-click move or attack · R-drag sets a front line · P pause · H keys</div>
  </div>
  <div id="victory" class="panel" data-ui style="display:none"></div>
  <div id="fatal" class="panel" data-ui style="display:none">
    <div class="vtitle" style="color:#ff9a8c">THE FIELD COLLAPSED</div>
    <div class="vsub">the page hit an error — reload to try again</div>
    <div id="fatalMsg"></div>
  </div>
</div>
<div id="mustering"></div>
<div id="boot">binding glyphs …</div>
<script>{font_js}</script>
<script>{game_js}</script>
</body>
</html>
"""

OUT.parent.mkdir(parents=True, exist_ok=True)
OUT.write_text(html)
print(f"wrote {OUT} ({OUT.stat().st_size / 1024:.0f} KB)")
