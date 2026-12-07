// Sets the app version in the three files that carry it, so a release tag can match them.
// Usage: pnpm version:set 0.2.0
import { readFileSync, writeFileSync } from "node:fs";

const version = process.argv[2]?.replace(/^v/, "");
if (!version || !/^\d+\.\d+\.\d+(-[0-9A-Za-z.]+)?$/.test(version)) {
  console.error("Give a version like 0.2.0 or 0.2.0-beta.1");
  process.exit(1);
}

/** Replaces the first match only, so nothing else in the file changes. */
function edit(path, pattern, replacement) {
  const before = readFileSync(path, "utf8");
  if (!pattern.test(before)) throw new Error(`No version found in ${path}`);
  writeFileSync(path, before.replace(pattern, replacement));
  console.log(`updated ${path}`);
}

edit("package.json", /("version":\s*")[^"]+(")/, `$1${version}$2`);
edit("src-tauri/tauri.conf.json", /("version":\s*")[^"]+(")/, `$1${version}$2`);
edit("src-tauri/Cargo.toml", /^(version = ")[^"]+(")/m, `$1${version}$2`);

console.log(`\nNext: cargo build (refreshes Cargo.lock), commit, then:\n  git tag v${version}\n  git push origin main v${version}`);
