/**
 The folder inside a guest every pushed file lands in and every pulled log comes from, made where no share is mounted
 there.

 A libvirt guest's folder is the virtiofs share `mvm create` mounts, so nothing is made: the host writes into the share
 and the guest reads `/mnt/shared`. A guest `mvm` reaches over `ssh` has no share, and its account cannot write outside
 its own home, so the same folder is made once as root, owned by the account every `scp` and `ssh` runs as. A guest
 script then names `/mnt/shared` on either backend, which is why this is one command and not two code paths in every arm.

 The command itself is the backend's ({@link GuestBackend.makesTheSharedFolder}), and this module is the one place that
 runs it: once per guest for the life of the process, because every step that pushes into the folder needs it and a
 second `install --directory` would only repeat what the first did.
 */
import {
  type GuestBackend,
  guestBackend,
} from './mvm-guest-backend.ts';
import { join, } from 'node:path';

import type { GuestFacts, } from './mvm-guest-guest-facts.ts';
import {
  readLog,
  runStepCommand,
} from './mvm-guest-step-command.ts';
import { HOST_COMMAND_TIMEOUT_MS, } from './mvm-guest-bounds.ts';

/**
 The log the folder-making command writes, which a refusal reads `mvm`'s own words out of.
 */
const SHARED_FOLDER_LOG = 'guest-shared-folder.log';

/**
 The guests this process has already made the folder in, so a run of several pushes makes it once.
 */
const prepared: Set<string> = new Set<string>();

/**
 How one guest command is started, so a test can hold what this module asks for without a guest.
 */
export type GuestStepRunner = (run: {
  readonly chosen: GuestFacts;
  readonly argumentWords: readonly string[];
  readonly backend: GuestBackend;
}) => Promise<number>;

/**
 What the machine answered the command with, read out of the log the command wrote.
 */
export type GuestStepAnswer = (run: { readonly chosen: GuestFacts; },) => Promise<string>;

/**
 Start one command inside the guest through `mvm exec`, its answer kept in its own log: the folder's making normally
 prints nothing a run reads, and what a refused one printed is what a person needs.

 @param chosen - the run's guest and log folder

 @param argumentWords - the command's words, run as root where the backend needs asking

 @param backend - the backend this run drives, whose words select it and whose root words start the command

 @returns the status the command exited with

 @example
 ```ts
 const status = await aGuestCommand({ chosen, argumentWords: ['install', '--directory', '/mnt/shared'], backend });
 ```
 */
async function aGuestCommand({
  chosen,
  argumentWords,
  backend,
}: {
  readonly chosen: GuestFacts;
  readonly argumentWords: readonly string[];
  readonly backend: GuestBackend;
},): Promise<number> {
  return await runStepCommand({
    logDirectory: chosen.logDir,
    program: 'mvm',
    argumentWords: [
      ...backend.mvmArgumentWords,
      'exec',
      chosen.name,
      '--',
      ...backend.rootWords,
      ...argumentWords,
    ],
    log: SHARED_FOLDER_LOG,
    timeoutMilliseconds: HOST_COMMAND_TIMEOUT_MS,
  },);
}

/**
 What the machine answered the folder-making command with, which is empty text when no log was written.

 A read of a provider that failed is not a fact about the folder: `mvm exec` answers a failed read of the machine the
 same way it answers a command that ran and failed, so the log it left is the only thing that tells the two apart.

 @param chosen - the run's guest and log folder

 @returns the log's whole text, or empty text when the log could not be read

 @example
 ```ts
 const said = await aGuestAnswer({ chosen });
 ```
 */
async function aGuestAnswer({ chosen, }: { readonly chosen: GuestFacts; },): Promise<string> {
  /**
   The log's text, or the failure that kept this process from reading it, which is read as nothing said.
   */
  const [read] = await Promise.allSettled([
    readLog({
      path: join(
        chosen.logDir,
        SHARED_FOLDER_LOG,
      ),
    }),
  ],);
  return (read.status === 'fulfilled') ? read.value : '';
}

/**
 Make the folder a guest's pushed files land in, where the backend does not mount one there.

 A backend that mounts a share makes nothing, and a guest this process has already prepared is left alone. The status is
 read rather than ignored: a folder that could not be made is a push that would fail later with a path that does not
 exist, and naming the command and its status is what a person needs.

 @param chosen - the run's guest and log folder

 @param backend - the backend this run drives, which decides whether anything is made

 @param run - how one guest command is started, which a test replaces to hold the words

 @throws Error naming the command and its status when the folder could not be made

 @example
 ```ts
 await ensureTheGuestSharedFolder({ chosen, backend });
 ```
 */
export async function ensureTheGuestSharedFolder({
  chosen,
  backend = guestBackend(),
  run = aGuestCommand,
  said = aGuestAnswer,
}: {
  readonly chosen: GuestFacts;
  readonly backend?: GuestBackend;
  readonly run?: GuestStepRunner;
  readonly said?: GuestStepAnswer;
}): Promise<void> {
  if (backend.makesTheSharedFolder === undefined)
    return;
  /**
   The command this backend runs to make the folder.
   */
  const command = backend.makesTheSharedFolder;
  if (prepared.has(chosen.name,))
    return;
  // Marked before the run rather than after: a run that refused is the one a person reads, and another push in the same
  // process must not hide it behind a second attempt that would refuse the same way.
  prepared.add(chosen.name,);
  /**
   The status the command exited with.
   */
  const status = await run({
    chosen,
    argumentWords: command,
    backend,
  },);
  if (status !== 0) {
    /**
     The words that select the backend, as one word.
     */
    const backendWords = backend.mvmArgumentWords
      .join(' ',);
    /**
     The command as a person would type it, which the refusal names in full.
     */
    const refused = [
      ...backend.rootWords,
      ...command,
    ].join(' ',);
    /**
     What the machine answered, which names a read of the provider that failed where that is what happened.
     */
    const answered = (await said({ chosen, },)).trim();
    throw new Error(
      `mvm ${backendWords} exec ${chosen.name} -- ${refused} exited ${String(status,)}: the machine did not make ${backend.guestSharedFolder}, so no pushed file could reach it${(answered.length === 0) ? '' : `; mvm said: ${answered}`}; '${chosen.name}' stands, so running the same command again is what a read the provider did not answer asks for`,
    );
  }
}

/**
 Forget the guests this process prepared, so a test of a second run starts from a clean process.

 @example
 ```ts
 forgetPreparedGuests();
 ```
 */
export function forgetPreparedGuests(): void {
  prepared.clear();
}
