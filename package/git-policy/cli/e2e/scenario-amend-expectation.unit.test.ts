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
 Amend landing facts that satisfy the rule.

 @param overrides - fields of the planted case

 @returns complete facts

 @example
 ```ts
 facts({ observedParents: [MOVED_PARENT,], requestedBaseIsAncestorOfParent: true, });
 ```
 */
function facts(overrides: Readonly<Partial<AmendLandingFacts>>,): AmendLandingFacts {
  return {
    requestedBase: REQUESTED_BASE,
    requestedBaseParents: [REQUESTED_BASE_PARENT,],
    observedParents: [REQUESTED_BASE_PARENT,],
    selectedPaths: ['amend.txt',],
    changedAgainstParent: ['amend.txt',],
    changedAgainstRequestedBase: ['amend.txt',],
    requestedBaseIsAncestorOfParent: false,
    ...overrides,
  };
}

//endregion Fixtures

await describe({
  name: amendLandingVerdict.name,
  children: [
    it({
      name: 'accepts an amend that replaced the requested base and changes only its selected path',
      fn: async () => {
        expect(amendLandingVerdict(facts({
          changedAgainstParent: ['amend.txt', 'kept-by-base.txt',],
        },),),).toEqual({ holds: true, detail: '', },);
        expect(amendLandingVerdict(facts({
          requestedBaseParents: [],
          observedParents: [],
          changedAgainstParent: [],
        },),),).toEqual({ holds: true, detail: '', },);
      },
    },),
    it({
      name: 'accepts a moved amend on a descendant parent when it changes only its selected path',
      fn: async () => {
        expect(amendLandingVerdict(facts({
          observedParents: [MOVED_PARENT,],
          requestedBaseIsAncestorOfParent: true,
          changedAgainstRequestedBase: ['amend.txt', 'w-0.txt',],
        },),),).toEqual({ holds: true, detail: '', },);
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
        expect(amendLandingVerdict(facts({ observedParents: [STRANGER,], },),).holds,).toBe(false,);
        expect(amendLandingVerdict(facts({
          observedParents: [REQUESTED_BASE,],
          requestedBaseIsAncestorOfParent: true,
        },),).holds,).toBe(false,);
        expect(amendLandingVerdict(facts({
          observedParents: [MOVED_PARENT,],
          requestedBaseIsAncestorOfParent: false,
        },),).holds,).toBe(false,);
      },
    },),
    it({
      name: 'rejects a landing with several parents or none where the requested base had one',
      fn: async () => {
        expect(amendLandingVerdict(facts({
          observedParents: [MOVED_PARENT, STRANGER,],
          requestedBaseIsAncestorOfParent: true,
        },),).holds,).toBe(false,);
        expect(amendLandingVerdict(facts({ observedParents: [], },),).holds,).toBe(false,);
      },
    },),
  ],
},);
