/**
 Tests for the sentence a held family is said in: the two sides of the conflict, the packages a hold waits for, and what the
 owner reads.

 The block is this repository's own recorded one, so the sentence is checked against the words pnpm really printed.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  holdSentence,
  keptClause,
  listOf,
  needsOf,
  NO_PEER_CONFLICT,
  peerConflictOf,
  sidesOf,
  waitsFor,
  wanterWords,
} from '../dist/final/node/testing.mjs';
import { RECORDED_CONFLICT, } from './daily-update-peer-hold-fixture.ts';

//region The fixtures

/**
 The recorded block, read once for every case.
 */
const CONFLICT = peerConflictOf(RECORDED_CONFLICT,);

/**
 The family the recorded conflict names, as the hold puts it back.
 */
const HELD_ONE = {
  name: '@luma.gl/engine',
  installed: '10.0.0',
  kept: '9.4.2',
  declared: '>=9.4.2',
} as const;

/**
 The hold's packages, in the shape every function here takes.
 */
const HELD = [HELD_ONE,];

//endregion The fixtures

await describe({
  name: 'the words a held family is said in',
  children: [
    describe({
      name: sidesOf.name,
      children: [
        it({
          name: 'groups the block into the packages needing the new version and the packages refusing it',
          fn: async () => {
            if (CONFLICT === NO_PEER_CONFLICT)
              throw new Error('the recorded block was not read',);
            expect(sidesOf(CONFLICT,).map(function side(group,) {
              return {
                wanters: [...group.wanters,],
                needs: [...group.needs,],
              };
            },),).toEqual([
              {
                wanters: ['@deck.gl/layers@9.4.2', '@deck.gl/mesh-layers@9.4.2', '@luma.gl/gltf@9.4.2',],
                needs: [
                  { peer: '@luma.gl/engine', range: '~9.4.0', },
                  { peer: '@luma.gl/core', range: '~9.4.0', },
                ],
              },
              {
                wanters: ['@luma.gl/engine@10.0.0', '@luma.gl/graph@10.0.0',],
                needs: [
                  { peer: '@luma.gl/core', range: '~10.0.0', },
                  { peer: '@luma.gl/shaders', range: '~10.0.0', },
                ],
              },
            ],);
          },
        },),
      ],
    },),
    describe({
      name: waitsFor.name,
      children: [
        it({
          name: 'names the packages whose next release ends the hold, never the held package itself',
          fn: async () => {
            if (CONFLICT === NO_PEER_CONFLICT)
              throw new Error('the recorded block was not read',);
            expect(waitsFor({
              sides: sidesOf(CONFLICT,),
              held: HELD,
            },),).toEqual([
              '@deck.gl/layers@9.4.2',
              '@deck.gl/mesh-layers@9.4.2',
              '@luma.gl/gltf@9.4.2',
            ],);
          },
        },),
      ],
    },),
    describe({
      name: listOf.name,
      children: [
        it({
          name: 'writes a list with and before its last item',
          fn: async () => {
            expect(listOf([],),).toBe('',);
            expect(listOf(['a',],),).toBe('a',);
            expect(listOf(['a', 'b',],),).toBe('a and b',);
            expect(listOf(['a', 'b', 'c',],),).toBe('a, b and c',);
          },
        },),
      ],
    },),
    describe({
      name: wanterWords.name,
      children: [
        it({
          name: 'writes a scoped package and its version as a person reads them',
          fn: async () => {
            expect(wanterWords('@deck.gl/layers@9.4.2',),).toBe('`@deck.gl/layers` 9.4.2',);
            expect(wanterWords('plain',),).toBe('`plain`',);
          },
        },),
      ],
    },),
    describe({
      name: needsOf.name,
      children: [
        it({
          name: 'writes one side need as ranges a person can compare',
          fn: async () => {
            expect(needsOf({
              wanters: [],
              needs: [
                { peer: '@luma.gl/engine', range: '~9.4.0', },
                { peer: '@luma.gl/core', range: '~9.4.0', },
              ],
            },),).toBe('`@luma.gl/engine` ~9.4.0 and `@luma.gl/core` ~9.4.0',);
            expect(needsOf({
              wanters: [],
              needs: [],
            },),).toBe('',);
          },
        },),
      ],
    },),
    describe({
      name: keptClause.name,
      children: [
        it({
          name: 'says what was kept and what the resolution wanted instead',
          fn: async () => {
            expect(keptClause(HELD_ONE,),).toBe('`@luma.gl/engine` back to 9.4.2 (the version the lock already held) instead of 10.0.0',);
          },
        },),
      ],
    },),
    describe({
      name: holdSentence.name,
      children: [
        it({
          name: 'says what was kept, what each package needs, what ends the hold and when it started',
          fn: async () => {
            if (CONFLICT === NO_PEER_CONFLICT)
              throw new Error('the recorded block was not read',);
            /**
             The sentence the owner reads.
             */
            const sentence = holdSentence({
              groupName: 'dependency locks',
              commandLabel: 'pants --no-pantsd export-codegen //:deps.update',
              held: HELD,
              conflict: CONFLICT,
              firstHeldAt: '2026-11-29T22:55:39-05:00',
            },);
            expect(sentence,).toContain('dependency locks: `pants --no-pantsd export-codegen //:deps.update` met a version conflict',);
            expect(sentence,).toContain('`@luma.gl/engine` back to 9.4.2 (the version the lock already held) instead of 10.0.0',);
            expect(sentence,).toContain('landed everything else in the group',);
            expect(sentence,).toContain('`@luma.gl/engine` 10.0.0 and `@luma.gl/graph` 10.0.0 need `@luma.gl/core` ~10.0.0',);
            expect(sentence,).toContain(
              '`@deck.gl/layers` 9.4.2, `@deck.gl/mesh-layers` 9.4.2 and `@luma.gl/gltf` 9.4.2 need `@luma.gl/engine` ~9.4.0',
            );
            expect(sentence,).toContain('It ends when `@deck.gl/layers` 9.4.2, `@deck.gl/mesh-layers` 9.4.2 and `@luma.gl/gltf` 9.4.2',);
            expect(sentence,).toContain('accept `@luma.gl/engine` 10.0.0',);
            expect(sentence,).toContain('Held since 2026-11-29T22:55:39-05:00.',);
            expect(sentence,).toContain('unmet peer `@luma.gl/engine`, conflicting peer `@luma.gl/core`, missing peer `@luma.gl/shaders`',);
          },
        },),
        it({
          name: 'leaves out the night it started and the wait when neither is known, and stays inside a desktop notification',
          fn: async () => {
            if (CONFLICT === NO_PEER_CONFLICT)
              throw new Error('the recorded block was not read',);
            /**
             The sentence with nothing known about earlier nights.
             */
            const sentence = holdSentence({
              groupName: 'dependency locks',
              commandLabel: 'pants --no-pantsd export-codegen //:deps.update',
              held: HELD,
              conflict: CONFLICT,
            },);
            expect(sentence,).not.toContain('Held since',);
            // The four things a person acts on come before the length a notification keeps, so a shortened desktop body
            // still says what was kept, what each package needs, and what would end the hold.
            expect(sentence.slice(0, 1_000,),).toContain('It ends when',);
            expect(sentence.slice(0, 1_000,),).toContain('The conflict:',);
          },
        },),
      ],
    },),
  ],
},);
