import { readFileSync, writeFileSync } from "node:fs";

import { normalizeNpmPackageMetadata } from "./release-tools.mjs";

const packageJsonPath = process.argv[2] ?? "wasm/pkg/package.json";
const metadata = JSON.parse(readFileSync(packageJsonPath, "utf8"));
normalizeNpmPackageMetadata(metadata);
writeFileSync(packageJsonPath, `${JSON.stringify(metadata, null, 2)}\n`, "utf8");
console.log(`Normalized npm repository URL in ${packageJsonPath} for provenance.`);
