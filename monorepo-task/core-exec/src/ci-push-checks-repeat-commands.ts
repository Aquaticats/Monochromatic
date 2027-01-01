/**
 How a person runs one push check again at the repository root, which the last step of the check's job prints beside its
 name.

 Three answers, in this order. A check step that runs a list of Pants tasks publishes the commands of the ones that failed
 (`repeat`, a JSON array, from `ci-push-checks-check-tasks.ts`). A task of the fast subsets is the catalogue's own task;
 the `task` of any other check names only one of the things its step runs, so it is not used. Every other check has its
 command written here, and `push-checks-workflow.unit.test.ts` compares each with the step that runs the check and fails
 for a check none of the three answers for.

 Imports only `node:` modules and sibling files that do, because the jobs run it with the runner's Node.

 @module
 */

import { fastSubsetTasksOf, } from './ci-push-checks-heavy-linux-logic.ts';
import {
  WHOLE_TREE_START,
  type PushCheck,
} from './ci-push-checks-types.ts';
import { pantsCommandLineOf, } from './pants-task-invocation.ts';

//region The commands written here

/**
 Where a check's range start stands in a command, which the run's own plan fills in.
 */
const SINCE_PLACEHOLDER = '<since>';

/**
 How one of this package's own programs is started from the repository root.
 */
const RUN_OWN_PROGRAM = 'node package/monorepo-task/core-exec/src/';

/**
 How one of the drift checks is started, without the name of the check.
 */
const RUN_DRIFT_CHECK = `${RUN_OWN_PROGRAM}ci-push-checks-drift-check.ts`;

/**
 The host evidence program of the filesystem identity package, which every system's check runs.
 */
const RUN_FS_ID_EVIDENCE = 'node package/fs-id/core/bin/run-host-evidence.ts';

/**
 The semantic bridge program the macOS and Windows jobs run.
 */
const RUN_SEMANTIC_BRIDGE = `${RUN_OWN_PROGRAM}ci-push-checks-semantic-bridge-host.ts`;

/**
 The command of every check that no published output and no catalogue task answers for, by the check's id.
 */
export const WRITTEN_REPEAT_COMMANDS: ReadonlyMap<string, string> = new Map([
  [
    'forbidden-strings',
    'git monochromatic-git-policy-cli check --policy security/forbidden-strings --all',
  ],
  [
    'committed-file-drift',
    `DRIFT_CHECK=committed-file-outputs ${RUN_DRIFT_CHECK}`,
  ],
  [
    'toolchain-lock-drift',
    `DRIFT_CHECK=toolchain-plan-and-lock ${RUN_DRIFT_CHECK}`,
  ],
  [
    'local-file-drift',
    `DRIFT_CHECK=local-file-outputs ${RUN_DRIFT_CHECK}`,
  ],
  [
    'pnpr-config-drift',
    `DRIFT_CHECK=pnpr-server-config ${RUN_DRIFT_CHECK}`,
  ],
  [
    'sandbox-deps-drift',
    `DRIFT_CHECK=sandbox-deps-manifest ${RUN_DRIFT_CHECK}`,
  ],
  [
    'lint',
    `SINCE=${SINCE_PLACEHOLDER} ${RUN_OWN_PROGRAM}ci-push-checks-lint-changed.ts`,
  ],
  [
    'lint-agents-rules',
    'pants --no-pantsd export-codegen //:lint.agents-rules',
  ],
  [
    'lint-chromapm-cache-folder-names',
    'pants --no-pantsd export-codegen //:lint.chromapm-cache-folder-names',
  ],
  [
    'lint-forced-removal-record-amendments',
    'pants --no-pantsd export-codegen //:lint.forced-removal-record-amendments',
  ],
  [
    'lint-pnpm-overrides',
    'pants --no-pantsd export-codegen //:lint.pnpm-overrides',
  ],
  [
    'lint-skills',
    'pants --no-pantsd run //:lint.skills',
  ],
  [
    'plugin-bundles',
    `SINCE=${SINCE_PLACEHOLDER} ${RUN_OWN_PROGRAM}ci-push-checks-plugin-bundles-changed.ts`,
  ],
  [
    'catalog-specifiers',
    'git monochromatic-git-policy-cli check --all --policy mono/catalog-specifiers',
  ],
  [
    'unit-container-limit-core',
    'pants --no-pantsd export-codegen //package/container-limit/core:test.unit',
  ],
  [
    'rust-frozen-lockfile',
    'cargo-shadow install --frozen-lockfile',
  ],
  [
    'cargo-shadow-suite',
    `${RUN_OWN_PROGRAM}ci-push-checks-cargo-shadow-suite.ts`,
  ],
  [
    'expensive-unit-tests',
    'pants --no-pantsd export-codegen //package/monorepo-task/core-exec:test.expensive-unit-tests',
  ],
  [
    'fs-id-linux',
    RUN_FS_ID_EVIDENCE,
  ],
  [
    'fs-id-macos',
    RUN_FS_ID_EVIDENCE,
  ],
  [
    'fs-id-windows',
    RUN_FS_ID_EVIDENCE,
  ],
  [
    'semantic-bridge-macos',
    RUN_SEMANTIC_BRIDGE,
  ],
  [
    'semantic-bridge-windows',
    RUN_SEMANTIC_BRIDGE,
  ],
  [
    'windows-firewall-tests',
    'cd package/windows-firewall/<crate> && cargo nextest run --locked --no-fail-fast (for each crate the log of the check step names, on a throwaway Windows with its firewall on, since the tests add firewall rules)',
  ],
  [
    'windows-crate-tests',
    'cd package/<crate> && cargo nextest run --locked --no-fail-fast (for each crate the log of the check step names, on a throwaway Windows whose firewall stays as it is)',
  ],
  [
    'package-test-kinds',
    `SINCE=${SINCE_PLACEHOLDER} ${RUN_OWN_PROGRAM}package-test-kinds.ts`,
  ],
  [
    'music-player-android-app',
    `${RUN_OWN_PROGRAM}ci-push-checks-android-app-checks.ts`,
  ],
  [
    'music-player-android-device-tests',
    `${RUN_OWN_PROGRAM}ci-push-checks-android-app-device-tests.ts`,
  ],
  [
    'music-player-desktop-tests',
    `gh workflow run push-checks.yml --ref <branch> --field checks=music-player-desktop-tests`,
  ],
  [
    'music-player-desktop-e2e',
    `${RUN_OWN_PROGRAM}music-player-desktop-e2e-push-check.ts`,
  ],
  [
    'music-player-desktop-sound',
    `${RUN_OWN_PROGRAM}music-player-desktop-sound-push-check.ts`,
  ],
  [
    'linter-kotlin',
    'pants --no-pantsd export-codegen //package/linter/kotlin:test',
  ],
  [
    'compose-from-slint-kotlin-tests',
    'pants --no-pantsd export-codegen //package/compose-from-slint/compose-support:test //package/compose-from-slint/compile-test:test',
  ],
  [
    'oxlint-packages',
    'pants --no-pantsd export-codegen //package/<category>/<name>:lint.oxlint (for each package the log of the check step names)',
  ],
  [
    'closure-rust',
    'monochromatic-lint package/<category>/<name> (for each package the log of the check step names)',
  ],
  [
    'package-tests',
    'pants --no-pantsd export-codegen //package/<category>/<name>:lint.types //package/<category>/<name>:test.unit (for each package the log of the check step names)',
  ],
  [
    'browser-tests',
    'pants --no-pantsd run //:test.browser -- package/<category>/<name>/, and //:test.e2e for its end-to-end files (for each package the log of the check step names, after building what its pages load)',
  ],
  [
    'rust-lint',
    'pants --no-pantsd export-codegen //package/<category>/<name>:<target> (for each crate and target the log of the check step names)',
  ],
  [
    'rust-tests',
    'pants --no-pantsd export-codegen //package/<category>/<name>:test (for each crate the log of the check step names)',
  ],
  [
    'container-tests',
    'pants --no-pantsd export-codegen //package/<category>/<name>:<target> (for each task the log of the check step names; run for a run_shell_command target)',
  ],
  [
    'fuzz',
    'pants --no-pantsd export-codegen //package/<category>/<name>:<target> (for each task the log of the check step names; run for a run_shell_command target)',
  ],
  [
    'guard-inspections',
    'node package/monorepo-task/core-exec/src/ci-push-checks-guard-inspections-run.ts',
  ],
  [
    'mvm-cli-unit-tests-under-node',
    "MVM_STAND_IN_RUNTIME=node MONOCHROMATIC_TEST_STAND_IN_RUNTIME_CHECK='1' pants --no-pantsd export-codegen //package/mvm/cli:test.unit",
  ],
],);

//endregion The commands written here

//region One check's commands

/**
 The commands a step published as a JSON array, or none when it published something else.

 @param text - the step's `repeat` output

 @returns each command line

 @example
 ```ts
 publishedCommandsOf('["pants --no-pantsd export-codegen //package/logger/core:build"]');
 ```
 */
function publishedCommandsOf(text: string,): readonly string[] {
  if (text === '') return [];
  try {
    /**
     What the step wrote, parsed.
     */
    const parsed: unknown = JSON.parse(text,);
    return Array.isArray(parsed,)
      ? parsed.filter(function isText(command: unknown,): command is string {
        return (typeof command) === 'string';
      },)
      : [];
  }
  catch (error) {
    // The check is still named and the gate still red; only its command falls back to the other answers.
    process.stderr
      .write(`::warning::A check step published a repeat output that is not JSON: ${String(error,)}\n`,);
    return [];
  }
}

/**
 The commands that run one check again.

 @param check - the check that did not pass

 @param published - the `repeat` output of the check's own step, or an empty string

 @param since - the start of the check's range as the check chooser wrote it, or an empty string when this job was not
 given it

 @returns each command line, or none when nothing answers for the check

 @example
 ```ts
 repeatCommandsOf({ check, published: '', since: 'whole-tree' });
 ```
 */
export function repeatCommandsOf({
  check,
  published,
  since,
}: {
  readonly check: PushCheck;
  readonly published: string;
  readonly since: string;
},): readonly string[] {
  /**
   What the check's own step said would repeat it.
   */
  const own = publishedCommandsOf(published,);
  if (own.length > 0) return own;
  /**
   The check as a task of the fast subsets, when it is one.
   */
  const subsetTask = fastSubsetTasksOf()
    .find(function isCheck(task,): boolean {
      return task.id === check.id;
    },);
  if (subsetTask !== undefined) return [pantsCommandLineOf({ task: subsetTask.task, },),];
  /**
   The command written for this check.
   */
  const written = WRITTEN_REPEAT_COMMANDS.get(check.id,);
  return written === undefined
    ? []
    : [written.replace(
      SINCE_PLACEHOLDER,
      since === '' ? WHOLE_TREE_START : since,
    ),];
}

//endregion One check's commands
