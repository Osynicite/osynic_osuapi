import assert from "node:assert/strict";
import test from "node:test";

import {
  NPM_PACKAGE_NAME,
  assertNpmPackageMetadata,
  assertStableVersion,
  assertCommitSha,
  buildWorkflowRunArgs,
  compareStableVersions,
  extractReleaseNotes,
  normalizeNpmPackageMetadata,
  parseTriggerArgs,
} from "./release-tools.mjs";

test("accepts stable SemVer release versions only", () => {
  assert.equal(assertStableVersion("0.1.6"), "0.1.6");
  assert.equal(assertStableVersion("1.0.0"), "1.0.0");
  for (const invalid of ["", "v0.1.6", "0.1", "0.1.6-rc.1", "01.2.3"]) {
    assert.throws(() => assertStableVersion(invalid), /Invalid release version/);
  }
});

test("orders stable versions numerically", () => {
  assert.equal(compareStableVersions("0.1.6", "0.1.5"), 1);
  assert.equal(compareStableVersions("0.2.0", "0.10.0"), -1);
  assert.equal(compareStableVersions("1.2.3", "1.2.3"), 0);
});

test("extracts the dated changelog section for the requested version", () => {
  const changelog = [
    "# Change Log",
    "",
    "## [Unreleased]",
    "",
    "- not released yet",
    "",
    "## [0.1.6] - 2026-12-18",
    "",
    "### Fixed",
    "- a bug",
    "",
    "## [0.1.5] - 2026-04-08",
    "",
    "- previous release",
  ].join("\n");

  const notes = extractReleaseNotes(changelog, "0.1.6");
  assert.match(notes, /### Fixed/);
  assert.match(notes, /- a bug/);
  assert.doesNotMatch(notes, /previous release/);
  assert.throws(() => extractReleaseNotes(changelog, "0.1.7"), /no dated/);
});

test("validates generated npm package metadata", () => {
  const metadata = {
    name: NPM_PACKAGE_NAME,
    version: "0.1.6",
    license: "MIT",
    repository: { url: "https://github.com/Osynicite/osynic_osuapi" },
    files: [
      "osynic_osuapi_bg.wasm",
      "osynic_osuapi.js",
      "osynic_osuapi_bg.js",
      "osynic_osuapi.d.ts",
    ],
  };
  assert.doesNotThrow(() => assertNpmPackageMetadata(metadata, "0.1.6"));
  assert.throws(
    () =>
      assertNpmPackageMetadata(
        {
          ...metadata,
          repository: { url: "https://github.com/osynicite/osynic_osuapi" },
        },
        "0.1.6",
      ),
    /Unexpected npm repository URL/,
  );
  assert.throws(
    () => assertNpmPackageMetadata({ ...metadata, version: "0.1.5" }, "0.1.6"),
    /does not match/,
  );
  assert.throws(
    () => assertNpmPackageMetadata({ ...metadata, files: [] }, "0.1.6"),
    /missing "osynic_osuapi.js"/,
  );
});

test("normalizes generated npm repository metadata to the canonical casing", () => {
  const normalized = normalizeNpmPackageMetadata({
    repository: { type: "git", url: "https://github.com/osynicite/osynic_osuapi" },
  });
  assert.deepEqual(normalized.repository, {
    type: "git",
    url: "https://github.com/Osynicite/osynic_osuapi",
  });
});

test("manual trigger defaults to dry-run and requires --live to publish", () => {
  assert.deepEqual(parseTriggerArgs(["0.1.6"]), {
    help: false,
    version: "0.1.6",
    live: false,
    dryRun: true,
    watch: false,
    releaseCommit: "",
  });
  assert.deepEqual(parseTriggerArgs(["0.1.6", "--live", "--watch"]), {
    help: false,
    version: "0.1.6",
    live: true,
    dryRun: false,
    watch: true,
    releaseCommit: "",
  });
  assert.deepEqual(parseTriggerArgs(["--help"]), { help: true });
  assert.throws(() => parseTriggerArgs([]), /Missing release version/);
  assert.throws(() => parseTriggerArgs(["0.1.6", "--dry-run", "--live"]), /cannot be combined/);
  assert.throws(() => parseTriggerArgs(["0.1.6", "--unknown"]), /Unknown option/);
  assert.throws(() => parseTriggerArgs(["0.1.6", "0.1.7"]), /Unexpected extra argument/);
  assert.throws(() => parseTriggerArgs(["v0.1.6"]), /Invalid release version/);
});

test("builds the gh workflow dispatch arguments from validated options", () => {
  const resumeCommit = "ba756665ca5ffe4279e370586ab3dd141700d0c5";
  assert.deepEqual(
    buildWorkflowRunArgs({ version: "0.1.6", dryRun: true }),
    [
      "workflow",
      "run",
      "publish.yml",
      "--repo",
      "Osynicite/osynic_osuapi",
      "--ref",
      "master",
      "-f",
      "version=0.1.6",
      "-f",
      "dry_run=true",
    ],
  );
  assert.equal(
    buildWorkflowRunArgs({ version: "0.1.6", dryRun: false }).at(-1),
    "dry_run=false",
  );
  assert.deepEqual(parseTriggerArgs(["0.1.6", "--commit", resumeCommit]), {
    help: false,
    version: "0.1.6",
    live: false,
    dryRun: true,
    watch: false,
    releaseCommit: resumeCommit,
  });
  assert.deepEqual(
    buildWorkflowRunArgs({ version: "0.1.6", dryRun: false, releaseCommit: resumeCommit }).slice(-2),
    ["-f", `release_commit=${resumeCommit}`],
  );
  assert.equal(assertCommitSha(resumeCommit), resumeCommit);
  assert.throws(() => parseTriggerArgs(["0.1.6", "--commit", "not-a-sha"]), /Invalid commit SHA/);
  assert.throws(() => parseTriggerArgs(["0.1.6", "--commit"]), /requires a full/);
});
