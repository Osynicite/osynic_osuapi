export const CRATE_NAME = "osynic_osuapi";
export const WASM_PACKAGE_NAME = "osynic-osuapi";
export const NPM_PACKAGE_NAME = "@osynicite/osynic-osuapi";
export const RELEASE_REPO = "Osynicite/osynic_osuapi";
export const RELEASE_WORKFLOW = "publish.yml";
export const CANONICAL_REPOSITORY_URL = "https://github.com/Osynicite/osynic_osuapi";

const STABLE_VERSION = /^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)$/;
const COMMIT_SHA = /^[0-9a-f]{40}$/;
const NPM_FILES = [
  "osynic_osuapi.js",
  "osynic_osuapi_bg.js",
  "osynic_osuapi_bg.wasm",
  "osynic_osuapi.d.ts",
];

export function assertStableVersion(value) {
  const version = String(value ?? "").trim();
  if (!STABLE_VERSION.test(version)) {
    throw new Error(
      `Invalid release version "${value}". Use a stable version such as 0.1.6.`,
    );
  }
  return version;
}

function versionParts(version) {
  return assertStableVersion(version).split(".").map(Number);
}

export function compareStableVersions(left, right) {
  const a = versionParts(left);
  const b = versionParts(right);
  for (let index = 0; index < a.length; index += 1) {
    if (a[index] !== b[index]) {
      return a[index] < b[index] ? -1 : 1;
    }
  }
  return 0;
}

export function assertCommitSha(value) {
  const commit = String(value ?? "").trim();
  if (!COMMIT_SHA.test(commit)) {
    throw new Error(`Invalid commit SHA "${value}". Use a full 40-character lowercase SHA.`);
  }
  return commit;
}

export function extractReleaseNotes(changelog, version) {
  const expectedVersion = assertStableVersion(version);
  const lines = String(changelog).replace(/\r\n?/g, "\n").split("\n");
  const prefix = `## [${expectedVersion}] - `;
  const start = lines.findIndex(
    (line) =>
      line.startsWith(prefix) &&
      /^\d{4}-\d{2}-\d{2}$/.test(line.slice(prefix.length).trim()),
  );
  if (start === -1) {
    throw new Error(
      `CHANGELOG.md has no dated "## [${expectedVersion}] - YYYY-MM-DD" section.`,
    );
  }

  let end = start + 1;
  while (end < lines.length && !lines[end].startsWith("## ")) {
    end += 1;
  }
  const notes = lines.slice(start + 1, end).join("\n").trim();
  if (!notes) {
    throw new Error(`CHANGELOG.md section for ${expectedVersion} is empty.`);
  }
  return notes;
}

export function assertNpmPackageMetadata(metadata, version) {
  const expectedVersion = assertStableVersion(version);
  if (metadata.name !== NPM_PACKAGE_NAME) {
    throw new Error(
      `Unexpected npm package name "${metadata.name}"; expected "${NPM_PACKAGE_NAME}".`,
    );
  }
  if (metadata.version !== expectedVersion) {
    throw new Error(
      `npm package version "${metadata.version}" does not match requested version "${expectedVersion}".`,
    );
  }
  if (metadata.license !== "MIT") {
    throw new Error(`Unexpected npm package license "${metadata.license}".`);
  }
  const repositoryUrl = String(metadata.repository?.url ?? "");
  const normalizedRepositoryUrl = repositoryUrl
    .replace(/^git\+/, "")
    .replace(/\.git\/?$/, "")
    .replace(/\/$/, "");
  if (normalizedRepositoryUrl !== CANONICAL_REPOSITORY_URL) {
    throw new Error(
      `Unexpected npm repository URL "${repositoryUrl}"; expected "${CANONICAL_REPOSITORY_URL}" for provenance.`,
    );
  }
  const files = Array.isArray(metadata.files) ? metadata.files : [];
  for (const required of NPM_FILES) {
    if (!files.includes(required)) {
      throw new Error(`Generated npm package is missing "${required}" in files.`);
    }
  }
}

export function normalizeNpmPackageMetadata(metadata) {
  metadata.repository = {
    ...(metadata.repository ?? {}),
    type: "git",
    url: CANONICAL_REPOSITORY_URL,
  };
  return metadata;
}

export function parseTriggerArgs(args) {
  let version;
  let mode = "dry-run";
  let modeWasExplicit = false;
  let watch = false;
  let help = false;
  let releaseCommit = "";

  for (let index = 0; index < args.length; index += 1) {
    const arg = args[index];
    if (arg === "--help" || arg === "-h") {
      help = true;
      continue;
    }
    if (arg === "--watch") {
      watch = true;
      continue;
    }
    if (arg === "--dry-run" || arg === "--live") {
      const requestedMode = arg === "--live" ? "live" : "dry-run";
      if (modeWasExplicit && mode !== requestedMode) {
        throw new Error("--dry-run and --live cannot be combined.");
      }
      mode = requestedMode;
      modeWasExplicit = true;
      continue;
    }
    if (arg === "--commit" || arg.startsWith("--commit=")) {
      const value = arg === "--commit" ? args[index + 1] : arg.slice("--commit=".length);
      if (value === undefined || value.startsWith("-")) {
        throw new Error("--commit requires a full 40-character lowercase commit SHA.");
      }
      releaseCommit = assertCommitSha(value);
      if (arg === "--commit") {
        index += 1;
      }
      continue;
    }
    if (arg.startsWith("-")) {
      throw new Error(`Unknown option "${arg}". Run with --help for usage.`);
    }
    if (version !== undefined) {
      throw new Error(`Unexpected extra argument "${arg}".`);
    }
    version = arg;
  }

  if (help) {
    return { help: true };
  }
  if (version === undefined) {
    throw new Error("Missing release version. Example: node scripts/trigger-release.mjs 0.1.6");
  }

  return {
    help: false,
    version: assertStableVersion(version),
    live: mode === "live",
    dryRun: mode !== "live",
    watch,
    releaseCommit,
  };
}

export function buildWorkflowRunArgs({ version, dryRun, releaseCommit = "" }) {
  const expectedVersion = assertStableVersion(version);
  const args = [
    "workflow",
    "run",
    RELEASE_WORKFLOW,
    "--repo",
    RELEASE_REPO,
    "--ref",
    "master",
    "-f",
    `version=${expectedVersion}`,
    "-f",
    `dry_run=${dryRun ? "true" : "false"}`,
  ];
  if (releaseCommit) {
    args.push("-f", `release_commit=${assertCommitSha(releaseCommit)}`);
  }
  return args;
}
