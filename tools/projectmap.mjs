// projectmap.mjs — the house-style linter + the project map generator.
// Parses the comment law (CONVENTIONS §3): 3-line module headers, one-line
// doc above every public item / func, inline comment runs of at most one
// line.  STRICT: violations exit 1 and the map is not written.
//   node tools/projectmap.mjs            → lint + write docs/PROJECT_MAP.md
//   node tools/projectmap.mjs --check    → lint + verify the map is fresh
import { readdirSync, readFileSync, writeFileSync, mkdirSync } from "node:fs"
import { join, relative } from "node:path"

const ROOT = process.cwd().replace(/\\/g, "/")
const MODULE_LINES = 3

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

const rustPaths = []
walk("crates", [".rs"], rustPaths)
const gdPaths = []
walk("godot", [".gd"], gdPaths)
const paths = [...rustPaths.sort(), ...gdPaths.sort()]

// ---------- the rust parser ----------

function parseRust(path, rel) {
	const lines = readFileSync(path, "utf8").split("\n")
	const violations = []
	const items = []

	// module law: the //! header (exactly three) may follow leading #![...] inner attributes
	let head = 0
	while (head < 4 && /^\s*#!\[/m.test(lines[head] ?? "")) head++
	if (!/^\/\/!/.test(lines[head] ?? "") || !/^\/\/!/.test(lines[head + 1] ?? "") || !/^\/\/!/.test(lines[head + 2] ?? "") || /^\/\/!/.test(lines[head + 3] ?? "")) {
		violations.push(`${rel}:${head + 1} — module header must be exactly ${MODULE_LINES} //! lines`)
	}

	// first code line: where inline (//) comments stop being "file header"
	let codeStart = lines.length
	for (let i = 0; i < lines.length; i++) {
		const t = lines[i].trim()
		if (t === "" || t.startsWith("//!") || t.startsWith("///") || t.startsWith("//")) continue
		codeStart = i
		break
	}

	const isDoc = (s) => /^\/\/\/\s*\S/.test(s.trim())

	for (let i = 0; i < lines.length; i++) {
		const m = /^\s*pub (fn|struct|enum)\s+(\w+)/.exec(lines[i])
		if (!m) continue
		/// walk up over attribute lines (#[]), the doc sits above them
		let j = i - 1
		while (j >= 0 && /^\s*#\[/m.test(lines[j])) j--
		const prev = (lines[j] ?? "").trim()
		if (!isDoc(prev)) {
			violations.push(`${rel}:${i + 1} — pub ${m[1]} ${m[2]} has no one-liner`)
		}
		items.push({ name: `${m[1]} ${m[2]}`, params: "", doc: prev.replace(/^\/\/\/\s*/, ""), line: i + 1 })
	}

	for (let i = codeStart; i < lines.length; i++) {
		const t = lines[i].trim()
		const isInline = t.startsWith("//") && !t.startsWith("///") && !t.startsWith("//!")
		if (!isInline) {
			continue
		}
		let run = 0
		let j = i
		let isLicense = false
		while (j < lines.length) {
			const t2 = lines[j].trim()
			if (t2.startsWith("//") && !t2.startsWith("///") && !t2.startsWith("//!") && !t2.startsWith("//==")) {
				/// license notices are multi-line by legal nature — exempt
				if (/Copyright|Licensed under|netlib|Permission to use|Apache License/i.test(t2)) isLicense = true
				run++
				j++
			} else break
		}
		if (run >= 2 && !isLicense) violations.push(`${rel}:${i + 1} — inline comment run of ${run} lines (one line max)`)
		i = j
	}

	return { rel, doc: lines.slice(0, MODULE_LINES).map((s) => s.replace(/^\/\/!\s?/, "")), items, violations }
}

// ---------- the gdscript parser ----------

function parseGd(path, rel) {
	const lines = readFileSync(path, "utf8").split("\n")
	const violations = []
	const items = []

	if (!/^##/.test(lines[0] ?? "") || !/^##/.test(lines[1] ?? "") || !/^##/.test(lines[2] ?? "") || /^##/.test(lines[3] ?? "")) {
		violations.push(`${rel}:1 — module header must be exactly ${MODULE_LINES} ## lines`)
	}

	let codeStart = lines.length
	for (let i = 0; i < lines.length; i++) {
		const t = lines[i].trim()
		if (t === "" || t.startsWith("##") || t.startsWith("#")) continue
		codeStart = i
		break
	}

	const isDoc = (s) => /^##\s*\S/.test(s.trim())

	for (let i = 0; i < lines.length; i++) {
		const m = /^\s*func\s+(\w+)\(/.exec(lines[i])
		if (!m) continue
		const prev = (lines[i - 1] ?? "").trim()
		if (!isDoc(prev)) {
			violations.push(`${rel}:${i + 1} — func ${m[1]} has no one-liner`)
		}
		items.push({ name: m[1], params: signatureParams(lines[i]), doc: prev.replace(/^##\s*/, ""), line: i + 1 })
	}

	// inline law: # runs (not ##) after the first code line
	let i = codeStart
	while (i < lines.length) {
		const t = lines[i].trim()
		const isInline = t.startsWith("#") && !t.startsWith("##")
		if (!isInline) {
			i++
			continue
		}
		let run = 0
		let j = i
		while (j < lines.length) {
			const t2 = lines[j].trim()
			if (t2.startsWith("#") && !t2.startsWith("##")) {
				run++
				j++
			} else break
		}
		if (run >= 2) violations.push(`${rel}:${i + 1} — inline comment run of ${run} lines (one line max)`)
		i = j
	}

	return { rel, doc: lines.slice(0, MODULE_LINES).map((s) => s.replace(/^##\s?/, "")), items, violations }
}

function signatureParams(line) {
	const open = line.indexOf("(")
	if (open === -1) return ""
	const close = line.indexOf(")", open)
	if (close === -1) return "…"
	return line.slice(open + 1, close).replace(/\s+/g, " ").trim()
}

// ---------- lint + render + main ----------

const modules = []
const violations = []
for (const p of paths) {
	const rel = relative(ROOT, p)
	const parsed = p.endsWith(".rs") ? parseRust(p, rel) : parseGd(p, rel)
	modules.push(parsed)
	violations.push(...parsed.violations)
}

function renderMap(mods) {
	const out = [
		"# Project Map — generated module map",
		"",
		"> GENERATED by `tools/projectmap.mjs` (in check.sh) — do not hand-edit.",
		"> The comment law is CONVENTIONS §3; every public item and func carries",
		"> a one-line purpose, with its location — the agentic quick reference.",
		"",
	]
	for (const m of mods) {
		out.push(`## ${m.rel}`, "")
		for (const d of m.doc) out.push(d)
		out.push("")
		for (const it of m.items) {
			out.push(`- \`${it.name}${it.params ? "(" + it.params + ")" : ""}\` — ${it.doc} — ${m.rel}:${it.line}`)
		}
		out.push("")
	}
	return out.join("\n")
}

const mapContent = renderMap(modules)
const checkMode = process.argv.includes("--check")

if (violations.length > 0) {
	console.error(`projectmap: ${violations.length} comment-law violation(s) — map NOT written:`)
	for (const v of violations) console.error(`  - ${v}`)
	process.exit(1)
}

const existing = (() => {
	try {
		return readFileSync("docs/PROJECT_MAP.md", "utf8")
	} catch {
		return null
	}
})()

if (checkMode) {
	if (existing !== mapContent) {
		console.error("projectmap: docs/PROJECT_MAP.md is stale — regenerate (node tools/projectmap.mjs)")
		process.exit(1)
	}
	console.log(`projectmap: check OK — ${modules.length} modules, map fresh`)
	process.exit(0)
}

mkdirSync("docs", { recursive: true })
writeFileSync("docs/PROJECT_MAP.md", mapContent)
console.log(`projectmap: wrote docs/PROJECT_MAP.md — ${modules.length} modules, ${paths.length} files`)
