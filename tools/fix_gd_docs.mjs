// fix_gd_docs.mjs — one-off: moves the indented first-statement ## doc lines
// above their func lines (the CD50 law: ## sits above the func, not inside).
// Only touches funcs with no doc above but a ## as the first body line.
//   node tools/fix_gd_docs.mjs godot/scripts/a.gd godot/scripts/b.gd ...
import { readFileSync, writeFileSync } from "node:fs"

const files = process.argv.slice(2)
let moved = 0
for (const p of files) {
	const lines = readFileSync(p, "utf8").split("\n")
	const out = []
	let changed = false
	for (let i = 0; i < lines.length; i++) {
		const m = /^(\s*)func\s+(\w+)\(/.exec(lines[i])
		if (!m || i + 1 >= lines.length) {
			out.push(lines[i])
			continue
		}
		const next = lines[i + 1]
		const docMatch = /^\s*##\s*(.+)$/.exec(next)
		if (!docMatch) {
			out.push(lines[i])
			continue
		}
		// move the doc above the func
		out.push("## " + docMatch[1])
		out.push(lines[i])
		i += 1 // skip the old indented doc line
		changed = true
		moved++
	}
	if (changed) writeFileSync(p, out.join("\n"))
}
console.log("moved docs:", moved)
