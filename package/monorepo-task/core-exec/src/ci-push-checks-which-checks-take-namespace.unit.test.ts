/**
 Which checks a run sends to Namespace machines: only the smallest set whose move ends the whole run at least the saving
 sooner, and nothing when no set reaches it.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  SAVING_THAT_PAYS_MILLISECONDS,
  whichChecksTakeNamespace,
} from '../dist/final/node/ci-push-checks-rust-lint-testing.mjs';

/**
 One second in milliseconds.
 */
const ONE_SECOND_MILLISECONDS = 1_000;

await describe({
  name: whichChecksTakeNamespace.name,
  children: [
    it({
      name: 'moves one long check and leaves several short ones on GitHub',
      fn: async () => {
        /**
         The long check's end on both machines.
         */
        const long = {
          id: 'long',
          githubEndMilliseconds: SAVING_THAT_PAYS_MILLISECONDS * 3,
          namespaceEndMilliseconds: SAVING_THAT_PAYS_MILLISECONDS,
        };
        /**
         Two short checks that both machines end early.
         */
        const short = [
          {
            id: 'short-a',
            githubEndMilliseconds: SAVING_THAT_PAYS_MILLISECONDS / 6,
            namespaceEndMilliseconds: SAVING_THAT_PAYS_MILLISECONDS / 12,
          },
          {
            id: 'short-b',
            githubEndMilliseconds: SAVING_THAT_PAYS_MILLISECONDS / 4,
            namespaceEndMilliseconds: SAVING_THAT_PAYS_MILLISECONDS / 8,
          },
        ];
        /**
         The plan's answer.
         */
        const choice = whichChecksTakeNamespace({ checks: [long, ...short,], },);
        expect(choice.moved,).toStrictEqual(['long',],);
        expect(choice.githubEndMilliseconds,).toBe(long.githubEndMilliseconds,);
        expect(choice.namespaceEndMilliseconds,).toBe(long.namespaceEndMilliseconds,);
      },
    },),
    it({
      name: 'moves two long checks together where moving one alone gains nothing and moving both gains the saving',
      fn: async () => {
        /**
         One of the two long checks ending together on both machines.
         */
        const longA = {
          id: 'long-a',
          githubEndMilliseconds: SAVING_THAT_PAYS_MILLISECONDS * 2,
          namespaceEndMilliseconds: SAVING_THAT_PAYS_MILLISECONDS,
        };
        /**
         The other long check.
         */
        const longB = {
          id: 'long-b',
          githubEndMilliseconds: SAVING_THAT_PAYS_MILLISECONDS * 2,
          namespaceEndMilliseconds: SAVING_THAT_PAYS_MILLISECONDS,
        };
        /**
         The other long check with its machine fixed, which a move of one alone cannot pass.
         */
        const fixedTwin = {
          id: 'long-b',
          githubEndMilliseconds: SAVING_THAT_PAYS_MILLISECONDS * 2,
        };
        /**
         The plan's answer for both movable checks.
         */
        const choice = whichChecksTakeNamespace({ checks: [longA, longB,], },);
        expect(whichChecksTakeNamespace({ checks: [longA, fixedTwin,], },).moved,).toStrictEqual([],);
        expect(choice.moved,).toStrictEqual(['long-a', 'long-b',],);
        expect(choice.githubEndMilliseconds - choice.namespaceEndMilliseconds,).toBe(SAVING_THAT_PAYS_MILLISECONDS,);
      },
    },),
    it({
      name: 'leaves a check on GitHub when its shards end early even though its summed work is large',
      fn: async () => {
        /**
         A check whose longest shard ends early, beside a fixed check ending last.
         */
        const checks = [
          {
            id: 'many-shards',
            githubEndMilliseconds: SAVING_THAT_PAYS_MILLISECONDS / 3,
            namespaceEndMilliseconds: SAVING_THAT_PAYS_MILLISECONDS / 10,
          },
          {
            id: 'fixed-last',
            githubEndMilliseconds: SAVING_THAT_PAYS_MILLISECONDS * 2,
          },
        ];
        /**
         The plan's answer.
         */
        const choice = whichChecksTakeNamespace({ checks, },);
        expect(choice.moved,).toStrictEqual([],);
        expect(choice.namespaceEndMilliseconds,).toBe(choice.githubEndMilliseconds,);
      },
    },),
    it({
      name: 'moves nothing for a saving of a second under the limit',
      fn: async () => {
        /**
         One check whose move saves one second less than the limit.
         */
        const choice = whichChecksTakeNamespace({
          checks: [{
            id: 'almost',
            githubEndMilliseconds: SAVING_THAT_PAYS_MILLISECONDS * 2,
            namespaceEndMilliseconds: SAVING_THAT_PAYS_MILLISECONDS + ONE_SECOND_MILLISECONDS,
          },],
        },);
        expect(choice.moved,).toStrictEqual([],);
        expect(choice.namespaceEndMilliseconds,).toBe(choice.githubEndMilliseconds,);
      },
    },),
  ],
},);
