/**
 The fuzz campaign's time budget stops a running property.

 fast-check 5 reads `interruptAfterTimeLimit` only as a plugin passed through
 `params.plugins`; the old runner parameter of that name is silently ignored,
 so an unbounded campaign runs until its harness timeout, or forever when each
 run settles in microtasks alone. This probe runs such a property in a child
 process under a positive campaign budget and kills the child after a deadline,
 so the suite fails whenever the budget stops being honored.

 @module
 */

import { spawnSync, } from 'node:child_process';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

//region Fixtures

/**
 Override variable the sidecar's `fuzz-budget.ts` reads.
 */
const BUDGET_VARIABLE = 'TOML_EDIT_FUZZ_BUDGET_MS';

/**
 Campaign budget handed to the probe child.
 */
const CAMPAIGN_BUDGET_MS = 100;

/**
 Upper bound on the probe child's life: large enough that a scheduler pause
 cannot fail a working budget, small enough that a missing interrupt fails the
 suite promptly.
 */
const PROBE_TIMEOUT_MS = CAMPAIGN_BUDGET_MS * 50;

/**
 Budget module URL, loaded in a fresh process so the child reads its own
 environment before the campaign plan is resolved.
 */
const BUDGET_MODULE = new URL('fuzz-budget.ts', import.meta.url).href;

/**
 Child program: resolve the campaign plan, then run a property whose async
 predicate settles in microtasks alone and would therefore never yield to the
 time-limit timer or the harness timeout if the plugin were missing.
 */
const PROBE_PROGRAM = `
const { fuzzRunPlan, isCampaignMode } = await import(${JSON.stringify(BUDGET_MODULE,)});
const { assert, integer, property } = await import('fast-check');
const plan = fuzzRunPlan();
let runs = 0;
await assert(
  property(integer(), async function countRun() {
    runs += 1;
  }),
  plan.params,
);
console.log(JSON.stringify({ campaign: isCampaignMode(), numRuns: plan.params.numRuns, runs }));
`;

/**
 One probe child's outcome: the runs it completed, or why its process ended
 without reporting them.
 */
type ProbeOutcome =
  | {
    readonly campaign: boolean;
    readonly kind: 'completed';
    readonly numRuns: number;
    readonly runs: number;
  }
    | { readonly detail: string; readonly kind: 'killed'; };

/**
 Runs the probe under one positive campaign budget.

 @returns Exit status, terminating signal, and both streams.

 @example
 ```ts
 const result = runProbe();
 ```
 */
function runProbe(): ProbeOutcome {
  /**
   Child process under the campaign budget and its deadline.
   */
  const result = spawnSync(
    process.execPath,
    [
      '--input-type=module-typescript',
      '--eval',
      PROBE_PROGRAM,
    ],
    {
      cwd: import.meta.dirname,
      encoding: 'utf8',
      env: {
        ...process.env,
        [BUDGET_VARIABLE]: String(CAMPAIGN_BUDGET_MS,),
      },
      killSignal: 'SIGKILL',
      timeout: PROBE_TIMEOUT_MS,
    },
  );
  if (result.status !== 0) {
    return {
      kind: 'killed',
      detail: [
        'fuzz budget probe ended with status',
        String(result.status,),
        'and signal',
        String(result.signal,),
        ':',
        result.stderr,
      ].join(' ',),
    };
  }
  /**
   Campaign verdict and counts printed by the completed probe.
   */
  const { campaign, numRuns, runs, } = JSON.parse(result.stdout,) as {
    readonly campaign: boolean;
    readonly numRuns: number;
    readonly runs: number;
  };
  return {
    campaign,
    kind: 'completed',
    numRuns,
    runs,
  };
}

//endregion Fixtures

await describe({
  name: 'fuzz budget',
  children: [
    it({
      name: 'campaign budget interrupts a property that settles in microtasks alone',
      timeout: PROBE_TIMEOUT_MS * 2,
      fn: async () => {
        /**
         Probe child run under the campaign budget.
         */
        const outcome = runProbe();
        if (outcome.kind === 'killed') throw new Error(outcome.detail,);
        expect(outcome.campaign,).toBe(true,);
        expect(outcome.runs,).toBeGreaterThan(0,);
        expect(outcome.runs,).toBeLessThan(outcome.numRuns,);
      },
    },),
  ],
},);
