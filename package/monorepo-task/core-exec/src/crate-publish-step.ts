#!/usr/bin/env node

/**
 The step program of `.github/actions/cargo-publish-crate`, one subcommand per step of a crate's publish job:

 - `require-tested`: refuse a crate whose tests did not pass in this run, before anything of it is attested or uploaded.
 - `system-packages`: install what the crate compiles against.
 - `toolchain-cache-id`: name the compiler for the build cache's key.
 - `wait-for-dependencies`: wait until crates.io lists what the crate requires of the crates its entry names.
 - `package`: build the `.crate`, which compiles the packaged crate.
 - `report-cache`: show how large cargo's folders are.
 - `publish-dry-run`: what `cargo publish` would upload.
 - `publish`: upload, unless crates.io holds this version already.
 - `record-passed`: write the file that tells the crate's release job this job passed.

 Each reads the job's matrix entry from `LEG`.

 @example
 ```bash
 node package/monorepo-task/core-exec/src/crate-publish-step.ts publish
 ```
 */

import {
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  appendToRunnerFile,
  requiredEnvironment,
  runProgram,
  runProgramOrEnd,
  runStep,
  say,
  sayOnStandardError,
  StepExitError,
} from './github-actions-step-support.ts';
import {
  apiHoldsVersion,
  WAIT_PAUSE_MILLISECONDS,
  waitForDependency,
} from './crate-publish-registry.ts';
import {
  requirePublishedFromRunCommit,
  requireReleaseBranchAtRunCommit,
} from './crate-release-source-checks.ts';
import {
  legFlag,
  legList,
  legText,
  readLeg,
} from './crate-release-leg.ts';
import { installSystemPackages, } from './crate-release-system-packages.ts';
import {
  requireSpeedRecord,
  requireTestedRecord,
} from './crate-tested-record.ts';

/**
 How many of the largest folders below cargo's build folder the size report shows.
 */
const LARGEST_SHOWN = 15;

/**
 Runs a `cargo` command in the crate's folder, with `--locked` where the entry asks for it.

 @param before - The command and the options that stand before `--locked`

 @param after - The options that stand after it

 @throws {@link StepExitError} With `cargo`'s own status

 @example
 ```ts
 await cargoInCrate({ before: ['package',], after: [], },);
 ```
 */
async function cargoInCrate(
  {
    before,
    after,
  }: {
    readonly before: readonly string[];
    readonly after: readonly string[];
  },
): Promise<void> {
  /**
   The job's facts.
   */
  const leg = readLeg();
  await runProgramOrEnd({
    file: 'cargo',
    args: [
      ...before,
      ...(legFlag({
        leg,
        key: 'locked',
      },) ? ['--locked',] : []),
      ...after,
    ],
    cwd: legText({
      leg,
      key: 'directory',
    },),
  },);
}

/**
 Shows the size of cargo's folders, which the cache keeps or could keep. A folder that is not there is no failure.

 @example
 ```ts
 await reportCache();
 ```
 */
async function reportCache(): Promise<void> {
  /**
   Cargo's build folder of the crate.
   */
  const target = join(
    legText({
      leg: readLeg(),
      key: 'directory',
    },),
    'target',
  );
  /**
   The runner's home, which holds cargo's download folders.
   */
  const home = requiredEnvironment('HOME',);
  await runProgram({
    file: 'du',
    args: [
      '--summarize',
      '--human-readable',
      target,
      join(
        home,
        '.cargo/registry',
      ),
      join(
        home,
        '.cargo/git',
      ),
    ],
    cwd: process.cwd(),
  },);
  /**
   The folders below the build folder with their sizes.
   */
  const sizes = await runProgram({
    file: 'du',
    args: [
      '--max-depth=2',
      '--human-readable',
      target,
    ],
    cwd: process.cwd(),
    captureStdout: true,
  },);
  /**
   The same lines, largest first.
   */
  const sorted = await runProgram({
    file: 'sort',
    args: [
      '--human-numeric-sort',
      '--reverse',
    ],
    cwd: process.cwd(),
    input: sizes.stdout,
    captureStdout: true,
  },);
  /**
   Every line of the sorted listing.
   */
  const listed = sorted.stdout
    .split('\n',);
  for (const line of listed.slice(
    0,
    LARGEST_SHOWN,
  ))
    say(line,);
}

/**
 The subcommands of this program.
 */
const STEPS: Readonly<Record<string, () => Promise<void>>> = {
  'require-tested': async function requireTests() {
    /**
     The job's matrix entry.
     */
    const leg = readLeg();
    await requireTestedRecord({
      leg,
      deed: 'uploaded',
    },);
    await requireSpeedRecord({
      leg,
      deed: 'uploaded',
    },);
  },
  'system-packages': async function installForPublish() {
    await installSystemPackages({
      packages: legList({
        leg: readLeg(),
        key: 'systemPackages',
      },),
      musl: false,
    },);
  },
  'toolchain-cache-id': async function nameCompiler() {
    /**
     What the compiler says of itself.
     */
    const run = await runProgram({
      file: 'rustc',
      args: [
        '--verbose',
        '--version',
      ],
      cwd: process.cwd(),
      captureStdout: true,
    },);
    if (run.status !== 0)
      throw new StepExitError(run.status,);
    /**
     The commit the compiler was built from.
     */
    const commit = run.stdout
      .split('\n',)
      .find(function isCommitLine(line,) {
        return line.startsWith('commit-hash:',);
      },)
      ?.split(' ',)[1]
      ?? '';
    await appendToRunnerFile({
      variable: 'GITHUB_OUTPUT',
      text: `id=${process.env
        .ImageOS
        ?? ''}-${commit}\n`,
    },);
  },
  'wait-for-dependencies': async function waitForAll() {
    /**
     The job's facts.
     */
    const leg = readLeg();
    /**
     The crate's manifest.
     */
    const manifest = await readFile(
      join(
        legText({
          leg,
          key: 'directory',
        },),
        'Cargo.toml',
      ),
      'utf8',
    );
    for (const dependency of legList({
      leg,
      key: 'waitsFor',
    },))
      // One wait at a time, so the log reads in the order the entry lists the crates.
      // oxlint-disable-next-line eslint/no-await-in-loop -- each wait has its own bound and its own lines.
      await waitForDependency({
        manifest,
        dependency,
        pauseMilliseconds: WAIT_PAUSE_MILLISECONDS,
      },);
  },
  package: async function packageCrate() {
    await cargoInCrate({
      before: ['package',],
      after: [],
    },);
  },
  'report-cache': reportCache,
  'publish-dry-run': async function publishDryRun() {
    await cargoInCrate({
      before: [
        'publish',
        '--dry-run',
      ],
      after: ['--no-verify',],
    },);
  },
  publish: async function publish() {
    /**
     The job's facts.
     */
    const leg = readLeg();
    /**
     Crate to upload.
     */
    const crate = legText({
      leg,
      key: 'crate',
    },);
    /**
     Version to upload.
     */
    const version = legText({
      leg,
      key: 'version',
    },);
    // A dispatch also rebuilds the archives of a version already published, and crates.io takes a version once. A run
    // of a release branch passes over it only when what is there came from its own commit.
    if (await apiHoldsVersion({
      crate,
      version,
    },)) {
      await requirePublishedFromRunCommit({
        crate,
        version,
      },);
      say(`::notice::${crate} ${version} already on crates.io; skipping publish.`,);
      return;
    }
    await requireReleaseBranchAtRunCommit({ refused: `${crate} ${version} is not uploaded`, },);
    await cargoInCrate({
      before: ['publish',],
      after: ['--no-verify',],
    },);
  },
  'record-passed': async function recordPassed() {
    /**
     The job's facts.
     */
    const leg = readLeg();
    /**
     Folder the artifact is taken from.
     */
    const folder = join(
      requiredEnvironment('RUNNER_TEMP',),
      'published',
    );
    await mkdir(
      folder,
      { recursive: true, },
    );
    await writeFile(
      join(
        folder,
        legText({
          leg,
          key: 'crate',
        },),
      ),
      `${legText({
        leg,
        key: 'version',
      },)}\n`,
    );
  },
};

await runStep(async function cratePublishStep() {
  /**
   The step name the action passes as the first argument.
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
