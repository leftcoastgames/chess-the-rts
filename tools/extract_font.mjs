// extract_font.mjs — one-time: pull the embedded glyph font out of the
// archived prototype page into godot/assets/glyph_font.ttf.
// Run: node tools/extract_font.mjs
import fs from "node:fs";

const page = fs.readFileSync(
	"docs/reference/js-prototype/unicode-field-battle.html",
	"utf8",
);
const m = page.match(/URTS_FONT_B64 = '([A-Za-z0-9+/=]+)'/);
if (!m) {
	console.error("NO_MATCH: the embedded font marker is missing");
	process.exit(1);
}
const buf = Buffer.from(m[1], "base64");
fs.writeFileSync("godot/assets/glyph_font.ttf", buf);
console.log(
	"FONT_OK bytes=%d magic=%s",
	buf.length,
	buf.subarray(0, 4).toString("hex"),
);
