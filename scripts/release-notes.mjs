import { readFileSync, writeFileSync } from "node:fs";

import { assertStableVersion, extractReleaseNotes } from "./release-tools.mjs";

const version = assertStableVersion(process.argv[2]);
const outputPath = process.argv[3];
const notes = extractReleaseNotes(readFileSync("CHANGELOG.md", "utf8"), version);

if (outputPath) {
  writeFileSync(outputPath, `${notes}\n`, "utf8");
} else {
  process.stdout.write(`${notes}\n`);
}
