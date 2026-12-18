#!/usr/bin/env node
import { execFileSync, spawnSync } from "node:child_process";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

import {
  RELEASE_REPO,
  buildWorkflowRunArgs,
  parseTriggerArgs,
} from "./release-tools.mjs";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const usage = [
  "Usage: node scripts/trigger-release.mjs <version> [--live] [--watch] [--commit <sha>]",
  "",
  "  <version>   Exact stable SemVer already committed to master (for example 0.1.6).",
  "  (default)   Dispatch dry_run=true: validate and build only; never publishes.",
  "  --live      Dispatch dry_run=false. A release-environment Reviewer must still approve.",
  "  --watch     Follow the workflow run after dispatching (may wait for approval).",
  "  --commit    Resume an interrupted release from a full commit SHA that is an ancestor of master.",
  "  --help      Show this message.",
].join("\n");

function fail(message, code = 1) {
  console.error(`error: ${message}`);
  process.exit(code);
}

let options;
try {
  options = parseTriggerArgs(process.argv.slice(2));
} catch (error) {
  console.error(`error: ${error.message}`);
  console.error(usage);
  process.exit(2);
}
if (options.help) {
  console.log(usage);
  process.exit(0);
}

function git(...args) {
  return execFileSync("git", args, {
    cwd: root,
    encoding: "utf8",
    stdio: ["ignore", "pipe", "pipe"],
  }).trim();
}

if (git("status", "--porcelain") !== "") {
  fail("working tree is not clean. Commit or stash changes before triggering a release.");
}

const branch = git("branch", "--show-current");
if (branch !== "master") {
  fail(`current branch is "${branch || "(detached)"}"; releases must be dispatched from master.`);
}

try {
  execFileSync("git", ["fetch", "origin", "master"], {
    cwd: root,
    stdio: "ignore",
  });
} catch {
  fail("git fetch origin master failed; verify network access and your Git credentials.");
}

const head = git("rev-parse", "HEAD");
const remoteHead = git("rev-parse", "origin/master");
if (head !== remoteHead) {
  fail(
    "local master is not synchronized with origin/master. Run `git pull --ff-only origin master` or push your commits first.",
  );
}

let targetLabel = "master";
if (options.releaseCommit) {
  try {
    git("cat-file", "-e", `${options.releaseCommit}^{commit}`);
    git("merge-base", "--is-ancestor", options.releaseCommit, "origin/master");
  } catch {
    fail(
      `release commit ${options.releaseCommit} is not an ancestor commit available in this clone.`,
    );
  }
  targetLabel = options.releaseCommit;
  console.log(`Resuming from release commit ${options.releaseCommit}; the workflow will verify it.`);
} else {
  console.log(`Verifying version ${options.version} against the local workspace and CHANGELOG...`);
  try {
    execFileSync(
      process.execPath,
      [join(root, "scripts", "verify-release.mjs"), options.version],
      { cwd: root, stdio: "inherit" },
    );
  } catch {
    fail(`version ${options.version} does not match this checkout's prepared release metadata.`);
  }
}

function findGh() {
  const candidates = [
    process.env.GH,
    process.platform === "win32" ? "C:\\Program Files\\GitHub CLI\\gh.exe" : undefined,
    "gh",
  ].filter(Boolean);
  for (const candidate of candidates) {
    const probe = spawnSync(candidate, ["--version"], { stdio: "ignore" });
    if (probe.status === 0) {
      return candidate;
    }
  }
  fail("GitHub CLI (gh) was not found. Install it and run `gh auth status` first.");
}

const gh = findGh();
const mode = options.live ? "LIVE publication request" : "dry-run only";
console.log(`Dispatching ${RELEASE_REPO} publish.yml for ${targetLabel} (${mode})...`);

let output;
try {
  output = execFileSync(gh, buildWorkflowRunArgs(options), {
    cwd: root,
    encoding: "utf8",
    stdio: ["ignore", "pipe", "pipe"],
  });
} catch (error) {
  const stderr = error.stderr?.toString().trim();
  fail(stderr || "gh workflow run failed. Check `gh auth status` and repository workflow permissions.");
}

const url = output
  .split(/\s+/)
  .find((part) => /^https?:\/\//.test(part));
console.log(output.trim());
if (!url) {
  console.log("Workflow dispatch was accepted. Open the repository Actions page to find the run.");
} else if (options.live) {
  console.log(
    "\nLIVE release requested. It cannot publish until the configured Reviewer approves the `release` environment in GitHub Actions. This script never approves on your behalf.",
  );
  console.log(`Open: ${url}`);
} else {
  console.log("\nDry-run only: no registry writes, no Tag, and no GitHub Release will be created.");
  console.log(`Open: ${url}`);
}

if (options.watch) {
  const match = url?.match(/\/runs\/(\d+)/);
  if (!match) {
    fail("--watch was requested, but the workflow run id could not be determined from gh output.");
  }
  console.log(`\nWatching run ${match[1]}...`);
  const watched = spawnSync(
    gh,
    ["run", "watch", match[1], "--repo", RELEASE_REPO, "--exit-status", "--interval", "10"],
    { cwd: root, stdio: "inherit" },
  );
  process.exit(watched.status ?? 1);
}
