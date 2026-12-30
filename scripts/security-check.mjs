import { readdirSync, readFileSync, statSync } from "node:fs";
import { extname, join, relative, resolve } from "node:path";
import { spawnSync } from "node:child_process";

const ROOT = resolve(process.cwd());
const IGNORE_DIRS = new Set(["node_modules", "dist", "target", "builds", ".git", "gen"]);
const BINARY_EXTS = new Set([".png", ".ico", ".icns", ".exe", ".msi", ".lock"]);

const SECURITY_PATTERNS = [
  { name: "dangerouslySetInnerHTML", regex: /dangerouslySetInnerHTML/ },
  { name: "direct innerHTML assignment", regex: /\.innerHTML\s*=/ },
  { name: "hardcoded private key header", regex: /-----BEGIN [A-Z ]*PRIVATE KEY-----/ },
  { name: "hardcoded GitHub PAT", regex: /ghp_[A-Za-z0-9]{20,}/ },
  { name: "em-dash or en-dash character", regex: /[\u2013\u2014]/ },
];

function walk(dir, results = []) {
  for (const entry of readdirSync(dir)) {
    if (IGNORE_DIRS.has(entry)) {
      continue;
    }
    const full = join(dir, entry);
    const st = statSync(full);
    if (st.isDirectory()) {
      walk(full, results);
    } else if (!BINARY_EXTS.has(extname(entry).toLowerCase())) {
      results.push(full);
    }
  }
  return results;
}

console.log("=== 1. NPM dependency vulnerability audit ===");
const npmAudit = spawnSync("npm audit --audit-level=moderate", {
  stdio: "inherit",
  shell: true,
});

console.log("\n=== 2. Static security & repository policy scan ===");
const files = walk(ROOT);
const findings = [];
for (const file of files) {
  const rel = relative(ROOT, file);
  if (rel.replace(/\\/g, "/") === "scripts/security-check.mjs") {
    continue;
  }
  const content = readFileSync(file, "utf8");
  for (const rule of SECURITY_PATTERNS) {
    if (rule.regex.test(content)) {
      findings.push({ file: rel, rule: rule.name });
    }
  }
}

if (findings.length === 0) {
  console.log(`PASS: Scanned ${files.length} files with 0 security or policy findings.`);
} else {
  for (const item of findings) {
    console.error(`FAIL: [${item.rule}] in ${item.file}`);
  }
}

console.log("\n=== 3. Optional Cargo advisory audit ===");
const cargoAuditCheck = spawnSync("cargo audit --version", {
  stdio: "pipe",
  shell: true,
});
let cargoAuditFailed = false;
if (cargoAuditCheck.status === 0) {
  const cargoAudit = spawnSync("cargo audit --file src-tauri/Cargo.lock", {
    stdio: "inherit",
    shell: true,
  });
  cargoAuditFailed = cargoAudit.status !== 0;
} else {
  console.log("INFO: cargo-audit is not installed (optional: cargo install cargo-audit).");
}

if (npmAudit.status !== 0 || findings.length > 0 || cargoAuditFailed) {
  process.exit(1);
}
