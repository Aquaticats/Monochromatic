/* oxlint-disable test-import/require-eventual-artifact -- The IDE's TypeScript scripts ship as source that Node strips at run time; the package builds a Rust executable and no JavaScript artifact for these tests to import. */
// Checks of the labelled step readings behind the server-watch inspection.
// What: a `ready` step not at the second position, a plan whose steps are in either order the inspection builds,
//       and a missing `ready` step or event.
// Why: the ready flag and the other figures are written into results.json for every case, so each must follow its
//      step's label rather than a fixed position.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  NO_STEP_EVENT,
  readyFromEvents,
  stepEvent,
  stepOutcome
} from './server-watch-steps.ts';

void test('the ready figure is read from the ready step when another step stands before it', () => {
  const steps = [{ label: 'open' }, { label: 'wait' }, { label: 'ready' }];
  const events = [
    { step: 0, ms: 10 },
    { step: 1, ms: 20, result: { within: true } },
    { step: 2, ms: 30, result: { ready: true } },
  ];
  assert.equal(readyFromEvents({ events, steps }), true);
  assert.equal(stepOutcome({ events, steps, label: 'ready' })?.ready, true);
});

void test('a ready step with no ready result reads false and a missing ready step reads false', () => {
  const steps = [{ label: 'open' }, { label: 'ready' }];
  assert.equal(readyFromEvents({ events: [{ step: 0, ms: 1 }], steps }), false);
  assert.equal(readyFromEvents({ events: [{ step: 1, ms: 1, result: { ready: false } }], steps }), false);
  assert.equal(readyFromEvents({ events: [{ step: 1, ms: 1, result: { ready: true } }], steps: [{ label: 'open' }] }), false);
});

void test('a labelled figure reads the event at its step position for both plan shapes', () => {
  const withForward = [{ label: 'open' }, { label: 'ready' }, { label: 'folders' }, { label: 'baseline' }];
  const withoutForward = [{ label: 'open' }, { label: 'baseline' }, { label: 'ready' }];
  const withEvents = [
    { step: 0, ms: 1 },
    { step: 1, ms: 2, result: { ready: true } },
    { step: 2, ms: 3, result: { folders: { count: 2 } } },
  ];
  const withoutEvents = [
    { step: 0, ms: 1 },
    { step: 1, ms: 2, result: { within: true } },
    { step: 2, ms: 3, result: { ready: true } },
  ];
  const folders = stepEvent({ events: withEvents, steps: withForward, label: 'folders' });
  assert.equal(folders === NO_STEP_EVENT ? undefined : folders.ms, 3);
  assert.equal(readyFromEvents({ events: withEvents, steps: withForward }), true);
  assert.equal(stepOutcome({ events: withoutEvents, steps: withoutForward, label: 'baseline' })?.within, true);
  assert.equal(readyFromEvents({ events: withoutEvents, steps: withoutForward }), true);
  assert.equal(stepEvent({ events: withEvents, steps: withForward, label: 'absent' }), NO_STEP_EVENT);
});
/* oxlint-enable test-import/require-eventual-artifact */
