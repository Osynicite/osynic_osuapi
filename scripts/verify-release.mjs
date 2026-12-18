import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { join } from "node:path";

import {
  CRATE_NAME,
  WASM_PACKAGE_NAME,
  assertNpmPackageMetadata,
  assertStableVersion,
  extractReleaseNotes,
} from "./release-tools.mjs";

const args = process.argv.slice(2);
const version = assertStableVersion(args[0]);
const root = process.cwd();

const metadata = JSON.parse(
  execFileSync(
    "cargo",
    ["metadata", "--format-version", "1", "--no-deps", "--locked"],
    { encoding: "utf8", maxBuffer: 16 * 1024 * 1024 },
  ),
);

for (const packageName of [CRATE_NAME, WASM_PACKAGE_NAME]) {
  const pkg = metadata.packages.find((candidate) => candidate.name === packageName);
  if (!pkg) {
    throw new Error(`Cargo workspace does not contain package "${packageName}".`);
  }
  if (pkg.version !== version) {
    throw new Error(
      `Cargo package "${packageName}" is ${pkg.version}; requested release is ${version}.`,
    );
  }
}

const changelog = readFileSync(join(root, "CHANGELOG.md"), "utf8");
const notes = extractReleaseNotes(changelog, version);
console.log(
  `Cargo workspace and CHANGELOG.md match ${version} (${notes.split("\n").length} changelog lines).`,
);

const npmPackageIndex = args.indexOf("--npm-package");
if (npmPackageIndex !== -1) {
  const packageJsonPath = args[npmPackageIndex + 1];
  if (!packageJsonPath) {
    throw new Error("--npm-package requires a path to the generated package.json.");
  }
  const npmPackage = JSON.parse(readFileSync(packageJsonPath, "utf8"));
  assertNpmPackageMetadata(npmPackage, version);
  console.log(`Generated npm package metadata is valid for ${npmPackage.name}@${version}.`);
}
