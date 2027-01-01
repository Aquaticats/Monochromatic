/**
 What tells an `exec` that a machine was made by `run-commit`, and which account
 and checkout its command used: one record field read from this computer's
 provider record and turned into one guest command line.

 @module
 */

import { shellLineFromWords, } from '../../exec-shell.ts';
import {
  createProviderRecordStore,
  NO_PROVIDER_RECORD,
  type ProviderRecordStore,
} from '../provider-records.ts';
import { RUN_COMMIT_REPOSITORY_DIR, } from './commit-checkout.ts';
import { RUN_COMMIT_NORMAL_ACCOUNT, } from './normal-user.ts';
import type { RunCommitPort, } from './port.ts';

//region Constants

/**
 Account a `run-commit` command runs as without `--as-normal-user`.
 */
export const RUN_COMMIT_ROOT_ACCOUNT = 'root';

/**
 Returned when a machine carries no run-commit command account.
 */
export const NO_RUN_COMMIT_COMMAND_CONTEXT: unique symbol = Symbol(
  'returned when a machine carries no run-commit command account',
);

/**
 Returned when a port's guest runs no shared POSIX scripts, so its record names
 no command account.
 */
export const NO_RUN_COMMIT_COMMAND_USER: unique symbol = Symbol(
  'returned when a port runs no shared POSIX scripts',
);

//endregion Constants

//region Shapes

/**
 The account and checkout a `run-commit` machine's command used.
 */
export type RunCommitCommandContext = {
  readonly directory: string;
  readonly user: string;
};

//endregion Shapes

//region Reading

/**
 The account a `run-commit` command runs as.

 @param asNormalUser - whether the caller asked for the normal account

 @returns `root` or `ubuntu`

 @example
 ```ts
 runCommitCommandUserOf({ asNormalUser: true }); // 'ubuntu'
 ```
 */
export function runCommitCommandUserOf({
  asNormalUser,
}: {
  readonly asNormalUser: boolean;
},): string {
  return asNormalUser ? RUN_COMMIT_NORMAL_ACCOUNT : RUN_COMMIT_ROOT_ACCOUNT;
}

/**
 The account a port's `run-commit` record may name, or nothing when its guest
 runs its own scripts instead of the shared POSIX ones.

 @param asNormalUser - whether the caller asked for the normal account

 @param port - chosen provider port

 @returns `root` or `ubuntu`, or {@link NO_RUN_COMMIT_COMMAND_USER} for a guest without the shared POSIX scripts

 @example
 ```ts
 runCommitCommandUserForPortOf({ asNormalUser: false, port: beamRunCommitPort }); // 'root'
 ```
 */
export function runCommitCommandUserForPortOf({
  asNormalUser,
  port,
}: {
  readonly asNormalUser: boolean;
  readonly port: Pick<RunCommitPort, 'guestPathStyle' | 'guestScriptsOf'>;
},): string | typeof NO_RUN_COMMIT_COMMAND_USER {
  if ((port.guestPathStyle === 'windows') || (port.guestScriptsOf !== undefined))
    return NO_RUN_COMMIT_COMMAND_USER;
  return runCommitCommandUserOf({ asNormalUser, },);
}

/**
 Reads the provider record of one machine on this computer and answers what it
 says about a `run-commit` command.

 @param name - machine name without mvm's prefix

 @param records - provider record store, defaulting to this account's folder

 @returns the account and checkout, or {@link NO_RUN_COMMIT_COMMAND_CONTEXT}
 for a machine with no such record

 @example
 ```ts
 await runCommitCommandContextOfName({ name: 'wt-e1a2b3c4' });
 ```
 */
export async function runCommitCommandContextOfName({
  name,
  records = createProviderRecordStore(),
}: {
  readonly name: string;
  readonly records?: ProviderRecordStore;
},): Promise<RunCommitCommandContext | typeof NO_RUN_COMMIT_COMMAND_CONTEXT> {
  /**
   Record of the machine, when one stands.
   */
  const record = await records.read(name,);
  if (record === NO_PROVIDER_RECORD)
    return NO_RUN_COMMIT_COMMAND_CONTEXT;
  /**
   Account the record names, when it names a run-commit command account.
   */
  const user = record.commandUser;
  if ((user !== RUN_COMMIT_ROOT_ACCOUNT) && (user !== RUN_COMMIT_NORMAL_ACCOUNT))
    return NO_RUN_COMMIT_COMMAND_CONTEXT;
  return {
    directory: RUN_COMMIT_REPOSITORY_DIR,
    user,
  };
}

//endregion Reading

//region Command

/**
 Quotes one shell word.

 @param word - shell word

 @returns the word single-quoted

 @example
 ```ts
 shellQuoted(`it's`); // `'it'\\''s'`
 ```
 */
function shellQuoted(word: string,): string {
  return `'${word.replaceAll(
    "'",
    `'\\''`,
  )}'`;
}

/**
 Wraps a guest command line so a `run-commit` machine starts it as the account
 that ran its command, in its checkout, and says which account and who owns the
 checkout when it cannot. A machine `create` made gets the line unchanged.

 @param command - line the guest's shell reads

 @param context - account and checkout of a run-commit machine, when one stands

 @returns the line to run

 @example
 ```ts
 commandInRunCommitMachineOf({ command: 'uname -a', context: { directory: '/root/mvm-run-commit/repository', user: 'root' } });
 ```
 */
export function commandInRunCommitMachineOf({
  command,
  context,
}: {
  readonly command: string;
  readonly context?: RunCommitCommandContext | typeof NO_RUN_COMMIT_COMMAND_CONTEXT;
},): string {
  if ((context === undefined) || (context === NO_RUN_COMMIT_COMMAND_CONTEXT))
    return command;
  /**
   Checkout named in the line.
   */
  const directory = shellQuoted(context.directory,);
  /**
   Account named in the line.
   */
  const user = shellQuoted(context.user,);
  /**
   Command run after entering the checkout.
   */
  const inside = `cd -- ${directory} && sh -c ${shellQuoted(command,)}`;

  /**
   Lines that check the checkout owner before any command runs.
   */
  const check = [
    `mvm_checkout=${directory}`,
    `mvm_owner="$(stat --format='%U' -- "$mvm_checkout" 2>/dev/null || printf unknown)"`,
    `if [ ! -d "$mvm_checkout" ]; then printf '%s\\n' "mvm cannot run the command as ${context.user} in ${context.directory}: the checkout is missing; the checkout is owned by $mvm_owner" >&2; exit 1; fi`,
    `if [ "$mvm_owner" != ${user} ]; then printf '%s\\n' "mvm cannot run the command as ${context.user} in ${context.directory}: the checkout is owned by $mvm_owner" >&2; exit 1; fi`,
    `mvm_current="$(id --user --name 2>/dev/null || id --user)"`,
    `if [ "$mvm_current" = ${user} ]; then ${inside}`,
  ];
  if (context.user === RUN_COMMIT_ROOT_ACCOUNT) {
    check.push(
      `elif [ "$mvm_current" = root ]; then ${inside}`,
      `elif command -v sudo >/dev/null 2>&1 && sudo --non-interactive -- true; then sudo --non-interactive -- sh -c ${shellQuoted(inside,)}`,
      `else printf '%s\\n' "mvm cannot run the command as ${context.user} in ${context.directory}: this account cannot become ${context.user}; the checkout is owned by $mvm_owner" >&2; exit 1; fi`,
    );
  }
  else {
    check.push(
      `elif [ "$mvm_current" = root ] && command -v runuser >/dev/null 2>&1; then runuser --user ${RUN_COMMIT_NORMAL_ACCOUNT} -- env HOME=/home/${RUN_COMMIT_NORMAL_ACCOUNT} USER=${RUN_COMMIT_NORMAL_ACCOUNT} LOGNAME=${RUN_COMMIT_NORMAL_ACCOUNT} PATH="$PATH" sh -c ${shellQuoted(inside,)}`,
      `else printf '%s\\n' "mvm cannot run the command as ${context.user} in ${context.directory}: this account cannot become ${context.user}; the checkout is owned by $mvm_owner" >&2; exit 1; fi`,
    );
  }
  return check.join('\n',);
}

/**
 The words one typed `exec` hands a provider: unchanged for a machine that is no
 `run-commit` machine, or one wrapped line that starts in its account and
 checkout.

 @param name - machine name without mvm's prefix

 @param words - words the caller typed

 @param records - provider record store, defaulting to this account's folder

 @returns words the provider turns into the guest's line

 @example
 ```ts
 await wordsInRunCommitMachineOf({ name: 'wt-e1a2b3c4', words: ['uname -a'] });
 ```
 */
export async function wordsInRunCommitMachineOf({
  name,
  words,
  records = createProviderRecordStore(),
}: {
  readonly name: string;
  readonly words: readonly string[];
  readonly records?: ProviderRecordStore;
},): Promise<readonly string[]> {
  /**
   Account and checkout this computer's record names.
   */
  const context = await runCommitCommandContextOfName({
    name,
    records,
  },);
  if (context === NO_RUN_COMMIT_COMMAND_CONTEXT)
    return words;
  return [commandInRunCommitMachineOf({
    command: shellLineFromWords({
      osFamily: 'linux',
      words,
    },),
    context,
  }),];
}

//endregion Command
