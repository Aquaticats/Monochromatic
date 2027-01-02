/**
 The guest script a Beam run executes: check out one pushed commit, prepare
 the toolchain and run the caller's command line in that checkout.

 The tree keeps between runs, in the worktree's kept template, only the
 dependency and build folders whose own tool checks them, so a later run is
 fast; tracked changes, untracked files and every other ignored file are reset,
 so every run starts from exactly the pushed commit.

 @module
 */

import { dirname, } from 'node:path';

import { DEV_TOOLS_RUSTUP_HOME, } from '@monochromatic-dev/mvm-dev-tools-recipe/ts/dev-tools-recipe-paths.ts';
import { shellLineFromWords, } from '../../exec-shell.ts';
import { startFileLinesOf, } from './start-file.ts';
import { RUN_COMMIT_COMMAND_NOT_STARTED_EXIT_STATUS, } from './command-not-started.ts';
import { runCommitCheckoutLinesOf, } from './commit-checkout-lines.ts';
import {
  normalUserAccountLinesOf,
  normalUserCommandLineOf,
  normalUserManagerLinesOf,
  normalUserOwnershipLinesOf,
  RUN_COMMIT_NORMAL_ACCOUNT,
} from './normal-user.ts';
import {
  RUN_METRICS_CHECKOUT_ENV,
  RUN_METRICS_MARK_ENV,
} from '../run-report/guest-metrics.ts';
import type { CommitSource, } from './commit-source.ts';

//region Constants

/**
 Folder inside a Beam machine the checkout lives in.
 */
export const RUN_COMMIT_REPOSITORY_DIR = '/root/mvm-run-commit/repository';

//endregion Constants

//region Script

/**
 One word quoted so a POSIX shell reads it back as that word alone.
 
 @param word - one shell word
 
 @returns the quoted word

 @example
 ```ts
 posixQuotedWord(`it's`); // => `'it'\\''s'`
 ```
 */
function posixQuotedWord(word: string,): string {
  return `'${word.replaceAll(
    "'",
    `'\\''`,
  )}'`;
}

/**
 The guest script that checks out the commit and runs the command line.
 
 @param preparation - shell lines that prepare the toolchain before the command
 

 
 @param source - commit hash and anonymous remote URL
 
 @param words - caller's command words
 
 @param repositoryDir - folder inside the machine holding the checkout

 @param home - home folder the script gives Git, `/root` when omitted

 @param fetchLowSpeedLimitBytesPerSecond - Git's low-speed abort for this
 machine's fetch, the rented data-centre value when omitted

 @returns the script, one line per step

 @example
 ```ts
 runCommitScriptOf({ source, words: ['uname', '-a'], repositoryDir: '/root/work/repository' });
 ```
 */
export function runCommitScriptOf({
  asNormalUser = false,
  fetchLowSpeedLimitBytesPerSecond,
  preparation = [],
  source,
  words,
  repositoryDir = RUN_COMMIT_REPOSITORY_DIR,
  home = '/root',
}: {
  readonly asNormalUser?: boolean;
  readonly fetchLowSpeedLimitBytesPerSecond?: number;
  readonly preparation?: readonly string[];
  readonly source: CommitSource;
  readonly words: readonly string[];
  readonly repositoryDir?: string;
  readonly home?: string;
},): string {
  if (words.length === 0)
    throw new Error('run-commit needs a command line after --',);
  /**
   Quoted repository folder.
   */
  const dir = posixQuotedWord(repositoryDir,);
  /**
   Quoted lock file path beside the repository, held with flock while the checkout and command run.
   */
  const lockPath = posixQuotedWord(`${repositoryDir}.lock`,);
  /**
   Quoted parent folder of the checkout, which exists before the lock file is opened.
   */
  const lockDirectory = posixQuotedWord(dirname(repositoryDir,),);
  /**
   Quoted full commit hash.
   */
  const commit = posixQuotedWord(source.commit,);
  /**
   Quoted anonymous remote URL.
   */
  const url = posixQuotedWord(source.remoteUrl,);
  /**
   The command line the guest's shell reads.
   */
  const commandLine = shellLineFromWords({
    osFamily: 'linux',
    words,
  },);
  /**
   Folder holding the command status file beside the marker folder.
   */
  const markerDirectory = posixQuotedWord(`${home}/.mvm`,);
  /**
   Path the command's own exit status is left at for a short second connection.
   */
  const statusPath = posixQuotedWord(`${home}/.mvm/command-status`,);
  return [
    'set -eu',
    'command_started=0',
    `trap 'status=$?; if [ "$status" -eq 75 ]; then exit 75; fi; if [ "$command_started" -eq 0 ]; then exit ${String(RUN_COMMIT_COMMAND_NOT_STARTED_EXIT_STATUS,)}; fi; exit "$status"' EXIT`,
    `mkdir --parents ${lockDirectory}`,
    `exec 9>${lockPath}`,
    'if ! flock --nonblock 9; then',
    `  printf '%s\\n' 'mvm run-commit: another command is running in this checkout; wait for it to finish, or run this command with another --name' >&2`,
    '  exit 75',
    'fi',
    `export GIT_ASKPASS=${posixQuotedWord('',)}`,
    `export HOME=${posixQuotedWord(home,)}`,
    'export GIT_TERMINAL_PROMPT=0',
    'export GIT_CONFIG_GLOBAL=/dev/null',
    'export GIT_CONFIG_NOSYSTEM=1',
    'export GIT_LFS_SKIP_SMUDGE=1',
    // A kept disk may hold a checkout an earlier run gave to the normal account, and Git refuses a checkout of another owner.
    `chown --recursive "$(id --user):$(id --group)" ${dir} 2>/dev/null || true`,
    ...runCommitCheckoutLinesOf({
      commit,
      dir,
      ...((fetchLowSpeedLimitBytesPerSecond === undefined) ? {} : { fetchLowSpeedLimitBytesPerSecond, }),
      git: 'git',
      url,
    },),
    `cd ${dir}`,
    `if [ -n "\${MVM_RUN_METRICS_CHECKOUT:-}" ]; then`,
    '  mvm_metrics_checkout_up=0.00',
    '  read -r mvm_metrics_checkout_up mvm_metrics_checkout_rest 2>/dev/null < /proc/uptime || true',
    String.raw`  printf '%s\n' "$mvm_metrics_checkout_up" 2>/dev/null > "$MVM_RUN_METRICS_CHECKOUT" || true`,
    'fi',
    ...preparation,
    ...((asNormalUser)
      ? [
        `export CARGO_HOME="\${CARGO_HOME:-${home}/.cargo}"`,
        `export RUSTUP_HOME="\${RUSTUP_HOME:-${DEV_TOOLS_RUSTUP_HOME}}"`,
        ...normalUserAccountLinesOf(),
        ...normalUserManagerLinesOf(),
        ...normalUserOwnershipLinesOf({
          checkoutDirectory: repositoryDir,
          gitConfigPath: `${home}/.mvm/gitconfig`,
          markerDirectory: `${home}/.mvm`,
          rootHome: home,
          temporaryFolders: ['/tmp',],
        },),
      ]
      : []),
    ...startFileLinesOf({
      account: asNormalUser ? RUN_COMMIT_NORMAL_ACCOUNT : 'root',
      directory: repositoryDir,
    },),
    `if [ -n "\${MVM_RUN_METRICS_MARK:-}" ]; then`,
    '  mvm_metrics_mark_up=0.00',
    '  read -r mvm_metrics_mark_up mvm_metrics_mark_rest 2>/dev/null < /proc/uptime || true',
    String.raw`  printf '%s\n' "$mvm_metrics_mark_up" 2>/dev/null > "$MVM_RUN_METRICS_MARK" || true`,
    'fi',
    `unset ${RUN_METRICS_MARK_ENV} ${RUN_METRICS_CHECKOUT_ENV}`,
    'command_started=1',
    `mkdir --parents ${markerDirectory}`,
    `rm --force ${statusPath}`,
    // The steps before this one end at their first failure; the caller's own line goes on as in any shell.
    'set +eu',
    '(',
    ...((asNormalUser)
      ? [normalUserCommandLineOf(commandLine,),]
      : [commandLine,]),
    ')',
    'run_commit_status=$?',
    `printf '%s\\n' "$run_commit_status" > ${statusPath}`,
    'exit "$run_commit_status"',
    '',
  ].join('\n',);
}

/**
 The guest script that brings a kept machine's existing checkout to the asked
 commit, without the toolchain preparation a first run gave the machine.

 The script runs as the account that starts it and first gives the checkout
 to that account, so a checkout an `--as-normal-user` command left to the
 normal account comes back to this script's account.
 The script does not give the checkout back to the normal account:
 giving it back is the caller's work, through `normalUserOwnershipLinesOf`
 in `normal-user.ts`, as the setup phase of `runCommitSetupScriptOf` runs
 those lines when it asks for `--as-normal-user`.
 A caller that refreshes a kept checkout and then runs its command as the
 normal account runs `runCommitSetupScriptOf` with `asNormalUser` after this
 script and before the command script, so the ownership lines stand between
 refresh and command.

 @param source - commit hash and anonymous remote URL

 @param repositoryDir - folder inside the machine holding the checkout

 @param home - home folder the script gives Git, `/root` when omitted

 @param fetchLowSpeedLimitBytesPerSecond - Git's low-speed abort for this
 machine's fetch, the rented data-centre value when omitted

 @returns the script, one line per step

 @example
 ```ts
 runCommitRefreshScriptOf({ source, repositoryDir: '/root/work/repository' });
 ```
 */
export function runCommitRefreshScriptOf({
  fetchLowSpeedLimitBytesPerSecond,
  source,
  repositoryDir = RUN_COMMIT_REPOSITORY_DIR,
  home = '/root',
}: {
  readonly fetchLowSpeedLimitBytesPerSecond?: number;
  readonly source: CommitSource;
  readonly repositoryDir?: string;
  readonly home?: string;
},): string {
  /**
   Quoted repository folder.
   */
  const dir = posixQuotedWord(repositoryDir,);
  /**
   Quoted full commit hash.
   */
  const commit = posixQuotedWord(source.commit,);
  /**
   Quoted anonymous remote URL.
   */
  const url = posixQuotedWord(source.remoteUrl,);
  return [
    'set -eu',
    `export GIT_ASKPASS=${posixQuotedWord('',)}`,
    `export HOME=${posixQuotedWord(home,)}`,
    'export GIT_TERMINAL_PROMPT=0',
    'export GIT_CONFIG_GLOBAL=/dev/null',
    'export GIT_CONFIG_NOSYSTEM=1',
    'export GIT_LFS_SKIP_SMUDGE=1',
    `chown --recursive "$(id --user):$(id --group)" ${dir} 2>/dev/null || true`,
    ...runCommitCheckoutLinesOf({
      commit,
      dir,
      ...((fetchLowSpeedLimitBytesPerSecond === undefined) ? {} : { fetchLowSpeedLimitBytesPerSecond, }),
      git: 'git',
      url,
    },),
    '',
  ].join('\n',);
}

//endregion Script
