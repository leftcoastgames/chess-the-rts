// insert_docs.mjs — one-off: inserts hand-written one-liners above the
// linter-flagged items.  The (file, line, doc) table is built from the FRESH
// violation list (line numbers shift with every pass).  Pure insertions,
// descending per file.  Run once, then delete.
import { readFileSync, writeFileSync } from "node:fs"

// populated per run from tools/projectmap.mjs --check output
const DOCS = JSON.parse(readFileSync(process.argv[2], "utf8"))

let inserted = 0
for (const [f, table] of Object.entries(DOCS)) {
	const lines = readFileSync(f, "utf8").split("\n")
	const isRust = f.endsWith(".rs")
	const marker = isRust ? "/// " : "## "
	const targets = Object.entries(table)
		.map(([ln, doc]) => [Number(ln), doc])
		.sort((a, b) => b[0] - a[0]) // descending: insertions don't shift
	for (const [ln, doc] of targets) {
		lines.splice(ln - 1, 0, marker + doc)
		inserted++
	}
	writeFileSync(f, lines.join("\n"))
}
console.log("inserted docs:", inserted)
