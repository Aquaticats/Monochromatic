#!/usr/bin/env node

/**
 The step program of the `test-crate` job of `.github/workflows/cargo-publish.yml`, which runs one crate's tests before
 anything of the crate is attested, uploaded or released:

 - `prepare`: say what the runner needs before the tests, install nothing but a user manager and the namespace setting,
   and write the outputs `runs`, `libraries` and `tools` the next steps read. For a crate no hosted runner can test it
   writes the record that says so, says it as a warning, and writes `runs=false`.
 - `test`: run the crate's test task through the runner of the Rust tests check, and write the record when it passed. A
   failing test, a test task that runs no test and a failing step before the tests end the step red and write nothing.

 Both read the job's matrix entry from `LEG`. The job holds no publishing credential.

 @example
 ```bash
 node package/monorepo-task/core-exec/src/crate-publish-test-step.ts test
 ```
 */

import { userInfo, } from 'node:os';

import { summaryLinesOf, } from './ci-push-checks-package-tests-run.ts';
import {
  runStreamed,
  type PackageTestRun,
} from './ci-push-checks-package-tests-task.ts';
import { testCrates, } from './ci-push-checks-rust-tests-run.ts';
import { settleToolchain, } from './ci-push-checks-rust-tests-toolchain.ts';
import { publishUserManagerEnvironment, } from './ci-push-checks-user-manager.ts';
import {
  cratePublishRunnerNeedsOf,
  cratePublishTestOf,
} from './crate-publish-test-plan.ts';
import {
  legList,
  legText,
  readLeg,
} from './crate-release-leg.ts';
import { writeTestedRecord, } from './crate-tested-record.ts';
import {
  appendToRunnerFile,
  runProgram,
  runProgramOrEnd,
  runStep,
  say,
  sayOnStandardError,
  StepExitError,
} from './github-actions-step-support.ts';
import {
  PANTS_PROGRAM,
  pantsExportCodegenArgsOf,
} from './pants-task-invocation.ts';

/**
 Writes what the crate's tests need of the runner, and gives the runner the user manager and the namespace setting when
 they ask for one.

 @example
 ```ts
 await prepare();
 ```
 */
async function prepare(): Promise<void> {
  /**
   The job's facts.
   */
  const leg = readLeg();
  /**
   Crate under test.
   */
  const crate = legText({
    leg,
    key: 'crate',
  },);
  /**
   Its folder.
   */
  const folder = legText({
    leg,
    key: 'directory',
  },);
  /**
   Whether its tests can run here, and through which task.
   */
  const plan = cratePublishTestOf({ folder, },);
  if (!plan.runs) {
    say(`::warning::${crate} is published NOT TESTED by this run: ${plan.reason}`,);
    await writeTestedRecord({
      crate,
      notTestedBecause: plan.reason,
    },);
    await appendToRunnerFile({
      variable: 'GITHUB_OUTPUT',
      text: 'runs=false\n',
    },);
    return;
  }
  /**
   What the runner needs before the tests.
   */
  const needs = cratePublishRunnerNeedsOf({
    folder,
    systemPackages: legList({
      leg,
      key: 'systemPackages',
    },),
  },);
  /**
   The tools, as the tools step takes them.
   */
  const tools = needs.tools
    .join(' ',);
  /**
   The Ubuntu packages, as the install step takes them.
   */
  const libraries = needs.libraries
    .join(' ',);
  say(`${crate} is tested through ${plan.task}. The runner gets: user manager ${String(needs.userManager,)}, user namespaces ${String(needs.userNamespaces,)}, tools [${tools}], Ubuntu packages [${libraries}]`,);
  // A refusal is left to the tests, which say what they could not do, as in the heavy Linux checks of the push checks.
  if (needs.userNamespaces) await runProgram({
    file: 'sudo',
    args: [
      'sysctl',
      '--write',
      'kernel.apparmor_restrict_unprivileged_userns=0',
    ],
    cwd: process.cwd(),
  },);
  if (needs.userManager) {
    await runProgramOrEnd({
      file: 'sudo',
      args: [
        'loginctl',
        'enable-linger',
        userInfo()
          .username,
      ],
      cwd: process.cwd(),
    },);
    await publishUserManagerEnvironment();
  }
  await appendToRunnerFile({
    variable: 'GITHUB_OUTPUT',
    text: `runs=true\nlibraries=${libraries}\ntools=${tools}\n`,
  },);
}

/**
 Runs the crate's tests and writes the record when they passed.

 @throws {@link StepExitError} With status 1 when the crate is red

 @example
 ```ts
 await test();
 ```
 */
async function test(): Promise<void> {
  /**
   The job's facts.
   */
  const leg = readLeg();
  /**
   Crate under test.
   */
  const crate = legText({
    leg,
    key: 'crate',
  },);
  /**
   Its folder.
   */
  const folder = legText({
    leg,
    key: 'directory',
  },);
  /**
   Whether its tests can run here, and through which task.
   */
  const plan = cratePublishTestOf({ folder, },);
  if (!plan.runs) {
    sayOnStandardError(`::error::No hosted runner can test ${crate}, so the step before this one should have written its record: ${plan.reason}`,);
    throw new StepExitError(1,);
  }
  /**
   The checkout root.
   */
  const cwd = process.cwd();
  await settleToolchain(cwd,);
  /**
   What became of the crate.
   */
  const outcomes = await testCrates({
    folders: [folder,],
    cwd,
    runTest: async function runPublishTest(request,): Promise<PackageTestRun> {
      return await runStreamed({
        file: PANTS_PROGRAM,
        args: pantsExportCodegenArgsOf({ task: plan.task, },),
        cwd: request.cwd,
      },);
    },
  },);
  for (const line of summaryLinesOf({ outcomes, },)) say(line,);
  if (outcomes.some(function isRed(outcome,) {
    return outcome.verdict !== 'passed';
  },)) {
    sayOnStandardError(`::error::The tests of ${crate} did not pass, so nothing of it is attested, uploaded or released in this run. Every other crate goes on.`,);
    throw new StepExitError(1,);
  }
  await writeTestedRecord({
    crate,
    notTestedBecause: '',
  },);
}

/**
 The subcommands of this program.
 */
const STEPS: Readonly<Record<string, () => Promise<void>>> = {
  prepare,
  test,
};

await runStep(async function cratePublishTestStep() {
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
