/**
 What the Windows firewall tests job is made of besides the crates it tests: the steps of the workflow, the programs they
 run and the tools those install. A change to one of these can change what the job does with every crate, and a change to
 anything else in the same files cannot, which matters because the workflow and the tool lock change many times a day and
 the job runs on a Windows runner.

 @module
 */

import {
  toolLockChangesOf,
  type ToolLockChange,
} from './ci-push-checks-tool-lock-rows.ts';
import { sharedPathsAmong, } from './ci-push-checks-per-package-selection.ts';
import {
  namedListOf,
  sharedInputsChangedOf,
} from './ci-push-checks-reason-lists.ts';
import type { CommitTextReader, } from './ci-push-checks-package-tests-check.ts';
import {
  NOTHING_FOUND,
  present,
  type Absence,
} from './ci-push-checks-types.ts';

//region What the job is made of

/**
 The id of the job in the workflow.
 */
export const WINDOWS_FIREWALL_JOB_ID = 'windows-firewall-tests';

/**
 The lock of the repository's tools, of which only the two tools that build and run the tests are read.
 */
const TOOL_LOCK_PATH = 'chromapm.lock.json';

/**
 The paths whose every change is a change to the job: Cargo's configuration, the composite actions the job uses and the
 programs its steps run, with what those import. `ci-push-checks-windows-firewall.unit.test.ts` follows the imports and
 fails when a module is missing here.
 */
export const WINDOWS_FIREWALL_JOB_INPUT_PATTERNS: readonly string[] = [
  '.cargo/',
  '.github/actions/pants-setup/',
  '.github/actions/rust-toolchain-setup/',
  'package/monorepo-task/core-exec/src/cargo-fetch-locked-package.ts',
  'package/monorepo-task/core-exec/src/ci-push-checks-per-package-record-state.ts',
  'package/monorepo-task/core-exec/src/ci-push-checks-windows-firewall-changed.ts',
  'package/monorepo-task/core-exec/src/ci-push-checks-windows-firewall-tests.ts',
  'package/download-retry/core/src/',
  'package/monorepo-task/core-exec/src/load-download-retry.ts',
  'package/monorepo-task/core-exec/src/github-actions-step-support.ts',
  'package/monorepo-task/core-exec/src/github-actions-step-support-program.ts',
  'package/monorepo-task/core-exec/src/github-actions-step-support-windows-program.ts',
  'package/monorepo-task/core-exec/src/github-actions-step-support-windows-quoting.ts',
  'package/monorepo-task/core-exec/src/pants-program-on-search-path.ts',
  'package/monorepo-task/core-exec/src/pants-setup.ts',
  'package/monorepo-task/core-exec/src/pants-setup-download.ts',
  'package/monorepo-task/core-exec/src/pants-setup-node.ts',
  'package/monorepo-task/core-exec/src/pants-setup-pants.ts',
  'package/monorepo-task/core-exec/src/pants-setup-pnpm.ts',
  'package/monorepo-task/core-exec/src/pants-setup-values.ts',
  'package/monorepo-task/core-exec/src/pants-setup-versions.ts',
  'package/monorepo-task/core-exec/src/repo-tools-setup-release-archive.ts',
  'package/monorepo-task/core-exec/src/rust-toolchain-setup.ts',
  'package/monorepo-task/core-exec/src/rustup-default-toolchain-of-a-runner.ts',
  'package/monorepo-task/core-exec/src/windows-nextest-install.ts',
  'package/monorepo-task/core-exec/src/windows-nextest-setup.ts',
];

//endregion What the job is made of

//region Reading the tools out of the lock

/**
 The versions of the two tools that build and run the crates' tests, as one text.

 @param text - the tool lock's text

 @returns the Rust toolchain and cargo-nextest versions as JSON, or an empty string for a text that is no tool lock

 @example
 ```ts
 jobToolsOf('{"tools":{"rust":{"version":"nightly-2026-12-24"},"cargo:cargo-nextest":{"version":"0.9.154"}}}');
 ```
 */
export function jobToolsOf(text: string,): string {
  try {
    /**
     The lock as a value.
     */
    const lock: unknown = JSON.parse(text,);
    if (((typeof lock) !== 'object')
      || (lock === null)
      || (!('tools' in lock))) return '';
    /**
     The lock's tool rows.
     */
    const { tools, } = lock;
    if (((typeof tools) !== 'object') || (tools === null)) return '';
    return JSON.stringify([
      'rust',
      'cargo:cargo-nextest',
    ].map(function versionOf(name: string,): unknown {
      /**
       This tool's row.
       */
      const row: unknown = Reflect.get(
        tools,
        name,
      );
      return ((typeof row) === 'object') && (row !== null) ? Reflect.get(
        row,
        'version',
      ) ?? null : null;
    },),);
  }
  catch (error) {
    void String(error,);
    return '';
  }
}

//endregion Reading the tools out of the lock

//region Whether the job changed

/**
 Reads one file at both ends of a range.

 @param path - the file

 @param start - the commit the range starts at

 @param headCommit - the commit under test

 @param textAt - reads one file at one commit

 @returns its text before and after

 @example
 ```ts
 await endsOf({ path: 'chromapm.lock.json', start, headCommit, textAt });
 ```
 */
function endsOf({
  path,
  start,
  headCommit,
  textAt,
}: {
  readonly path: string;
  readonly start: string;
  readonly headCommit: string;
  readonly textAt: CommitTextReader;
},): Promise<readonly [
  string,
  string,
]> {
  return Promise.all([
    textAt({
      commit: start,
      path,
    },),
    textAt({
      commit: headCommit,
      path,
    },),
  ],);
}

/**
 Why a range changed the job itself, or nothing when it did not.

 @param paths - the paths the range changed

 @param start - the commit the range starts at

 @param headCommit - the commit under test

 @param textAt - reads one file at one commit

 @returns what changed, in words a reason line can open with, or nothing

 @example
 ```ts
 await jobChangeOf({ paths: ['.cargo/config.toml'], start, headCommit, textAt }); // '.cargo/config.toml is part of the job'
 ```
 */
export async function jobChangeOf({
  paths,
  start,
  headCommit,
  textAt,
}: {
  readonly paths: readonly string[];
  readonly start: string;
  readonly headCommit: string;
  readonly textAt: CommitTextReader;
},): Promise<Absence<string>> {
  /**
   The changed paths every change of which changes the job.
   */
  const inputs = sharedPathsAmong({
    paths,
    patterns: WINDOWS_FIREWALL_JOB_INPUT_PATTERNS,
  },);
  if (inputs.length > 0) return present(`${sharedInputsChangedOf(inputs)} as part of the job`,);
  if (paths.includes(TOOL_LOCK_PATH,)) {
    /**
     The tool lock at each end of the range.
     */
    const [before, after,] = await endsOf({
      path: TOOL_LOCK_PATH,
      start,
      headCommit,
      textAt,
    },);
    /**
     Whether the versions of the two tools the job installs changed, which is what selects every crate.
     */
    const moved = (jobToolsOf(before,) === '') || (jobToolsOf(before,) !== jobToolsOf(after,));
    if (moved) {
      /**
       What the lock change did to the rows the job installs.
       */
      const change: ToolLockChange = toolLockChangesOf({
        before,
        after,
        names: [
          'rust',
          'cargo-nextest',
        ],
      },);
      return present(change.readable
        ? `${TOOL_LOCK_PATH} changed the row(s) ${namedListOf(change.rows)} the job installs`
        : `${TOOL_LOCK_PATH} could not be read as a tool lock`,);
    }
  }
  return NOTHING_FOUND;
}

//endregion Whether the job changed
