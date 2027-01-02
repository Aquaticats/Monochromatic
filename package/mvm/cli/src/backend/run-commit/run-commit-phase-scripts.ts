/**
 The two guest phases of a `run-commit` run whose provider saves the worktree
 template before the caller's command starts: one script checks out the commit
 and installs what the setup installs, the other runs only the caller's command
 line with the same environment and working folder.

 @module
 */

import { dirname, } from 'node:path';

import { DEV_TOOLS_RUSTUP_HOME, } from '../../dev-tools-recipe-paths.ts';
import { shellLineFromWords, } from '../../exec-shell.ts';
import {
  runCommitMachineFileLinesOf,
  RUN_COMMIT_ROOT_ACCOUNT,
} from '../../run-commit-machine-file.ts';
import { RUN_COMMIT_COMMAND_NOT_STARTED_EXIT_STATUS, } from './command-not-started.ts';
import { runCommitFetchLinesOf, } from './commit-fetch-retry.ts';
import { RUN_COMMIT_REPOSITORY_DIR, } from './commit-checkout.ts';
import {
  RUN_METRICS_CHECKOUT_ENV,
  RUN_METRICS_MARK_ENV,
} from '../run-report/guest-metrics.ts';
import { removeIgnoredFilesNoToolChecksLineOf, } from './remove-ignored-files-no-tool-checks.ts';
import { commandStatusPathIn, } from './run-commit-command-status.ts';
import {
  normalUserAccountLinesOf,
  normalUserCommandLineOf,
  normalUserOwnershipLinesOf,
  RUN_COMMIT_NORMAL_ACCOUNT,
} from './normal-user.ts';
import {
  exportedNamesOf,
  exportedValuesPathOf,
  readExportedValuesLineOf,
  recordExportedValuesLinesOf,
} from './setup-exports-reach-the-command.ts';
import type { CommitSource, } from './commit-source.ts';

//region Constants

/**
 Folder of the per-run Git configuration file and setup markers.
 */
export const RUN_COMMIT_PHASE_MARKER_DIRECTORY: string = '/root/.mvm';

/**
 Path of the empty global Git configuration one run's command writes.
 */
export const RUN_COMMIT_GIT_CONFIG_PATH: string = `${RUN_COMMIT_PHASE_MARKER_DIRECTORY}/gitconfig`;

/**
 Text in the setup phase script, which a stand-in command uses to tell setup
 from the caller's command; no guest program reads it.
 */
export const RUN_COMMIT_SETUP_MARKER: string = 'mvm-run-commit-setup-phase';

/**
 Bytes at which the kernel starts writing dirty pages out in the background
 when the setup lowers `vm.dirty_background_bytes`; the run-record page records
 the measured effect on a Google Cloud guest.
 */
export const GUEST_EARLY_WRITEBACK_BYTES = 16_777_216;

//endregion Constants

//region Shapes

/**
 One empty folder a run gives its command as the temporary folder.
 */
export type FreshTemporaryFolder = {
  /**
   Folder made anew each run and bind-mounted on the mount point.
   */
  readonly directory: string;
  /**
   Path the folder is mounted on, so the command sees this run's folder there.
   */
  readonly mountPoint: string;
};

/**
 Folder made anew each run and bind-mounted on the temporary folder, for a
 provider whose template is a snapshot of a running machine.
 */
export const RUN_COMMIT_FRESH_TEMPORARY_FOLDER: FreshTemporaryFolder = {
  directory: '/root/mvm-run-commit/tmp',
  mountPoint: '/tmp',
};

//endregion Shapes

//region Helpers

/**
 Quotes one word so a POSIX shell reads it back as that word alone.

 @param word - one shell word

 @returns the quoted word

 @example
 ```ts
 posixQuotedWord(`it's`); // `'it'\\''s'`
 ```
 */
export function phaseQuotedWord(word: string,): string {
  return `'${word.replaceAll(
    "'",
    `'\\''`,
  )}'`;
}

/**
 The environment lines both phases export: home, Rust folders, toolchain path
 and a run-local empty global Git configuration file.

 @param gitConfigPath - path of this run's empty Git configuration file

 @param home - home folder the script gives the command, `/root` when omitted

 @param repositoryDir - folder inside the machine holding the checkout

 @returns the shell lines

 @example
 ```ts
 runCommitEnvironmentLinesOf({ gitConfigPath: RUN_COMMIT_GIT_CONFIG_PATH });
 ```
 */
export function runCommitEnvironmentLinesOf({
  gitConfigPath = RUN_COMMIT_GIT_CONFIG_PATH,
  home = '/root',
  repositoryDir = RUN_COMMIT_REPOSITORY_DIR,
}: {
  readonly gitConfigPath?: string;
  readonly home?: string;
  readonly repositoryDir?: string;
} = {},): readonly string[] {
  return [
    `export HOME=${phaseQuotedWord(home,)}`,
    `export CARGO_HOME=${phaseQuotedWord(`${home}/.cargo`,)}`,
    `export RUSTUP_HOME=${DEV_TOOLS_RUSTUP_HOME}`,
    `export PATH=${phaseQuotedWord(`${home}/.local/bin`,)}:${phaseQuotedWord(`${repositoryDir}/node_modules/.bin`,)}:/usr/local/bin:/opt/mvm-dev-tools/bin:/usr/local/sbin:/usr/sbin:/usr/bin:/sbin:/bin`,
    `export GIT_CONFIG_GLOBAL=${phaseQuotedWord(gitConfigPath,)}`,
    'export GIT_CONFIG_NOSYSTEM=1',
    'export GIT_TERMINAL_PROMPT=0',
    'export GIT_LFS_SKIP_SMUDGE=1',
  ];
}

//endregion Helpers

//region Phases

/**
 The setup phase script: checks out the pushed commit, prepares the toolchain,
 creates this run's empty global Git configuration file, and answers status 125
 when anything before the caller's command fails.

 @param freshTemporary - folder made anew and mounted for this run, omitted for a provider whose template boots afresh

 @param preparation - setup shell lines after the checkout

 @param source - commit hash and anonymous remote URL

 @param repositoryDir - folder inside the machine holding the checkout

 @param gitConfigPath - path of this run's global Git configuration file

 @param home - home folder the script gives the command, `/root` when omitted

 @param fetchLowSpeedLimitBytesPerSecond - Git's low-speed abort for setup's
 checkout fetch, the rented data-centre value when omitted

 @returns the setup script

 @example
 ```ts
 runCommitSetupScriptOf({ source, preparation: [] });
 ```
 */
export function runCommitSetupScriptOf({
  asNormalUser = false,
  earlyWriteback = false,
  fetchLowSpeedLimitBytesPerSecond,
  freshTemporary,
  preparation = [],
  source,
  repositoryDir = RUN_COMMIT_REPOSITORY_DIR,
  gitConfigPath = RUN_COMMIT_GIT_CONFIG_PATH,
  home = '/root',
}: {
  readonly asNormalUser?: boolean;
  readonly earlyWriteback?: boolean;
  readonly fetchLowSpeedLimitBytesPerSecond?: number;
  readonly freshTemporary?: FreshTemporaryFolder;
  readonly preparation?: readonly string[];
  readonly source: CommitSource;
  readonly repositoryDir?: string;
  readonly gitConfigPath?: string;
  readonly home?: string;
}): string {
  /**
   Quoted repository folder.
   */
  const dir = phaseQuotedWord(repositoryDir,);
  /**
   Quoted lock file path beside the repository.
   */
  const lockPath = phaseQuotedWord(`${repositoryDir}.lock`,);
  /**
   Quoted parent folder of the checkout.
   */
  const lockDirectory = phaseQuotedWord(dirname(repositoryDir,),);
  /**
   Folder holding the command status file beside the run's Git configuration.
   */
  const markerDirectory = dirname(gitConfigPath,);
  /**
   Quoted path of the command status file, cleared before this run's snapshot
   so an earlier run's status cannot be read for this one.
   */
  const statusPath = phaseQuotedWord(commandStatusPathIn(markerDirectory,),);
  /**
   Quoted full commit hash.
   */
  const commit = phaseQuotedWord(source.commit,);
  /**
   Quoted anonymous remote URL.
   */
  const url = phaseQuotedWord(source.remoteUrl,);
  /**
   Lines giving this run an empty temporary folder and hiding earlier files in
   the path the command reads, or none when the template boots afresh.
   */
  const freshTemporaryLines: readonly string[] = (freshTemporary === undefined)
    ? []
    : [
      `rm --recursive --force ${phaseQuotedWord(freshTemporary.directory,)}`,
      `mkdir --parents ${phaseQuotedWord(freshTemporary.directory,)}`,
      `chmod 1777 ${phaseQuotedWord(freshTemporary.directory,)}`,
      `if ! mount --bind ${phaseQuotedWord(freshTemporary.directory,)} ${phaseQuotedWord(freshTemporary.mountPoint,)} 2>/dev/null; then`,
      `  printf '%s\\n' ${phaseQuotedWord(`mvm run-commit: could not mount a fresh ${freshTemporary.mountPoint} for this run, so it may hold files from the template`,)} >&2`,
      'fi',
    ];
  return [
    'set -eu',
    ...((earlyWriteback)
      ? [
        'if [ "$(id --user)" -eq 0 ] && [ -w /proc/sys/vm/dirty_background_bytes ]; then',
        `  printf '%s\\n' ${String(GUEST_EARLY_WRITEBACK_BYTES,)} > /proc/sys/vm/dirty_background_bytes 2>/dev/null || true`,
        'fi',
      ]
      : []),
    `: ${RUN_COMMIT_SETUP_MARKER}`,
    `trap 'status=$?; if [ "$status" -eq 75 ]; then exit 75; fi; if [ "$status" -ne 0 ]; then exit ${String(RUN_COMMIT_COMMAND_NOT_STARTED_EXIT_STATUS,)}; fi' EXIT`,
    ...freshTemporaryLines,
    `mkdir --parents ${lockDirectory}`,
    `exec 9>${lockPath}`,
    'if ! flock --nonblock 9; then',
    `  printf '%s\\n' 'mvm run-commit: another command is running in this checkout; wait for it to finish, or run this command with another --name' >&2`,
    '  exit 75',
    'fi',
    `export GIT_ASKPASS=${phaseQuotedWord('',)}`,
    ...runCommitEnvironmentLinesOf({
      gitConfigPath,
      home,
      repositoryDir,
    },),
    `mkdir --parents ${phaseQuotedWord(dirname(gitConfigPath,),)}`,
    `: > ${phaseQuotedWord(gitConfigPath,)}`,
    `rm --force ${statusPath}`,
    ...((asNormalUser)
      ? []
      : [`chown --recursive "$(id --user):$(id --group)" ${dir} ${lockDirectory} 2>/dev/null || true`,]),
    `if ! test -d ${dir}/.git; then`,
    `  rm --recursive --force ${dir}`,
    `  mkdir --parents ${dir}`,
    `  git -c safe.directory=${dir} -C ${dir} init --quiet`,
    'fi',
    `if ! git -c safe.directory=${dir} -C ${dir} remote get-url origin > /dev/null 2>&1; then`,
    `  git -c safe.directory=${dir} -C ${dir} remote add origin ${url}`,
    'else',
    `  git -c safe.directory=${dir} -C ${dir} remote set-url origin ${url}`,
    'fi',
    `if test "$(git -c safe.directory=${dir} -C ${dir} rev-parse HEAD 2>/dev/null || true)" != ${commit}; then`,
    ...runCommitFetchLinesOf({
      commit,
      dir,
      git: `git -c safe.directory=${dir}`,
      ...((fetchLowSpeedLimitBytesPerSecond === undefined) ? {} : { lowSpeedLimitBytesPerSecond: fetchLowSpeedLimitBytesPerSecond, }),
    },),
    `  git -c safe.directory=${dir} -C ${dir} checkout --quiet --force --detach ${commit}`,
    'fi',
    `git -c safe.directory=${dir} -C ${dir} reset --hard --quiet ${commit}`,
    `git -c safe.directory=${dir} -C ${dir} clean --force -d --quiet`,
    removeIgnoredFilesNoToolChecksLineOf({
      dir,
      git: `git -c safe.directory=${dir}`,
    },),
    `if test "$(git -c safe.directory=${dir} -C ${dir} rev-parse HEAD)" != ${commit}; then`,
    `  rm --recursive --force ${dir}`,
    '  exit 1',
    'fi',
    `cd ${dir}`,
    `if [ -n "\${MVM_RUN_METRICS_CHECKOUT:-}" ]; then`,
    '  mvm_metrics_checkout_up=0.00',
    '  read -r mvm_metrics_checkout_up mvm_metrics_checkout_rest 2>/dev/null < /proc/uptime || true',
    String.raw`  printf '%s\n' "$mvm_metrics_checkout_up" 2>/dev/null > "$MVM_RUN_METRICS_CHECKOUT" || true`,
    'fi',
    ...preparation,
    ...((asNormalUser)
      ? [
        ...normalUserAccountLinesOf(),
        ...normalUserOwnershipLinesOf({
          checkoutDirectory: repositoryDir,
          gitConfigPath,
          markerDirectory,
          rootHome: home,
          temporaryFolders: ((freshTemporary === undefined)
            ? ['/tmp',]
            : [
              freshTemporary.directory,
              freshTemporary.mountPoint,
            ]),
        },),
      ]
      : []),
    ...runCommitMachineFileLinesOf({
      account: asNormalUser ? RUN_COMMIT_NORMAL_ACCOUNT : RUN_COMMIT_ROOT_ACCOUNT,
      directory: repositoryDir,
    },),
    ...recordExportedValuesLinesOf({
      names: exportedNamesOf(preparation,),
      path: phaseQuotedWord(exportedValuesPathOf(gitConfigPath,),),
    },),
    '',
  ].join('\n',);
}

/**
 The command phase script: same environment and working folder as setup, with
 every value the setup exported, then
 only the caller's command line, which goes on after a failing step as any
 shell does.

 @param words - caller's command words

 @param repositoryDir - folder inside the machine holding the checkout

 @param gitConfigPath - path of this run's global Git configuration file

 @param home - home folder the script gives the command, `/root` when omitted

 @returns the command script

 @example
 ```ts
 runCommitCommandScriptOf({ words: ['uname', '-a'] });
 ```
 */
export function runCommitCommandScriptOf({
  asNormalUser = false,
  flush = false,
  words,
  repositoryDir = RUN_COMMIT_REPOSITORY_DIR,
  gitConfigPath = RUN_COMMIT_GIT_CONFIG_PATH,
  home = '/root',
}: {
  readonly asNormalUser?: boolean;
  readonly flush?: boolean;
  readonly words: readonly string[];
  readonly repositoryDir?: string;
  readonly gitConfigPath?: string;
  readonly home?: string;
}): string {
  if (words.length === 0)
    throw new Error('run-commit needs a command line after --',);
  /**
   Quoted repository folder.
   */
  const dir = phaseQuotedWord(repositoryDir,);
  /**
   Path the command phase leaves the caller's command exit status in.
   */
  const statusPath = commandStatusPathIn(dirname(gitConfigPath,),);
  /**
   Quoted command status file path.
   */
  const quotedStatusPath = phaseQuotedWord(statusPath,);
  /**
   Quoted folder holding the command status file.
   */
  const statusDirectory = phaseQuotedWord(dirname(statusPath,),);
  /**
   The command line the guest's shell reads.
   */
  const commandLine = shellLineFromWords({
    osFamily: 'linux',
    words,
  },);
  return [
    'set -eu',
    ...runCommitEnvironmentLinesOf({
      gitConfigPath,
      home,
      repositoryDir,
    },),
    readExportedValuesLineOf(
      phaseQuotedWord(exportedValuesPathOf(gitConfigPath,),),
    ),
    `cd ${dir}`,
    'mvm_command_end_path=""',
    `if [ -n "\${MVM_RUN_METRICS_MARK:-}" ]; then`,
    '  mvm_metrics_mark_up=0.00',
    '  read -r mvm_metrics_mark_up mvm_metrics_mark_rest 2>/dev/null < /proc/uptime || true',
    String.raw`  printf '%s\n' "$mvm_metrics_mark_up" 2>/dev/null > "$MVM_RUN_METRICS_MARK" || true`,
    '  mvm_command_end_path="$MVM_RUN_METRICS_MARK.command-end"',
    'fi',
    `unset ${RUN_METRICS_MARK_ENV} ${RUN_METRICS_CHECKOUT_ENV}`,
    `mvm_command_status_path=${quotedStatusPath}`,
    `mkdir --parents ${statusDirectory}`,
    'rm --force "$mvm_command_status_path"',
    'set +eu',
    // The line runs in a subshell, so an `exit` in it ends the line and not this script, and the status is written
    // only once the line has ended. A trap on EXIT would not do: bash runs it for a shell that a signal ends too,
    // with the status of the step before, so a command cut off half way would leave a zero.
    '(',
    ...((asNormalUser)
      ? [normalUserCommandLineOf(commandLine,),]
      : [commandLine,]),
    ')',
    'run_commit_status=$?',
    `printf '%s\\n' "$run_commit_status" > "$mvm_command_status_path"`,
    'if [ -n "$mvm_command_end_path" ]; then',
    '  mvm_command_end_up=0.00',
    '  read -r mvm_command_end_up mvm_command_end_rest 2>/dev/null < /proc/uptime || true',
    String.raw`  printf '%s\n' "$mvm_command_end_up" 2>/dev/null > "$mvm_command_end_path" || true`,
    'fi',
    ...((flush)
      ? [
        'sync || true',
        'if [ -n "$mvm_command_end_path" ]; then',
        '  mvm_metrics_sync_end_up=0.00',
        '  read -r mvm_metrics_sync_end_up mvm_metrics_sync_end_rest 2>/dev/null < /proc/uptime || true',
        String.raw`  printf '%s\n' "$mvm_metrics_sync_end_up" 2>/dev/null > "$mvm_command_end_path.sync-end" || true`,
        'fi',
      ]
      : []),
    'exit "$run_commit_status"',
    '',
  ].join('\n',);
}

//endregion Phases
