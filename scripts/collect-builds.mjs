import { copyFileSync, existsSync, mkdirSync, readdirSync } from "node:fs";
import { dirname, extname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const currentDir = dirname(fileURLToPath(import.meta.url));
const projectRoot = resolve(currentDir, "..");
const bundleRoot = join(projectRoot, "src-tauri", "target", "release", "bundle");
const outputDir = join(projectRoot, "builds");

const sources = [
  { dir: join(bundleRoot, "nsis"), ext: ".exe" },
  { dir: join(bundleRoot, "msi"), ext: ".msi" },
];

const foundFiles = [];

for (const source of sources) {
  if (!existsSync(source.dir)) {
    continue;
  }

  const entries = readdirSync(source.dir, { withFileTypes: true });
  for (const entry of entries) {
    if (entry.isFile() && extname(entry.name).toLowerCase() === source.ext) {
      foundFiles.push({
        name: entry.name,
        fullPath: join(source.dir, entry.name),
      });
    }
  }
}

if (foundFiles.length === 0) {
  console.error(
    "No Windows installers (.exe or .msi) were found under src-tauri/target/release/bundle/.",
  );
  console.error("Make sure `tauri build` completed successfully before running this script.");
  process.exit(1);
}

mkdirSync(outputDir, { recursive: true });

console.log(`Copying ${foundFiles.length} installer(s) to ${outputDir}:`);
for (const file of foundFiles) {
  const destination = join(outputDir, file.name);
  copyFileSync(file.fullPath, destination);
  console.log(`  - ${file.name}`);
}
