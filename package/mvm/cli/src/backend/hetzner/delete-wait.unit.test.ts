/**
 The wait that ends an accepted Hetzner delete: it reads the action the delete was
 answered with until that action reports the server gone, says each status once,
 and stops at its own bound with a sentence naming the machine.

 Every answer here is a stand-in this file writes by hand from the shape the
 backend reads: an `action` object holding `id`, `status` and `error`
 (`backend/hetzner/types.ts`, `HetznerAction`) under the `action` key that
 `backend/hetzner/api.ts` reads, which is the body Hetzner's own OpenAPI document
 gives `get_action` (`https://docs.hetzner.cloud/cloud.spec.json`). No recording
 and no provider request exists anywhere in this file.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import type { Logger, } from '@monochromatic-dev/logger-core/ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { waitForDeleteActions, } from '../../../dist/final/node/index.mjs';

//region Fixtures

/**
 One action status the stand-in answers, in order, one read at a time.
 */
type ActionAnswer = {
  /**
   Status this read reports.
   */
  readonly status: 'error' | 'running' | 'success';
};

/**
 Sets `HCLOUD_TOKEN` for a `using` scope so `requireToken` passes, restoring after.
 */
function withToken(): Disposable {
  /**
   The value the variable held before this scope, when it held one.
   */
  const prior = process.env.HCLOUD_TOKEN;
  process.env.HCLOUD_TOKEN = 'tok-test';
  return {
    [Symbol.dispose]() {
      if (prior === undefined) {
        Reflect.deleteProperty(process.env, 'HCLOUD_TOKEN',);
      }
      else {
        process.env.HCLOUD_TOKEN = prior;
      }
    },
  };
}

/**
 One recorded fetch invocation.
 */
type Call = {
  readonly method: string;
  readonly url: string;
};

/**
 Fetch stub recorder: replaceable global fetch plus the recorded calls.
 */
type FetchMock = Disposable & { readonly calls: readonly Call[] };

/**
 Replaces global fetch with one that answers each action read from a list of
 answers, the last repeating, and records every call; restores on dispose.

 @param answers - statuses the action endpoint answers, in order

 @param answeredActionId - id the answer's action body carries, 70 by default, so a
 case can show a body of another action

 @returns the recorded calls, and the restore that dispose runs

 @example
 ```ts
 using mock = installActionStandIn([{ status: 'running' }, { status: 'success' }]);
 ```
 */
function installActionStandIn(
  answers: readonly ActionAnswer[],
  answeredActionId = 70,
): FetchMock {
  /**
   Calls the child made, oldest first.
   */
  const calls: Call[] = [];
  /**
   Fetch this stub replaced, restored when the scope ends.
   */
  const original = globalThis.fetch;
  /**
   Reads answered so far, kept in one object so no `let` sits at this function's
   root.
   */
  const answered = { count: 0, };
  globalThis.fetch = (async function stubFetch(input: unknown, init?: RequestInit,) {
    calls.push({
      method: init?.method ?? 'GET',
      url: String(input,),
    },);
    /**
     The answer this read gives, the last one repeating.
     */
    const answer = answers.at(
      Math.min(
        answered.count,
        answers.length - 1,
      ),
    );
    answered.count += 1;
    return Response.json(
      {
        action: {
          error: (answer?.status === 'error')
            ? {
              code: 'action_failed',
              message: 'the stand-in says the delete action failed',
            }
            : null,
          id: answeredActionId,
          status: answer?.status ?? 'success',
        },
      },
    );
  }) as unknown as typeof fetch;
  return {
    calls,
    [Symbol.dispose]() {
      globalThis.fetch = original;
    },
  };
}

/**
 Replaces global fetch with one that refuses every read, as a provider that answers
 a server error does; restores on dispose.

 @returns the recorded calls, and the restore that dispose runs

 @example
 ```ts
 using mock = installRefusingStandIn();
 ```
 */
function installRefusingStandIn(): FetchMock {
  /**
   Calls the child made, oldest first.
   */
  const calls: Call[] = [];
  /**
   Fetch this stub replaced, restored when the scope ends.
   */
  const original = globalThis.fetch;
  globalThis.fetch = (async function refusingFetch(input: unknown, init?: RequestInit,) {
    calls.push({
      method: init?.method ?? 'GET',
      url: String(input,),
    },);
    return Response.json(
      { error: { code: 'service_error', message: 'the stand-in answered 503', }, },
      { status: 503, },
    );
  }) as unknown as typeof fetch;
  return {
    calls,
    [Symbol.dispose]() {
      globalThis.fetch = original;
    },
  };
}

/**
 A logger that keeps every message it is given, so a case can read what a wait said.

 @param said - list the messages are appended to, in order

 @returns a logger whose level methods append and whose flush resolves

 @example
 ```ts
 const said: string[] = [];
 waitForDeleteActions({ deletes, rl: recordingLogger(said) });
 ```
 */
function recordingLogger(said: string[],): Logger {
  return {
    debug: function record(message: string,): void {
      said.push(message,);
    },
    error: function record(message: string,): void {
      said.push(message,);
    },
    fatal: function record(message: string,): void {
      said.push(message,);
    },
    flush: function flushed(): Promise<void> {
      return Promise.resolve();
    },
    info: function record(message: string,): void {
      said.push(message,);
    },
    trace: function record(message: string,): void {
      said.push(message,);
    },
    warn: function record(message: string,): void {
      said.push(message,);
    },
  };
}

/**
 The message a rejected wait carried.

 @param run - the wait to run

 @returns the text of the error it threw

 @example
 ```ts
 const error = await errorFrom({ run: () => waitForDeleteActions({ deletes }) });
 ```
 */
async function errorFrom({ run, }: {
  readonly run: () => Promise<void>;
},): Promise<unknown> {
  try {
    await run();
  }
  catch (error) {
    return error;
  }
  return undefined;
}

/**
 The reads of the action endpoint among the recorded calls.

 @param calls - recorded calls

 @returns the action reads, oldest first

 @example
 ```ts
 actionReads({ calls: mock.calls });
 ```
 */
function actionReads({ calls, }: { readonly calls: readonly Call[]; },): readonly Call[] {
  return calls.filter(function readsAction(call,) {
    return new URL(call.url,).pathname
      .startsWith('/v1/actions/',);
  },);
}

//endregion Fixtures

await describe({
  name: waitForDeleteActions.name,
  concurrency: 1,
  children: [
    //region One server

    it({
      name: 'says a status once and returns when the action reports the server gone',
      fn: async () => {
        using _token = withToken();
        using mock = installActionStandIn([
          { status: 'running', },
          { status: 'running', },
          { status: 'success', },
        ],);
        /**
         What the wait said, in order.
         */
        const said: string[] = [];
        await waitForDeleteActions({
          deletes: [{ actionId: 70, name: 'dev', },],
          pollIntervalMs: 1,
          rl: recordingLogger(said,),
        },);
        expect(actionReads({ calls: mock.calls, },),).toHaveLength(3,);
        // The status met three times is said once.
        expect(said,).toStrictEqual(["Hetzner's action 70 is still deleting dev: it reports running",],);
      },
    },),

    it({
      name: 'returns at once when the first read of the action reports success',
      fn: async () => {
        using _token = withToken();
        using mock = installActionStandIn([{ status: 'success', },],);
        /**
         What the wait said, in order.
         */
        const said: string[] = [];
        await waitForDeleteActions({
          deletes: [{ actionId: 70, name: 'dev', },],
          pollIntervalMs: 1,
          rl: recordingLogger(said,),
        },);
        expect(actionReads({ calls: mock.calls, },),).toHaveLength(1,);
        expect(said,).toStrictEqual([],);
      },
    },),

    it({
      name: 'a failed action ends the wait, naming the machine, the action and what Hetzner said',
      fn: async () => {
        using _token = withToken();
        using mock = installActionStandIn([
          { status: 'running', },
          { status: 'error', },
        ],);
        /**
         The error the wait threw.
         */
        const error = await errorFrom({
          run: () => waitForDeleteActions({
            deletes: [{ actionId: 70, name: 'dev', },],
            pollIntervalMs: 1,
          },),
        },);
        /**
         The sentence that error carries.
         */
        const message = caughtValueText(error,);
        expect(message,).toContain('dev',);
        expect(message,).toContain('action 70',);
        expect(message,).toContain('the stand-in says the delete action failed',);
        expect(message,).toContain('mvm --backend hetzner list',);
        // The wait stopped at the failed read and made no fourth one.
        expect(actionReads({ calls: mock.calls, },),).toHaveLength(2,);
      },
    },),

    it({
      name: 'throws at its bound, naming the machine, the action, its last status and the command that answers it',
      fn: async () => {
        using _token = withToken();
        using _mock = installActionStandIn([{ status: 'running', },],);
        /**
         What the wait said before its bound passed, which must hold the status once.
         */
        const said: string[] = [];
        /**
         The error the bound's passing threw.
         */
        const error = await errorFrom({
          run: () => waitForDeleteActions({
            deletes: [{ actionId: 70, name: 'dev', },],
            pollIntervalMs: 1,
            rl: recordingLogger(said,),
            timeoutMs: 20,
          },),
        },);
        /**
         The sentence that error carries.
         */
        const message = caughtValueText(error,);
        expect(message,).toContain('deleting dev did not finish within 20ms',);
        expect(message,).toContain('dev at running (action 70)',);
        expect(message,).toContain('still billed',);
        expect(message,).toContain('mvm --backend hetzner list',);
        expect(message,).toContain('mvm --backend hetzner destroy dev',);
        expect(said,).toStrictEqual(["Hetzner's action 70 is still deleting dev: it reports running",],);
      },
    },),

    it({
      name: 'a read the provider refuses ends the wait, naming the machine and the action, with the reason it gives',
      fn: async () => {
        using _token = withToken();
        using mock = installRefusingStandIn();
        /**
         The error the failed read threw.
         */
        const error = await errorFrom({
          run: () => waitForDeleteActions({
            deletes: [{ actionId: 70, name: 'dev', },],
            pollIntervalMs: 1,
            timeoutMs: 20,
          },),
        },);
        /**
         The sentence that error carries.
         */
        const message = caughtValueText(error,);
        expect(message,).toContain("reading Hetzner's action 70 for dev failed",);
        expect(message,).toContain('the stand-in answered 503',);
        expect(message,).toContain('mvm --backend hetzner list',);
        // One read, not one per interval until the bound: a read that never
        // answered is reported rather than repeated.
        expect(actionReads({ calls: mock.calls, },),).toHaveLength(1,);
      },
    },),

    it({
      name: 'a read that answers another action\'s body ends the wait, naming both actions and the machine',
      fn: async () => {
        using _token = withToken();
        using _mock = installActionStandIn([{ status: 'success', },], 71,);
        /**
         The error that read threw.
         */
        const error = await errorFrom({
          run: () => waitForDeleteActions({
            deletes: [{ actionId: 70, name: 'dev', },],
            pollIntervalMs: 1,
            timeoutMs: 20,
          },),
        },);
        /**
         The sentence that error carries.
         */
        const message = caughtValueText(error,);
        expect(message,).toContain("the read of Hetzner's action 70 for dev answered action 71 instead",);
        expect(message,).toContain('mvm --backend hetzner list',);
      },
    },),

    //endregion One server

    //region Every server

    it({
      name: 'reads every action once per interval and returns only when all of them report success',
      fn: async () => {
        using _token = withToken();
        /**
         Reads of each action, by action id.
         */
        const reads = new Map<number, ActionAnswer[]>([
          [
            70,
            [
              { status: 'running', },
              { status: 'success', },
            ],
          ],
          [
            71,
            [
              { status: 'running', },
              { status: 'running', },
              { status: 'running', },
              { status: 'success', },
            ],
          ],
        ],);
        /**
         The status a read of one action reports, the last repeating.
         */
        const next = new Map<number, number>();
        /**
         Fetch this case replaced, restored when the scope ends.
         */
        const original = globalThis.fetch;
        globalThis.fetch = (async function stubFetch(input: unknown,) {
          /**
           Path the read names, which ends in the action id.
           */
          const path = new URL(String(input,),).pathname;
          /**
           Action id this read is about.
           */
          const id = Number(path.slice(path.lastIndexOf('/',) + 1,),);
          /**
           Reads of this action answered so far.
           */
          const before = next.get(id,) ?? 0;
          next.set(
            id,
            before + 1,
          );
          /**
           Scripted answers for this action, or none when the case does not read it.
           */
          const answers = reads.get(id,) ?? [];
          /**
           The status this read reports, the last repeating.
           */
          const status = answers.at(
            Math.min(
              before,
              answers.length - 1,
            ),
          )?.status ?? 'success';
          return Response.json({ action: { id, status, }, },);
        }) as unknown as typeof fetch;
        using _restore: Disposable = {
          [Symbol.dispose]() {
            globalThis.fetch = original;
          },
        };
        /**
         What the wait said, in order.
         */
        const said: string[] = [];
        await waitForDeleteActions({
          deletes: [
            { actionId: 70, name: 'one', },
            { actionId: 71, name: 'two', },
          ],
          pollIntervalMs: 1,
          rl: recordingLogger(said,),
        },);
        // The machine that finished first stops being read, and the other keeps
        // the wait reading to its own success.
        expect(next.get(70,),).toBe(2,);
        expect(next.get(71,),).toBe(4,);
        expect(said,).toStrictEqual([
          "Hetzner's action 70 is still deleting one: it reports running",
          "Hetzner's action 71 is still deleting two: it reports running",
        ],);
      },
    },),

    //endregion Every server
  ],
},);
