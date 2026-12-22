import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  type AmendLandingFacts,
  amendLandingVerdict,
} from './scenario-outcome-fixture.ts';

//region Fixtures

/**
 Commit the amend was requested on.
 */
const REQUESTED_BASE = 'b'.repeat(40,);

/**
 Parent of the requested base.
 */
const REQUESTED_BASE_PARENT = 'a'.repeat(40,);

/**
 Parent of a landed amend on a branch that moved past the requested base.
 */
const MOVED_PARENT = 'c'.repeat(40,);

/**
 Commit unrelated to the requested base.
 */
const STRANGER = 'd'.repeat(40,);

/**
 Facts a control may replace in the accepted landing.
 */
type AmendOverrides = Readonly<{
  requestedBase?: string;
  observedBase?: string;
  requestedBaseParents?: readonly string[];
  observedParents?: readonly string[];
  selectedPaths?: readonly string[];
  changedAgainstParent?: readonly string[];
  changedAgainstRequestedBase?: readonly string[];
  requestedBaseIsAncestorOfParent?: boolean;
  selectedPathBytes?: AmendLandingFacts['selectedPathBytes'];
}>;

/**
 Amend landing facts that satisfy the rule.

 @param overrides - fields of the planted case

 @returns complete facts

 @example
 ```ts
 facts({ observedParents: [MOVED_PARENT,], requestedBaseIsAncestorOfParent: true, });
 ```
 */
function facts(overrides: AmendOverrides,): AmendLandingFacts {
  return {
    requestedBase: overrides.requestedBase ?? REQUESTED_BASE,
    observedBase: overrides.observedBase ?? REQUESTED_BASE,
    requestedBaseParents: overrides.requestedBaseParents ?? [REQUESTED_BASE_PARENT,],
    observedParents: overrides.observedParents ?? [REQUESTED_BASE_PARENT,],
    selectedPaths: overrides.selectedPaths ?? ['amend.txt',],
    changedAgainstParent: overrides.changedAgainstParent ?? ['amend.txt',],
    changedAgainstRequestedBase: overrides.changedAgainstRequestedBase ?? ['amend.txt',],
    requestedBaseIsAncestorOfParent: overrides.requestedBaseIsAncestorOfParent ?? false,
    selectedPathBytes: overrides.selectedPathBytes ?? [
      {
        path: 'amend.txt',
        matchesCaptured: true,
      },
    ],
  };
}

//endregion Fixtures

await describe({
  name: amendLandingVerdict.name,
  children: [
    it({
      name: 'accepts an amend that replaced the requested base and changes only its selected path',
      fn: async () => {
        const keptByBase = amendLandingVerdict(facts({
          changedAgainstParent: ['amend.txt', 'kept-by-base.txt',],
        },),);
        expect(keptByBase,).toEqual({
          holds: true,
          detail: '',
        },);
        const root = amendLandingVerdict(facts({
          requestedBaseParents: [],
          observedParents: [],
          changedAgainstParent: [],
        },),);
        expect(root,).toEqual({
          holds: true,
          detail: '',
        },);
      },
    },),
    it({
      name: 'accepts a moved amend on a descendant parent when it changes only its selected path',
      fn: async () => {
        const verdict = amendLandingVerdict(facts({
          observedParents: [MOVED_PARENT,],
          requestedBaseIsAncestorOfParent: true,
          changedAgainstRequestedBase: ['amend.txt', 'w-0.txt',],
        },),);
        expect(verdict,).toEqual({
          holds: true,
          detail: '',
        },);
      },
    },),
    it({
      name: 'rejects a moved amend that changes an unselected path a late replay picked up',
      fn: async () => {
        const verdict = amendLandingVerdict(facts({
          observedParents: [MOVED_PARENT,],
          requestedBaseIsAncestorOfParent: true,
          changedAgainstParent: ['amend.txt', 'w-0.txt',],
        },),);
        expect(verdict.holds,).toBe(false,);
        expect(verdict.detail,).toContain('w-0.txt',);
      },
    },),
    it({
      name: 'rejects a replacement amend that changes an unselected path against the requested base',
      fn: async () => {
        const verdict = amendLandingVerdict(facts({
          changedAgainstRequestedBase: ['amend.txt', 'w-0.txt',],
        },),);
        expect(verdict.holds,).toBe(false,);
        expect(verdict.detail,).toContain('w-0.txt',);
      },
    },),
    it({
      name: 'rejects an unrelated parent, the requested base itself, and a parent not reached from the requested base',
      fn: async () => {
        const stranger = amendLandingVerdict(facts({
          observedParents: [STRANGER,],
        },),);
        expect(stranger.holds,).toBe(false,);
        const itself = amendLandingVerdict(facts({
          observedParents: [REQUESTED_BASE,],
          requestedBaseIsAncestorOfParent: true,
        },),);
        expect(itself.holds,).toBe(false,);
        const unreached = amendLandingVerdict(facts({
          observedParents: [MOVED_PARENT,],
          requestedBaseIsAncestorOfParent: false,
        },),);
        expect(unreached.holds,).toBe(false,);
      },
    },),
    it({
      name: 'rejects a landing with several parents or none where the requested base had one',
      fn: async () => {
        const merge = amendLandingVerdict(facts({
          observedParents: [MOVED_PARENT, STRANGER,],
          requestedBaseIsAncestorOfParent: true,
        },),);
        expect(merge.holds,).toBe(false,);
        const empty = amendLandingVerdict(facts({
          observedParents: [],
        },),);
        expect(empty.holds,).toBe(false,);
      },
    },),
    it({
      name: 'rejects a landed selected path whose bytes differ from the amendment or were not observed',
      fn: async () => {
        const changed = amendLandingVerdict(facts({
          selectedPathBytes: [
            {
              path: 'amend.txt',
              matchesCaptured: false,
            },
          ],
        },),);
        expect(changed.holds,).toBe(false,);
        expect(changed.detail,).toContain('amend.txt',);
        const missing = amendLandingVerdict(facts({
          selectedPathBytes: [],
        },),);
        expect(missing.holds,).toBe(false,);
        expect(missing.detail,).toContain('amend.txt',);
      },
    },),
    it({
      name: 'rejects an amend that named a base other than the requested one',
      fn: async () => {
        const verdict = amendLandingVerdict(facts({
          observedBase: STRANGER,
        },),);
        expect(verdict.holds,).toBe(false,);
        expect(verdict.detail,).toContain(STRANGER,);
      },
    },),
    it({
      name: 'rejects a landing that changes no selected path',
      fn: async () => {
        const empty = amendLandingVerdict(facts({
          changedAgainstRequestedBase: [],
        },),);
        expect(empty.holds,).toBe(false,);
      },
    },),
  ],
},);
