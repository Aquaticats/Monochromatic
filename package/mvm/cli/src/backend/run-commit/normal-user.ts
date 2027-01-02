/**
 The shell lines and refusal sentence of `mvm run-commit --as-normal-user`: the
 ordinary account a command runs as, the folders given to that account, and why
 a provider whose command is not a root command cannot run it.

 @module
 */

import { DEV_TOOLS_ROOT, } from '@monochromatic-dev/mvm-dev-tools-recipe/ts/dev-tools-recipe-paths.ts';
import type { RunCommitAttempt, } from './port.ts';

//region Constants

/**
 Name of the ordinary account a `run-commit` command runs as.
 */
export const RUN_COMMIT_NORMAL_ACCOUNT = 'ubuntu';

/**
 Home folder of {@link RUN_COMMIT_NORMAL_ACCOUNT}.
 */
export const RUN_COMMIT_NORMAL_HOME = '/home/ubuntu';

/**
 Why a port that does not say its command runs as root refuses the option.
 */
const DEFAULT_NORMAL_USER_REFUSAL = 'the command is not run as root there today';

//endregion Constants

//region Shell lines

/**
 One shell word quoted so a POSIX shell reads it back as that word alone.

 @param word - one shell word

 @returns the quoted word
 */
function quoted(word: string,): string {
  return `'${word.replaceAll(
    "'",
    `'\\''`,
  )}'`;
}

/**
 Lines that keep an existing normal account or make one, and give it passwordless
 `sudo`.

 @returns the shell lines, in order

 @example
 ```ts
 normalUserAccountLinesOf();
 ```
 */
export function normalUserAccountLinesOf(): readonly string[] {
  return [
    `if ! id ${RUN_COMMIT_NORMAL_ACCOUNT} >/dev/null 2>&1; then`,
    `  useradd --create-home --shell /bin/bash ${RUN_COMMIT_NORMAL_ACCOUNT}`,
    'fi',
    'mkdir --parents /etc/sudoers.d',
    `printf '%s\\n' '${RUN_COMMIT_NORMAL_ACCOUNT} ALL=(ALL) NOPASSWD:ALL' > /etc/sudoers.d/mvm-normal-user`,
    'chmod 0440 /etc/sudoers.d/mvm-normal-user',
  ];
}

/**
 Lines that enable lingering for the normal account and start its systemd user
 manager, or say in one line that this machine answers none.

 @returns the shell lines, in order

 @example
 ```ts
 normalUserManagerLinesOf();
 ```
 */
export function normalUserManagerLinesOf(): readonly string[] {
  return [
    `if [ ! -d /run/systemd/system ] || ! loginctl --no-ask-password enable-linger ${RUN_COMMIT_NORMAL_ACCOUNT} || ! systemctl --no-ask-password start "user@$(id --user ${RUN_COMMIT_NORMAL_ACCOUNT}).service"; then`,
    `  printf '%s\\n' 'mvm run-commit --as-normal-user: no systemd user manager answers on this machine, so systemctl --user and systemd-run --user fail inside the command' >&2`,
    'fi',
  ];
}

/**
 Lines that give the checkout, the account's home, Cargo's folder, the run's Git
 configuration and the temporary folders to the normal account.

 @param checkoutDirectory - folder of the checkout

 @param gitConfigPath - file of the run's global Git configuration

 @param markerDirectory - folder holding that file

 @param rootHome - home folder the setup runs in, whose way the account needs

 @param temporaryFolders - temporary folders of the command

 @returns the shell lines, in order

 @example
 ```ts
 normalUserOwnershipLinesOf({ checkoutDirectory: '/root/mvm-run-commit/repository', gitConfigPath: '/root/.mvm/gitconfig', markerDirectory: '/root/.mvm', rootHome: '/root', temporaryFolders: ['/tmp'] });
 ```
 */
export function normalUserOwnershipLinesOf({
  checkoutDirectory,
  gitConfigPath,
  markerDirectory,
  rootHome,
  temporaryFolders,
}: {
  readonly checkoutDirectory: string;
  readonly gitConfigPath: string;
  readonly markerDirectory: string;
  readonly rootHome: string;
  readonly temporaryFolders: readonly string[];
},): readonly string[] {
  /**
   Lines giving each folder to the account.
   */
  const temporaryLines: string[] = [];
  for (const folder of temporaryFolders) {
    temporaryLines.push(`if [ -d ${quoted(folder,)} ]; then chown ${RUN_COMMIT_NORMAL_ACCOUNT}:${RUN_COMMIT_NORMAL_ACCOUNT} ${quoted(folder,)}; chmod 1777 ${quoted(folder,)}; fi`,);
  }
  return [
    `chmod a+rx ${quoted(rootHome,)}`,
    `mkdir --parents ${quoted(RUN_COMMIT_NORMAL_HOME,)} ${quoted(`${rootHome}/.cargo`,)}`,
    `chown --recursive ${RUN_COMMIT_NORMAL_ACCOUNT}:${RUN_COMMIT_NORMAL_ACCOUNT} ${quoted(checkoutDirectory,)} ${quoted(RUN_COMMIT_NORMAL_HOME,)}`,
    `chown --recursive ${RUN_COMMIT_NORMAL_ACCOUNT}:${RUN_COMMIT_NORMAL_ACCOUNT} ${quoted(`${rootHome}/.cargo`,)}`,
    `chown ${RUN_COMMIT_NORMAL_ACCOUNT}:${RUN_COMMIT_NORMAL_ACCOUNT} ${quoted(markerDirectory,)} 2>/dev/null || true`,
    `chown ${RUN_COMMIT_NORMAL_ACCOUNT}:${RUN_COMMIT_NORMAL_ACCOUNT} ${quoted(gitConfigPath,)} 2>/dev/null || true`,
    `if [ -f ${quoted(`${checkoutDirectory}/pnpm-lock.yaml`,)} ] && command -v pnpm >/dev/null 2>&1; then`,
    `  mvm_pnpm_store="$(cd ${quoted(checkoutDirectory,)} && pnpm store path 2>/dev/null || true)"`,
    `  if [ -n "$mvm_pnpm_store" ] && [ -d "$mvm_pnpm_store" ]; then chown --recursive ${RUN_COMMIT_NORMAL_ACCOUNT}:${RUN_COMMIT_NORMAL_ACCOUNT} "$mvm_pnpm_store"; fi`,
    'fi',
    `if [ -d ${quoted(DEV_TOOLS_ROOT,)} ]; then chown --recursive ${RUN_COMMIT_NORMAL_ACCOUNT}:${RUN_COMMIT_NORMAL_ACCOUNT} ${quoted(DEV_TOOLS_ROOT,)}; fi`,
    ...temporaryLines,
  ];
}

/**
 The shell command line that runs one command line as the normal account with
 its home, user and logname, keeping every other exported value of the shell.

 @param commandLine - command line the guest's shell reads

 @returns the shell line to run

 @example
 ```ts
 normalUserCommandLineOf('uname -a');
 ```
 */
export function normalUserCommandLineOf(commandLine: string,): string {
  return `runuser --user ${RUN_COMMIT_NORMAL_ACCOUNT} -- env HOME=${RUN_COMMIT_NORMAL_HOME} USER=${RUN_COMMIT_NORMAL_ACCOUNT} LOGNAME=${RUN_COMMIT_NORMAL_ACCOUNT} PATH="$PATH" XDG_RUNTIME_DIR="/run/user/$(id --user ${RUN_COMMIT_NORMAL_ACCOUNT} 2>/dev/null)" DBUS_SESSION_BUS_ADDRESS="unix:path=/run/user/$(id --user ${RUN_COMMIT_NORMAL_ACCOUNT} 2>/dev/null)/bus" CARGO_HOME="$CARGO_HOME" RUSTUP_HOME="$RUSTUP_HOME" GIT_CONFIG_GLOBAL="$GIT_CONFIG_GLOBAL" GIT_CONFIG_NOSYSTEM="$GIT_CONFIG_NOSYSTEM" GIT_TERMINAL_PROMPT="$GIT_TERMINAL_PROMPT" GIT_LFS_SKIP_SMUDGE="$GIT_LFS_SKIP_SMUDGE" sh -c ${quoted(commandLine,)}`;
}

//endregion Shell lines

//region Refusal

/**
 One sentence saying why `--as-normal-user` cannot work on one provider.

 @param provider - provider word the offer names

 @param reason - why that provider cannot run the command as the account

 @returns the refusal sentence

 @example
 ```ts
 normalUserRefusalSentence({ provider: 'podman', reason: 'a container has no normal user account' });
 ```
 */
export function normalUserRefusalSentence({
  provider,
  reason,
}: {
  readonly provider: string;
  readonly reason?: string;
},): string {
  return `mvm run-commit --as-normal-user cannot run the command as a normal user on the ${provider} backend: ${reason ?? DEFAULT_NORMAL_USER_REFUSAL}`;
}

/**
 Keeps the offers whose command is a root command when the caller asked for the
 normal account, passing over each other offer in one sentence; throws the one
 sentence when none is left.

 @param attempts - offers in the order they are tried

 @param asNormalUser - whether the caller asked for the normal account

 @param notePassover - records one offer and why it was passed over

 @param rl - logger that says the one sentence

 @returns the offers that may run the run

 @throws Error when the caller asked for the normal account and no offer can run it

 @example
 ```ts
 attemptsThatCanRunAsNormalUser({ asNormalUser: true, attempts, notePassover, rl });
 ```
 */
export function attemptsThatCanRunAsNormalUser({
  asNormalUser,
  attempts,
  notePassover,
  rl,
}: {
  readonly asNormalUser: boolean;
  readonly attempts: readonly RunCommitAttempt[];
  readonly notePassover: (reason: string,) => void;
  readonly rl: { readonly info: (line: string,) => void; };
},): readonly RunCommitAttempt[] {
  if (!asNormalUser)
    return attempts;
  /**
   Offers whose command is a root command.
   */
  const kept: RunCommitAttempt[] = [];
  /**
   Offers passed over with their one sentence and reason.
   */
  const passed: {
    readonly provider: string;
    readonly reason: string;
    readonly sentence: string;
  }[] = [];
  for (const attempt of attempts) {
    /**
     What this offer's port says about the account its command runs as.
     */
    const {
      normalUserRefusal: reason = DEFAULT_NORMAL_USER_REFUSAL,
      runsCommandsAsRoot = false,
    } = attempt.port;
    if (runsCommandsAsRoot) {
      kept.push(attempt,);
      continue;
    }
    passed.push({
      provider: attempt.provider,
      reason,
      sentence: normalUserRefusalSentence({
        provider: attempt.provider,
        reason,
      },),
    },);
  }
  /**
   The first offer that was passed over, when one was.
   */
  const [firstPassed,] = passed;
  if ((kept.length === 0) && (firstPassed !== undefined))
    throw new Error(firstPassed.sentence,);
  for (const entry of passed) {
    rl.info(entry.sentence,);
    notePassover(`the ${entry.provider} provider: ${entry.reason}`,);
  }
  return kept;
}

//endregion Refusal
