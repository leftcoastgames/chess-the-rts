// gen_name_fixture.mjs — regenerate the makeName oracle vectors
// (crates/sim-core/tests/reference/names.json) from the archived prototype's
// own 01_util.js.  Run: node tools/gen_name_fixture.mjs
import fs from "node:fs";

const REF = "docs/reference/js-prototype";
globalThis.URTS = {};
(0, eval)(fs.readFileSync(`${REF}/01_util.js`, "utf8"));
const U = globalThis.URTS;

const seeds = [1, 42, 20261205];
const out = {};
for (const s of seeds) {
	const rng = U.util.mulberry32(s);
	out[String(s)] = Array.from({ length: 5 }, () => U.util.makeName(rng));
}
fs.writeFileSync(
	"crates/sim-core/tests/reference/names.json",
	JSON.stringify(out, null, 1),
);
console.log("NAMES_FIXTURE_OK", JSON.stringify(out));
