// merge_comments.mjs — one-off: merges every multi-line inline comment run
// the projectmap linter flags into a single space-joined line, using the
// LINTER'S exact inline detection (this file's first version got it wrong
// and corrupted /// doc blocks — that run was reverted via git checkout).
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

let merged = 0
for (const p of paths.sort()) {
	const rust = p.endsWith(".rs")
	const lines = readFileSync(p, "utf8").split("\n")
	// find the first code line — header comment runs stay multi-line
	let codeStart = lines.length
	for (let i = 0; i < lines.length; i++) {
		const t = lines[i].trim()
		const c = rust ? t.startsWith("//") : t.startsWith("#")
		if (t === "" || c) continue
		codeStart = i
		break
	}
	const out = []
	let i = 0
	let changed = false
	while (i < lines.length) {
		const t = lines[i].trim()
		// the LINTER'S detection: .rs — "//" but not "///" nor "//!";
		// .gd — "#" but not "##"
		const isInline = rust
			? t.startsWith("//") && !t.startsWith("///") && !t.startsWith("//!")
			: t.startsWith("#") && !t.startsWith("##")
		if (i < codeStart || !isInline) {
			out.push(lines[i])
			i++
			continue
		}
		// collect the whole run
		const run = []
		const start = i
		while (i < lines.length) {
			const t2 = lines[i].trim()
			const in2 = rust
				? t2.startsWith("//") && !t2.startsWith("///") && !t2.startsWith("//!")
				: t2.startsWith("#") && !t2.startsWith("##")
			if (in2) {
				run.push(rust ? t2.slice(2).trim() : t2.slice(1).trim())
				i++
			} else break
		}
		if (run.length >= 2) {
			changed = true
			merged++
			out.push((rust ? "// " : "# ") + run.join(" "))
		} else {
			out.push(lines[start])
		}
	}
	if (changed) writeFileSync(p, out.join("\n"))
}
console.log("merged runs:", merged)
