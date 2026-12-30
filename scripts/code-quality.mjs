import { readdirSync, readFileSync, statSync } from "node:fs";
import { extname, join, relative, resolve } from "node:path";
import { spawnSync } from "node:child_process";

const ROOT = resolve(process.cwd());
const SOURCE_DIRS = [join(ROOT, "src"), join(ROOT, "src-tauri", "src")];
const ALLOWED_EXTS = new Set([".ts", ".tsx", ".rs"]);
const WINDOW_SIZE = 10;

function walk(dir, results = []) {
  for (const entry of readdirSync(dir)) {
    const full = join(dir, entry);
    const st = statSync(full);
    if (st.isDirectory()) {
      walk(full, results);
    } else if (ALLOWED_EXTS.has(extname(entry)) && !entry.endsWith(".test.ts")) {
      results.push(full);
    }
  }
  return results;
}

function normalizeLine(line) {
  return line.replace(/\s+/g, " ").trim();
}

function scanDuplicateBlocks() {
  const files = SOURCE_DIRS.flatMap((dir) => walk(dir));
  const seen = new Map();
  const duplicates = [];

  for (const file of files) {
    const rawLines = readFileSync(file, "utf8").split(/\r?\n/);
    const meaningful = [];
    for (let i = 0; i < rawLines.length; i++) {
      const norm = normalizeLine(rawLines[i]);
      if (
        norm.length >= 6 &&
        !norm.startsWith("//") &&
        !norm.startsWith("import ") &&
        !norm.startsWith("use ")
      ) {
        meaningful.push({ lineNo: i + 1, text: norm });
      }
    }

    for (let i = 0; i <= meaningful.length - WINDOW_SIZE; i++) {
      const slice = meaningful.slice(i, i + WINDOW_SIZE);
      const fingerprint = slice.map((item) => item.text).join("\n");
      const rel = relative(ROOT, file);
      const loc = `${rel}:${slice[0].lineNo}`;
      if (seen.has(fingerprint)) {
        const firstLoc = seen.get(fingerprint);
        if (!firstLoc.startsWith(`${rel}:`)) {
          duplicates.push({ first: firstLoc, second: loc });
        }
      } else {
        seen.set(fingerprint, loc);
      }
    }
  }

  return duplicates;
}

console.log("=== 1. Unused files, exports, functions, and dependencies (knip) ===");
const knipRun = spawnSync("npx knip", {
  stdio: "inherit",
  shell: true,
});

console.log("\n=== 2. Duplicate code block scan (src/ & src-tauri/src/) ===");
const duplicates = scanDuplicateBlocks();
if (duplicates.length === 0) {
  console.log("PASS: No cross-file duplicate code blocks found.");
} else {
  const uniquePairs = new Set();
  for (const dup of duplicates) {
    const key = `${dup.first} <-> ${dup.second}`;
    if (!uniquePairs.has(key)) {
      uniquePairs.add(key);
      console.warn(`WARN: Potential duplicate block: ${dup.first} and ${dup.second}`);
    }
  }
}

if (knipRun.status !== 0) {
  process.exit(knipRun.status ?? 1);
}
