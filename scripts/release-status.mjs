import { execFileSync } from "node:child_process";
import { appendFileSync } from "node:fs";

import {
  CRATE_NAME,
  NPM_PACKAGE_NAME,
  assertStableVersion,
  compareStableVersions,
} from "./release-tools.mjs";

const version = assertStableVersion(process.argv[2]);
const requirePublished = process.argv.includes("--require-published");
const headers = {
  Accept: "application/json",
  "User-Agent": "osynic-osuapi-release-check",
};

async function responseStatus(url) {
  const response = await fetch(url, { headers });
  if (response.status === 404) {
    return { exists: false, body: null };
  }
  if (!response.ok) {
    throw new Error(`GET ${url} failed with HTTP ${response.status}.`);
  }
  return { exists: true, body: await response.json() };
}

const crateUrl = `https://crates.io/api/v1/crates/${CRATE_NAME}/${version}`;
const npmMetadataUrl = `https://registry.npmjs.org/${encodeURIComponent(NPM_PACKAGE_NAME)}`;
const [crateResult, npmResult] = await Promise.all([
  responseStatus(crateUrl),
  responseStatus(npmMetadataUrl),
]);

const crateExists = crateResult.exists;
const npmMetadata = npmResult.body ?? {};
const npmExists = Boolean(npmMetadata.versions?.[version]);
const npmLatest = npmMetadata["dist-tags"]?.latest ?? null;

const tagRef = `refs/tags/v${version}`;
const remoteTag = execFileSync("git", ["ls-remote", "--tags", "origin", tagRef], {
  encoding: "utf8",
}).trim();
const tagExists = remoteTag.length > 0;

if (tagExists && !(crateExists && npmExists)) {
  throw new Error(
    `Tag ${tagRef} already exists but the release is not present in both registries; refusing to continue.`,
  );
}

if (
  !npmExists &&
  npmLatest &&
  /^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)$/.test(npmLatest) &&
  compareStableVersions(version, npmLatest) < 0
) {
  throw new Error(
    `Requested npm version ${version} is lower than the current latest ${npmLatest}; publish a newer version instead.`,
  );
}

if (requirePublished && !(crateExists && npmExists)) {
  throw new Error(
    `Release ${version} is not present in both crates.io and npm (crate=${crateExists}, npm=${npmExists}).`,
  );
}

const result = {
  crate_exists: crateExists,
  npm_exists: npmExists,
  tag_exists: tagExists,
  npm_latest: npmLatest ?? "",
};
console.log(JSON.stringify({ version, ...result }));

if (process.env.GITHUB_OUTPUT) {
  const lines = Object.entries(result)
    .map(([key, value]) => `${key}=${value}`)
    .join("\n");
  appendFileSync(process.env.GITHUB_OUTPUT, `${lines}\n`);
}
