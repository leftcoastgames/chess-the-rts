// squash_headers.mjs — one-off: compresses every multi-line //! / ## module
// header to exactly 3 lines (the house law): body[0..1] kept, the remainder
// joined into body[2].  Rerun after: `node tools/projectmap.mjs --check`.
import { readdirSync, readFileSync, writeFileSync } from "node:fs"
import { join } from "node:path"

function walk(dir, exts, out) {
	let entries
	try {
		entries = readdirSync(dir, { withFileTypes: true })
	} catch {
		return
	}
	for (const e of entries) {
		const p = join(dir, e.name).replace(/\\/g, "/")
		if (e.isDirectory()) {
			if (e.name === "target" || e.name === ".godot" || e.name === "node_modules") continue
			walk(p, exts, out)
		} else if (e.isFile() && exts.some((x) => e.name.endsWith(x))) {
			out.push(p)
		}
	}
}

const paths = []
walk("crates", [".rs"], paths)
walk("godot", [".gd"], paths)

let squashed = 0
for (const p of paths.sort()) {
	const lines = readFileSync(p, "utf8").split("\n")
	const marker = p.endsWith(".rs") ? "//!" : "##"
	if (!lines[0].startsWith(marker)) continue
	// the header = the leading consecutive marker run
	let end = 0
	while (end < lines.length && lines[end].startsWith(marker)) end++
	if (end === 3) continue // already the house shape
	const body = lines.slice(0, end).map((s) => s.slice(marker.length).trim()).filter((s) => s !== "")
	const l1 = body[0] ?? ""
	const l2 = body[1] ?? ""
	const l3 = body.slice(2).join(" ")
	const out = [
		marker + " " + l1,
		marker + " " + l2,
		marker + " " + l3,
		...lines.slice(end),
	]
	writeFileSync(p, out.join("\n"))
	squashed++
}
console.log("squashed headers:", squashed)
