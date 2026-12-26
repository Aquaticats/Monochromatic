#!/usr/bin/env node

/**
 The step program of the build job of `.github/workflows/cargo-publish.yml`, one subcommand per step:

 - `system-packages`: install what the crate compiles against, and `musl-tools` for a musl target.
 - `build`: compile the binaries the entry names.
 - `check-static`: a musl binary needs no loader and no shared library.
 - `check-no-visual-cpp-runtime`: a Windows binary needs no Visual C++ runtime.
 - `smoke`: the built binary starts and is the release it was built as.
 - `package`: the archive, of the binaries or of the crate's source.
 - `verify`: what a consumer extracts holds every file, and a binary starts.

 Each reads the job's matrix entry from `LEG`; `verify` also reads `ARCHIVE_PATH`, the path `package` put in the step's
 outputs.

 @example
 ```bash
 node package/monorepo-task/core-exec/src/crate-release-archive-step.ts build
 ```
 */

import {
  requiredEnvironment,
  runStep,
  StepExitError,
  sayOnStandardError,
} from './github-actions-step-support.ts';
import { packageArchive, } from './crate-release-archive.ts';
import {
  buildBinaries,
  checkNoVisualCppRuntime,
  checkStaticallyLinked,
} from './crate-release-build.ts';
import {
  legList,
  legText,
  readLeg,
} from './crate-release-leg.ts';
import { smokeRunBuilt, } from './crate-release-smoke-run.ts';
import {
  isSourcePackage,
  packageSource,
  verifySource,
} from './crate-release-source-package.ts';
import { installSystemPackages, } from './crate-release-system-packages.ts';
import { verifyArchive, } from './crate-release-verify.ts';

/**
 The subcommands of this program.
 */
const STEPS: Readonly<Record<string, () => Promise<void>>> = {
  'system-packages': async function installForBuild() {
    /**
     The job's facts.
     */
    const leg = readLeg();
    await installSystemPackages({
      packages: legList({
        leg,
        key: 'systemPackages',
      },),
      musl: legText({
        leg,
        key: 'target',
      },)
        .endsWith('-musl',),
    },);
  },
  build: async function build() {
    await buildBinaries(readLeg(),);
  },
  'check-static': async function checkStatic() {
    await checkStaticallyLinked(readLeg(),);
  },
  'check-no-visual-cpp-runtime': async function checkRuntime() {
    await checkNoVisualCppRuntime(readLeg(),);
  },
  smoke: async function smoke() {
    await smokeRunBuilt(readLeg(),);
  },
  package: async function packageLeg() {
    /**
     The job's facts.
     */
    const leg = readLeg();
    await (isSourcePackage(leg,) ? packageSource(leg,) : packageArchive(leg,));
  },
  verify: async function verify() {
    /**
     The job's facts.
     */
    const leg = readLeg();
    /**
     The archive and the entry it was made from.
     */
    const made = {
      leg,
      archivePath: requiredEnvironment('ARCHIVE_PATH',),
    };
    await (isSourcePackage(leg,) ? verifySource(made,) : verifyArchive(made,));
  },
};

await runStep(async function crateReleaseArchiveStep() {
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
