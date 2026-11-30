/**
 The control for a listing a round reads: a listing of two rounds is cut down to
 the machines whose name begins one round's prefix, so a log of it names no other
 round's machine.

 The machines here are invented, of the shape a round gives them (two letters and
 a hyphen, then a number), and no provider was asked for any of them.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  machinesOfRound,
  type VmInfo,
} from '@monochromatic-dev/mvm-cli';

//region The listing these controls cut down

/**
 What a backend's listing hands back: a machine per entry, with the name the
 round gave it and no `mvm-` in front, holding machines of two rounds at once.
 */
const TWO_ROUNDS = [
  {
    memoryGiB: 8,
    name: 'yd-01',
    state: 'running',
    vcpus: 4,
  },
  {
    memoryGiB: 8,
    name: 'yz-02',
    state: 'running',
    vcpus: 2,
  },
  {
    name: 'yd-03',
    state: 'shut off',
    region: 'BHS5',
  },
  {
    name: 'ayd-04',
    state: 'running',
  },
  {
    memoryGiB: 8,
    name: 'yd-05',
    state: 'running',
    vcpus: 4,
  },
] as const satisfies readonly VmInfo[];

/**
 The prefix one round gives its machines, and the prefix the other round gives its
 own.
 */
const THIS_ROUND = 'yd-';
const ANOTHER_ROUND = 'yz-';

//endregion The listing these controls cut down

await describe({
  name: machinesOfRound.name,
  children: [
    it({
      name: 'shows only the machines whose name begins this round\'s prefix, out of a listing holding two prefixes',
      fn: async () => {
        /**
         The machines this round's prefix answers for.
         */
        const answer = machinesOfRound({
          machines: TWO_ROUNDS,
          prefix: THIS_ROUND,
        },);
        expect(answer.shown.map(function nameOf(machine,) {
          return machine.name;
        },),).toEqual([
          'yd-01',
          'yd-03',
          'yd-05',
        ],);
      },
    },),

    it({
      name: 'counts the machines of other rounds and names none of them',
      fn: async () => {
        /**
         The machines this round's prefix answers for, beside the count left out.
         */
        const answer = machinesOfRound({
          machines: TWO_ROUNDS,
          prefix: THIS_ROUND,
        },);
        // `yz-02` is the other round's one machine; naming it is what a committed
        // log of this listing may not do, so the answer holds a count instead.
        expect(answer.leftOut,).toBe(2,);
      },
    },),

    it({
      name: 'matches the prefix at the start of a name only, so a name that merely contains it stays out',
      fn: async () => {
        /**
         The machines this round's prefix answers for.
         */
        const answer = machinesOfRound({
          machines: TWO_ROUNDS,
          prefix: THIS_ROUND,
        },);
        expect(answer.shown.map(function nameOf(machine,) {
          return machine.name;
        },),).not.toContain('ayd-04',);
      },
    },),

    it({
      name: 'answers for another round\'s prefix from the same listing, so each round reads its own',
      fn: async () => {
        /**
         The machines the other round's prefix answers for.
         */
        const answer = machinesOfRound({
          machines: TWO_ROUNDS,
          prefix: ANOTHER_ROUND,
        },);
        expect(answer.shown.map(function nameOf(machine,) {
          return machine.name;
        },),).toEqual(['yz-02',],);
        expect(answer.leftOut,).toBe(4,);
      },
    },),

    it({
      name: 'names the empty prefix in its refusal, because it would show every round\'s machines',
      fn: async () => {
        /**
         What the call threw, which this case asserts on.
         */
        let caught: unknown;
        try {
          machinesOfRound({
            machines: TWO_ROUNDS,
            prefix: '',
          },);
        }
        catch (error) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(Error,);
        expect((caught as Error).message,).toContain('empty',);
      },
    },),

    it({
      name: 'shows nothing and counts every machine when no machine begins the prefix',
      fn: async () => {
        /**
         The machines a prefix no machine carries answers for.
         */
        const answer = machinesOfRound({
          machines: TWO_ROUNDS,
          prefix: 'zz-',
        },);
        expect(answer.shown,).toEqual([],);
        expect(answer.leftOut,).toBe(TWO_ROUNDS.length,);
      },
    },),
  ],
},);
