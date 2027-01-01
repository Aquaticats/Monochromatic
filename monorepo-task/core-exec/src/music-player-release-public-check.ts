#!/usr/bin/env node

/**
 The last job of `.github/workflows/music-player-release.yml`: after the release is public and the Flatpak repository is
 published, tries the release as a stranger would and reports in plain words what is wrong and what to do when a check
 fails. The job cannot retract the release, so it never tries to fix one: it names each failure and points at the
 runbook's rule for a published entry with missing or wrong files.

 It checks:
 - every file the release publishes, downloaded from its public address without a token, its set compared with the
   version's platforms, its bytes compared with `SHA256SUMS`, and each file's attestation with `gh attestation verify`;
 - the Linux x64 program's `--version`;
 - the Flatpak installed from the player's own repository with the command the README gives, into a throwaway
   installation, comparing its version and signing key, starting it with `--version` and once on a headless compositor;
 - the help page the app opens at the tag, the package's READMEs at the tag and the version's changelog entry.

 Reads `VERSION`, `TAG`, `REPO` (in `owner/name` form) and `RUNNER_TEMP` from the environment. `GH_TOKEN` comes from
 the job environment and is read by `gh`. Imports only `node:` modules and sibling files that do, because the job runs
 this before any workspace dependency is installed.

 @example
 ```bash
 VERSION=0.2.0 TAG=music-player-v0.2.0 REPO=Aquaticats/Monochromatic \
   node package/monorepo-task/core-exec/src/music-player-release-public-check.ts
 ```
 */

import {
  mkdir,
  rm,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  requiredEnvironment,
  runStep,
  say,
  StepExitError,
} from './github-actions-step-support.ts';
import {
  checkFlatpakFromRepository,
} from './music-player-release-public-flatpak.ts';
import {
  checkLinuxX64Program,
} from './music-player-release-public-linux-program.ts';
import {
  checkTagPages,
} from './music-player-release-public-pages.ts';
import {
  checkReleaseFiles,
} from './music-player-release-public-release-files.ts';
import {
  type ReleaseCheckFailure,
  reportReleaseCheckFailures,
} from './music-player-release-public-result.ts';

/**
 Folder name the check works in under the runner's temporary folder.
 */
const WORK_FOLDER_NAME = 'music-player-public-release-check';

/**
 Runs the whole published-release check.

 @throws {@link StepExitError} With status 1 when any check failed, after the report was printed

 @example
 ```ts
 await checkPublishedRelease();
 ```
 */
async function checkPublishedRelease(): Promise<void> {
  /**
   Product version the release publishes.
   */
  const version = requiredEnvironment('VERSION',);
  /**
   Public release tag.
   */
  const tag = requiredEnvironment('TAG',);
  /**
   Repository in `owner/name` form.
   */
  const repo = requiredEnvironment('REPO',);
  /**
   The runner's temporary folder.
   */
  const runnerTemp = requiredEnvironment('RUNNER_TEMP',);
  /**
   Scratch folder of this check.
   */
  const workDir = join(
    runnerTemp,
    WORK_FOLDER_NAME,
  );
  await rm(
    workDir,
    {
      recursive: true,
      force: true,
    },
  );
  await mkdir(
    workDir,
    { recursive: true, },
  );
  /**
   Every failure the checks collected.
   */
  const failures: ReleaseCheckFailure[] = [];
  say(`Checking the public release ${tag} of ${repo} for version ${version}`,);
  /**
   Folder the release files were downloaded into.
   */
  const downloads = await checkReleaseFiles({
    repo,
    tag,
    workDir,
    failures,
  },);
  await checkLinuxX64Program({
    version,
    downloads,
    workDir,
    failures,
  },);
  await checkFlatpakFromRepository({
    version,
    workDir,
    failures,
  },);
  await checkTagPages({
    repo,
    tag,
    version,
    workDir,
    failures,
  },);
  if (failures.length > 0) {
    reportReleaseCheckFailures({
      tag,
      failures,
    },);
    throw new StepExitError(1,);
  }
  say(`The public release ${tag} passed its own checks with no failures.`,);
}

await runStep(checkPublishedRelease,);
