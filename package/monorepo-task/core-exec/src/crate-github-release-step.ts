#!/usr/bin/env node

/**
 The step program of the release job of `.github/workflows/cargo-publish.yml`, one subcommand per step:

 - `refuse-unready`: the gates the release must have passed, the crate's tests, its own publish job and its speed check.
 - `checksums`: every archive of the release is there and nothing else is, and the checksums file lists them.
 - `create`: the GitHub release, with every file in one call, because a release here cannot be added to afterwards.

 Each reads the job's matrix entry from `LEG` and the downloaded archives from `ASSETS`. `refuse-unready` also reads
 `SPEED_CHECK_RESULT`, `PUBLISHED` and `TESTED`, the folders the records of the publish job and of the test job were
 downloaded into; `create` reads `SHA` and `REPO`, and `gh` reads `GH_TOKEN`.

 @example
 ```bash
 node package/monorepo-task/core-exec/src/crate-github-release-step.ts checksums
 ```
 */

import {
  readdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  failWith,
  pathFacts,
  requiredEnvironment,
  runProgram,
  runProgramOrEnd,
  runStep,
  say,
  sayOnStandardError,
  StepExitError,
} from './github-actions-step-support.ts';
import { apiHoldsVersion, } from './crate-publish-registry.ts';
import {
  releaseBranchOfRun,
  requirePublishedFromRunCommit,
  requireReleaseBranchAtRunCommit,
} from './crate-release-source-checks.ts';
import {
  legFlag,
  legList,
  legText,
  readLeg,
} from './crate-release-leg.ts';
import {
  requireSpeedRecord,
  requireTestedRecord,
} from './crate-tested-record.ts';

/**
 The names in the folder of downloaded archives, hidden ones left out as a shell glob leaves them, in name order.

 @param folder - The folder

 @returns The names

 @example
 ```ts
 await assetNames('assets',);
 ```
 */
async function assetNames(folder: string,): Promise<readonly string[]> {
  return (await readdir(folder,))
    .filter(function isVisible(name,) {
      return !name.startsWith('.',);
    },)
    .toSorted();
}

/**
 The subcommands of this program.
 */
const STEPS: Readonly<Record<string, () => Promise<void>>> = {
  'refuse-unready': async function refuseUnready() {
    /**
     The job's facts.
     */
    const leg = readLeg();
    /**
     Crate to release.
     */
    const crate = legText({
      leg,
      key: 'crate',
    },);
    await requireTestedRecord({
      leg,
      deed: 'released',
    },);
    await requireSpeedRecord({
      leg,
      deed: 'released',
    },);
    /**
     Speed check the release waits for, empty for none.
     */
    const speedCheck = legText({
      leg,
      key: 'speedCheck',
    },);
    /**
     How that check ended in this run.
     */
    const result = process.env
      .SPEED_CHECK_RESULT
      ?? '';
    if ((speedCheck !== '') && (result !== 'success'))
      failWith({
        message: `::error::${crate} is released only after the speed check ${speedCheck} passed in this run, and its job ended ${JSON.stringify(result,)}. A release slower than the one before it is not made.`,
        status: 1,
      },);
    if (!legFlag({
      leg,
      key: 'requiresPublishPass',
    },))
      return;
    /**
     The file the crate's publish job uploaded when it passed.
     */
    const record = join(
      requiredEnvironment('PUBLISHED',),
      crate,
    );
    if (!(await pathFacts(record,)).isFile)
      failWith({
        message: `::error::${crate} is released only after its publish job passed, and this run holds no record of that, so no immutable release is made for a version that may not be on crates.io. Run the failed jobs again.`,
        status: 1,
      },);
    say(`The publish job of ${crate} passed in this run.`,);
  },
  checksums: async function checksums() {
    /**
     The job's facts.
     */
    const leg = readLeg();
    /**
     Folder of the downloaded archives.
     */
    const assets = requiredEnvironment('ASSETS',);
    /**
     Every archive the release holds, in checksum order.
     */
    const archives = legList({
      leg,
      key: 'archives',
    },);
    /**
     The checksums file's name.
     */
    const file = legText({
      leg,
      key: 'checksumsFile',
    },);
    // A missing archive would become a permanent gap in an immutable release, so the expected set is named instead of
    // trusting whatever the artifacts hold.
    for (const archive of archives) {
      // oxlint-disable-next-line eslint/no-await-in-loop -- the first missing archive in the list is the one reported.
      if (!(await pathFacts(join(
        assets,
        archive,
      ),)).isFile)
        failWith({
          message: `::error::The archive ${archive} is missing from ${assets}, so the release is not made. Its build job failed or uploaded nothing; run the failed jobs again.`,
          status: 1,
        },);
    }
    /**
     Files that are there and are no archive of this release.
     */
    const others = (await assetNames(assets,)).filter(function isUnexpected(name,) {
      return !archives.includes(name,);
    },);
    if (others.length > 0)
      failWith({
        message: `::error::${assets} holds ${others.join(', ',)} beside the archives of this release, so the release is not made: an immutable release could not have them taken out.`,
        status: 1,
      },);
    /**
     What `sha256sum` printed for the archives, which is the file's text.
     */
    const sums = await runProgram({
      file: 'sha256sum',
      args: [
        '--',
        ...archives,
      ],
      cwd: assets,
      captureStdout: true,
    },);
    if (sums.status !== 0)
      throw new StepExitError(sums.status,);
    await writeFile(
      join(
        assets,
        file,
      ),
      sums.stdout,
    );
    say(sums.stdout
      .trimEnd(),);
  },
  create: async function create() {
    /**
     The job's facts.
     */
    const leg = readLeg();
    /**
     Folder of the files to attach.
     */
    const assets = requiredEnvironment('ASSETS',);
    /**
     Every file of the release, the checksums file among them.
     */
    const names = await assetNames(assets,);
    if (!names.includes(legText({
      leg,
      key: 'checksumsFile',
    },),))
      failWith({
        message: `::error::${assets} holds no checksums file, so the release is not made: an immutable release cannot take one afterwards.`,
        status: 1,
      },);
    await runProgramOrEnd({
      file: 'ls',
      args: [
        '-l',
        '--all',
        assets,
      ],
      cwd: process.cwd(),
    },);
    /**
     Crate to release.
     */
    const crate = legText({
      leg,
      key: 'crate',
    },);
    /**
     Version to release.
     */
    const version = legText({
      leg,
      key: 'version',
    },);
    // The release of a version that crates.io holds is made only from the source crates.io holds, and no release is
    // made from a release branch that moved on: both would put two sources under one version.
    if (legFlag({
      leg,
      key: 'toCratesIo',
    },) && (releaseBranchOfRun() !== '')
      && (await apiHoldsVersion({
        crate,
        version,
      },)))
      await requirePublishedFromRunCommit({
        crate,
        version,
      },);
    await requireReleaseBranchAtRunCommit({ refused: `No GitHub release of ${crate} ${version} is made`, },);
    await runProgramOrEnd({
      file: 'gh',
      args: [
        'release',
        'create',
        legText({
          leg,
          key: 'tag',
        },),
        ...names.map(function pathOf(name,) {
          return join(
            assets,
            name,
          );
        },),
        '--repo',
        requiredEnvironment('REPO',),
        '--title',
        legText({
          leg,
          key: 'title',
        },),
        '--notes',
        legText({
          leg,
          key: 'notes',
        },),
        '--target',
        requiredEnvironment('SHA',),
      ],
      cwd: process.cwd(),
    },);
  },
};

await runStep(async function crateGithubReleaseStep() {
  /**
   The step name the workflow passes as the first argument.
   */
  const name = process.argv[2] ?? '';
  /**
   The work this subcommand runs, when the name is one of the steps.
   */
  const work = STEPS[name];
  if (work === undefined) {
    sayOnStandardError(`::error::No step of this program is named ${JSON.stringify(name,)}; the steps are ${Object.keys(STEPS,)
      .join(', ',)}.`,);
    throw new StepExitError(1,);
  }
  await work();
},);
