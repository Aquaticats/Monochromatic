/**
 The name each of one call's logs has inside a machine's shared folder, and the word that makes a name a call's own.

 A machine's shared folder outlives many calls, and two calls of one machine may write at once (`bin/native-rented-machine.ts`,
 `runInTheMachine`). So the one thing that makes a log a call's own is a word only that call has: the token below, 128
 random bits written as hex. The name carries the action as well, so a person who reads a machine's folder knows what the
 file holds.

 The functions were the first region of `bin/native-rented-machine.ts` and moved here whole, because that file stands at
 the length limit the repository's linter gives a file and this is the one region of it that needs nothing else of the
 driver: three pure functions and the prefixes they write.

 Unapproved and non-final: the owner declares completion.

 @module
 */
import {
  randomBytes,
} from 'node:crypto';

import type {
  RentedAction,
} from './native-rented-machine-command.ts';

/**
 The prefix of the log one call's action writes inside the machine's shared folder.

 The name a call writes is the prefix, the action and that call's own token (`{@link actionLogOf}`): the machine's
 folder outlives many calls, and a name one call alone can be at is what keeps two calls from reading each other's lines
 and each other's status line (issue 6863).
 */
const ACTION_LOG_PREFIX = 'rented-action';

/**
 The prefix of the log one call's shared preparation writes inside the machine's shared folder.

 The preparation runs for every call, not once per machine, so two calls of one machine prepare at once and would read
 each other's status line the same way an action's log did (`{@link prepareLogOf}`).
 */
const PREPARE_LOG_PREFIX = 'rented-prepare';

/**
 The prefix of the log one rented gate's call streams inside the machine's shared folder.

 A gate and a checks call of one machine write two scripts, and both would stream into one name: the everyday route's own
 two calls met that shape as issue 6863, where each printed the other's lines. The two gate calls therefore carry a token
 as the actions do ({@link gateStreamLogOf}).
 */
const GATE_STREAM_LOG_PREFIX = 'rented-gate-stream';

/**
 The prefix of the log one call's commit fetch writes inside the machine's shared folder.

 Every everyday action and every gate call fetches the commit in a step of its own before its script runs, so the log
 carries the call's own token as the action and preparation logs do.
 */
const FETCH_LOG_PREFIX = 'rented-fetch';

/**
 The bytes of one call's token, which is the part of a log's name only that call has.

 Sixteen bytes is 128 random bits, so no two calls of a machine, of a worktree or of the whole project share a word; the
 token is written as hex, which every shell and every file system reads as one word.
 */
const CALL_TOKEN_BYTES = 16;

/**
 The word that tells one call from every other call, in the names of the logs it writes.

 A machine's shared folder outlives many calls: a round's second call finds it as the first left it, and another round
 may adopt the same machine. So the one thing that makes a log a call's own is a word only that call has, which is this
 token: 128 random bits, written as hex, so it is one word to every shell and one name to every file system.

 @returns the token this call's logs carry

 @example
 ```ts
 const callToken = callTokenOf(); // '9f2c1d0e5b7a4c3f8d6e1a2b3c4d5e6f'
 ```
 */
export function callTokenOf(): string {
  return randomBytes(CALL_TOKEN_BYTES,)
    .toString('hex',);
}

/**
 The log one call's action writes inside the machine's shared folder.

 The action is in the name so a person who reads a machine's folder knows what the file holds, and the call's own token
 is in it so no other call of this machine shares the path: two calls of one action write two files, and a call reads
 only the file its own step wrote.

 @param action - the action the call runs

 @param callToken - the word this call alone has

 @returns the log's name inside the machine's shared folder

 @example
 ```ts
 actionLogOf({ action: 'clippy', callToken: '9f2c' }); // 'rented-action-clippy-9f2c.log'
 ```
 */
export function actionLogOf({
  action,
  callToken,
}: {
  readonly action: RentedAction;
  readonly callToken: string;
},): string {
  return `${ACTION_LOG_PREFIX}-${action}-${callToken}.log`;
}

/**
 The log one rented gate's call streams, which holds the machine's own lines and the status the script ended with.

 A `gate` call and a `checks` call of one machine write their own scripts, and each names its own log: a name two calls
 could both be at would let each read the other's status line, which is the shape issue 6863 recorded for the everyday
 actions.

 @param callToken - the word this call alone has

 @returns the log's name inside the machine's shared folder

 @example
 ```ts
 gateStreamLogOf({ callToken: '9f2c' }); // 'rented-gate-stream-9f2c.log'
 ```
 */
export function gateStreamLogOf({ callToken, }: { readonly callToken: string; },): string {
  return `${GATE_STREAM_LOG_PREFIX}-${callToken}.log`;
}

/**
 The log one call's shared preparation writes inside the machine's shared folder.

 The preparation runs for every call rather than once per machine, so two calls of one machine prepare at once, and each
 reads its own log's status line rather than the other's.

 @param callToken - the word this call alone has

 @returns the log's name inside the machine's shared folder

 @example
 ```ts
 prepareLogOf({ callToken: '9f2c' }); // 'rented-prepare-9f2c.log'
 ```
 */
export function prepareLogOf({ callToken, }: { readonly callToken: string; },): string {
  return `${PREPARE_LOG_PREFIX}-${callToken}.log`;
}

/**
 The log one call's commit fetch writes inside the machine's shared folder.

 @param callToken - the word this call alone has

 @returns the log's name inside the machine's shared folder

 @example
 ```ts
 fetchLogOf({ callToken: '9f2c' }); // 'rented-fetch-9f2c.log'
 ```
 */
export function fetchLogOf({ callToken, }: { readonly callToken: string; },): string {
  return `${FETCH_LOG_PREFIX}-${callToken}.log`;
}
