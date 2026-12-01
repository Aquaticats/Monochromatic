/**
 Waiting for the action a Hetzner delete answers with to report its server gone.

 Hetzner's `delete_server` operation answers `DELETE /servers/{id}` with a 200 body
 holding an action, and the server leaves the account when that action reports
 `success`. A destroy that returned at the delete's acceptance therefore said a
 machine was gone while the action it had been given was still running, and a run
 that checked whether anything of its own was left could find it still there.

 A wait here follows the action itself, never the project's listing: the provider
 answers a delete with one action per server, and `GET /actions/{id}` is what both
 `./api.ts` and `./types.ts` read it from.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { wait, } from '@monochromatic-dev/async-time-core/ts';
import {
  tagged,
  type Logger,
} from '@monochromatic-dev/logger-core/ts';

import {
  POLL_INTERVAL_MS,
  readAction,
} from './api.ts';

/**
 Logger root for mvm after removing the package log shim.

 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, },);
 ```
 */
const l = tagged({ tag: 'mvm', },);

//region Constants

/**
 How long to wait for the action a delete answers with to report its server gone.

 No Hetzner delete has been timed, and a billed run there is not authorised:
 `doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`
 records "no Hetzner trial is authorised." So the value rests on what is on
 record, and none of it is a measurement of a Hetzner delete:

 - the same 300 000 ms this backend already gives any action it waits on
   (`ACTION_TIMEOUT_MS` in `./api.ts`), which a create and a clone both read;
 - the closest measured cloud delete on record, OVHcloud's, which took 11.7 s to
   19.8 s over its three measured deletes (`DELETE_TIMEOUT_MS` in
   `../ovh/delete-wait.ts`), so five minutes is more than an order of magnitude
   past a delete at a cloud provider when it goes well;
 - Hetzner's own description of the call, "This immediately removes the Server
   from your account" (`https://docs.hetzner.cloud/cloud.spec.json`, the
   `delete_server` operation), so the action is expected to be short and this
   bound is a backstop rather than a plan.

 A server whose action has not reported `success` at this bound is reported as not
 gone, with the machine named and the command that answers it, rather than waited
 on for ever. The wait reads one action per server per interval, so a sweep over
 many servers spends its bound once rather than once per server: every delete is
 sent before any action is read ({@link waitForDeleteActions} is given them all).
 */
const DELETE_TIMEOUT_MS = 300_000;

//endregion Constants

//region Shapes

/**
 One server a delete has been accepted for, and the action that reports it gone.
 */
export type DeletedServer = {
  /**
   Action id the delete answered with, which the wait reads.
   */
  readonly actionId: number;
  /**
   VM name without the mvm- prefix, named in the messages.
   */
  readonly name: string;
};

/**
 One server whose delete action has not reported `success`, with the status its
 last read gave.
 */
export type UnfinishedDelete = {
  /**
   Action id the delete answered with.
   */
  readonly actionId: number;
  /**
   VM name without the mvm- prefix.
   */
  readonly name: string;
  /**
   Status the last read of the action gave.
   */
  readonly status: string;
};

//endregion Shapes

//region What the wait says at its bound

/**
 Says why a wait for accepted deletes gave up: each server still standing, the
 action its delete answered with, the status that action last reported, and the
 commands that answer it.
 
 @param pending - servers whose action the last read put at a status that is not `success`
 
 @param timeoutMs - how long the wait had
 
 @returns the sentence the wait throws
 
 @example
 ```ts
 deleteActionsTimeoutMessage({ pending: [{ actionId: 70, name: 'dev-01', status: 'running' }], timeoutMs: 300_000 });
 ```
 */
export function deleteActionsTimeoutMessage({
  pending,
  timeoutMs,
}: {
  readonly pending: readonly UnfinishedDelete[];
  readonly timeoutMs: number;
},): string {
  /**
   VM names, in the order the wait was given them.
   */
  const names = pending.map(function nameOf(entry,) {
    return entry.name;
  },);
  /**
   Where each server's delete action stood at the last read.
   */
  const places = pending.map(function nameAndStatus(entry,) {
    return `${entry.name} at ${entry.status} (action ${String(entry.actionId,)})`;
  },);
  /**
   One command per server, so a reader can repeat any of them.
   */
  const commands = names.map(function destroyCommand(name,) {
    return `mvm --backend hetzner destroy ${name}`;
  },);
  return `deleting ${names.join(', ',)} did not finish within ${String(timeoutMs,)}ms; the last read of Hetzner's action put ${places.join(', ',)}. A server that is not deleted is still billed. Check the project with mvm --backend hetzner list, and delete again with ${commands.join(', ',)}.`;
}

//endregion What the wait says at its bound

//region Waiting for a delete

/**
 Waits for the actions that accepted deletes answered with to report their
 servers gone, saying each action's status once.

 A server is gone when its action reports `success`, which is the state Hetzner's
 own `delete_server` operation ends in. An action still `running` is still
 deleting the server, so its status is said once and the wait reads again. An
 action that reports `error` ends the wait at once with what the provider said:
 the server is still there, and no number of reads changes that. A read the
 provider does not answer also ends the wait, naming the server it could not read
 the action of, because the destroy may not report a machine gone that it could
 not read.
 
 @param deletes - servers whose deletes Hetzner has accepted, each with the action
 its delete answered
 
 @param pollIntervalMs - delay between reads of the actions, {@link POLL_INTERVAL_MS} by default
 
 @param rl - logger for the status lines, a module one by default
 
 @param timeoutMs - how long to read before giving up, {@link DELETE_TIMEOUT_MS} by default
 
 @throws Error from {@link deleteActionsTimeoutMessage} when an action is not
 finished at the bound
 
 @throws Error when an action reports `error`, naming the server, the action and
 the provider's own words
 
 @throws Error when a read of an action fails, naming the server and the action,
 with the reason it failed as its cause
 
 @throws Error when a read of one action answers another action's body, which
 says nothing about the server that action deletes
 
 @example
 ```ts
 await waitForDeleteActions({ deletes: [{ actionId: 70, name: 'dev-01' }] });
 ```
 */
export async function waitForDeleteActions({
  deletes,
  pollIntervalMs = POLL_INTERVAL_MS,
  rl,
  timeoutMs = DELETE_TIMEOUT_MS,
}: {
  readonly deletes: readonly DeletedServer[];
  readonly pollIntervalMs?: number;
  readonly rl?: Logger;
  readonly timeoutMs?: number;
},): Promise<void> {
  /**
   Logger scoped to this wait so its lines are namespaced.
   */
  const logger = rl ?? tagged({
    tag: waitForDeleteActions.name,
    l,
  },);
  /**
   Deadline after which the wait gives up and names what is still deleting.
   */
  const deadline = Date.now() + timeoutMs;
  /**
   Servers whose action has reported `success`, by action id, which the wait stops
   reading.
   */
  const gone = new Set<number>();
  /**
   Servers the last read put at a status that is not `success`, by action id, each
   with that status: only a read fills one, so every entry here was read at least
   once and this map is what the bound's sentence names.
   */
  const unfinished = new Map<number, UnfinishedDelete>();
  /**
   Statuses already said, per action id, so a status met twice is said once.
   */
  const said = new Map<number, string>();
  do {
    /**
     One read per action still pending, all of them at once, so a sweep over many
     servers asks each of them once per interval rather than once per server in
     turn.
     */
    // oxlint-disable-next-line no-await-in-loop -- deliberate serial reading of one interval after another
    const reads = await Promise.all(
      deletes
        .filter(function pending(entry,) {
          return !gone.has(entry.actionId,);
        },)
        .map(async function readOne(target,) {
          try {
            return {
              action: await readAction({ id: target.actionId, },),
              target,
            };
          }
          catch (error) {
            throw new Error(
              `reading Hetzner's action ${String(target.actionId,)} for ${target.name} failed: ${
                caughtValueText(error,)
              }; the server may still be there, and mvm --backend hetzner list names what the project holds`,
              { cause: error, },
            );
          }
        },),
    );
    for (const {
      action,
      target,
    } of reads) {
      if (action.id !== target.actionId) {
        throw new Error(
          `the read of Hetzner's action ${String(target.actionId,)} for ${target.name} answered action ${
            String(action.id,)
          } instead, so where that server stands was never read; mvm --backend hetzner list names what the project holds`,
        );
      }
      if (action.status === 'success') {
        gone.add(target.actionId,);
        unfinished.delete(target.actionId,);
        continue;
      }
      if (action.status === 'error') {
        throw new Error(
          `Hetzner answered the delete of ${target.name} with action ${
            String(target.actionId,)
          }, and that action failed: ${
            action.error
              ?.message
              ?? 'the provider gave no error message'
          }; the server may still be there, and mvm --backend hetzner list names what the project holds`,
        );
      }
      unfinished.set(
        target.actionId,
        {
          actionId: target.actionId,
          name: target.name,
          status: action.status,
        },
      );
      if (action.status !== said.get(target.actionId,)) {
        logger.info(
          `Hetzner's action ${String(target.actionId,)} is still deleting ${target.name}: it reports ${action.status}`,
        );
        said.set(
          target.actionId,
          action.status,
        );
      }
    }
    if (gone.size === deletes.length)
      return;
    // oxlint-disable-next-line no-await-in-loop -- deliberate serial reading of one interval after another
    await wait(pollIntervalMs,);
  } while (Date.now() < deadline);
  throw new Error(
    deleteActionsTimeoutMessage({
      pending: [...unfinished.values(),],
      timeoutMs,
    },),
  );
}

//endregion Waiting for a delete
