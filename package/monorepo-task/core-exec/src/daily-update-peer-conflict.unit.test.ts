/**
 Tests for reading pnpm's `ERR_PNPM_PEER_DEP_ISSUES` block.

 The block is the recorded one from this repository's nightly run of 2026-11-30 (see
 `daily-update-peer-hold.unit.test.ts`, where the whole constant and its provenance live), plus the shapes a second
 project or a bare single-project listing adds.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  installedPackages,
  NO_PEER_CONFLICT,
  NO_SECTION,
  peerConflictOf,
  sectionOf,
  wantersOf,
  wishes,
} from '../dist/final/node/testing.mjs';
import { RECORDED_CONFLICT, } from './daily-update-peer-hold-fixture.ts';

/**
 The recorded block, read once, failing the case when it cannot be read.

 @returns the block as pnpm printed it

 @example
 ```ts
 const conflict = recordedConflict();
 ```
 */
function recordedConflict() {
  /**
   What the reader answered.
   */
  const conflict = peerConflictOf(RECORDED_CONFLICT,);
  if (conflict === NO_PEER_CONFLICT)
    throw new Error('the recorded block was not read',);
  return conflict;
}

await describe({
  name: 'reading the peer-dependency block',
  children: [
    describe({
      name: peerConflictOf.name,
      children: [
        it({
          name: 'reads every section of a real block, with the version found and the packages wanting each range',
          fn: async () => {
            /**
             The recorded block, read.
             */
            const conflict = peerConflictOf(`Progress: resolved 50, done\n${RECORDED_CONFLICT}`,);
            if (conflict === NO_PEER_CONFLICT)
              throw new Error('the recorded block was not read',);
            expect(conflict.issues.map(function shape(issue: { readonly kind: string; readonly peer: string; readonly installed: string; },) {
              return [issue.kind, issue.peer, issue.installed,];
            },),).toEqual([
              ['unmet', '@luma.gl/engine', '10.0.0',],
              ['conflicting', '@luma.gl/core', '',],
              ['missing', '@luma.gl/shaders', '',],
            ],);
            // The block's own text is kept whole, hints included, so the owner can be shown pnpm's words.
            expect(conflict.text,).toContain('[ERR_PNPM_PEER_DEP_ISSUES] Unmet peer dependencies',);
            expect(conflict.text,).toContain('strictPeerDependencies: false',);
            expect(conflict.text,).not.toContain('Progress:',);
          },
        },),
        it({
          name: 'reads a block that names no project heading and keeps the hints out of its sections',
          fn: async () => {
            /**
             A block whose only project is the root, as pnpm prints it when the listing covers the root alone.
             */
            const conflict = peerConflictOf(
              '[ERR_PNPM_PEER_DEP_ISSUES] Unmet peer dependencies\n'
                + '✕ unmet peer a\n'
                + '  Installed: 2.0.0\n'
                + '  Wanted:\n'
                + '    ~1.0.0:\n'
                + '      b@1.0.0\n'
                + 'hint: To disable failing on peer dependency issues, add the following to pnpm-workspace.yaml in your project root:\n'
                + '\n'
                + '  strictPeerDependencies: false\n',
            );
            if (conflict === NO_PEER_CONFLICT)
              throw new Error('the block was not read',);
            expect(conflict.issues.length,).toBe(1,);
            expect(conflict.issues[0]?.wants,).toEqual([{
              peer: 'a',
              range: '~1.0.0',
              wanters: ['b@1.0.0',],
            },],);
          },
        },),
        it({
          name: 'answers nothing for output that carries no block',
          fn: async () => {
            expect(peerConflictOf('ERR_PNPM_STRICT_MIN_RELEASE_AGE_REQUIRES_SAVE\n',),).toBe(NO_PEER_CONFLICT,);
            expect(peerConflictOf('',),).toBe(NO_PEER_CONFLICT,);
          },
        },),
      ],
    },),
    describe({
      name: sectionOf.name,
      children: [
        it({
          name: 'names each of pnpm three verdicts and refuses a line that starts none',
          fn: async () => {
            expect(sectionOf('  ✕ unmet peer @a/b',),).toEqual({
              kind: 'unmet',
              peer: '@a/b',
            },);
            expect(sectionOf('✕ conflicting peer c',),).toEqual({
              kind: 'conflicting',
              peer: 'c',
            },);
            expect(sectionOf('    ✕ missing peer d',),).toEqual({
              kind: 'missing',
              peer: 'd',
            },);
            expect(sectionOf('  Installed: 1.0.0',),).toBe(NO_SECTION,);
            expect(sectionOf('  ✕ something else e',),).toBe(NO_SECTION,);
          },
        },),
      ],
    },),
    describe({
      name: installedPackages.name,
      children: [
        it({
          name: 'names the packages standing at a version, once each, and no section that names none',
          fn: async () => {
            /**
             The recorded block, read.
             */
            expect(
              installedPackages(recordedConflict(),),
            ).toEqual([{
              name: '@luma.gl/engine',
              version: '10.0.0',
            },],);
          },
        },),
      ],
    },),
    describe({
      name: wishes.name,
      children: [
        it({
          name: 'merges one range named by two sections and keeps the packages wanting it once each',
          fn: async () => {
            /**
             A block naming the same peer and range in two sections.
             */
            const conflict = peerConflictOf(
              '[ERR_PNPM_PEER_DEP_ISSUES] Unmet peer dependencies\n'
                + '✕ unmet peer a\n'
                + '  Installed: 2.0.0\n'
                + '  Wanted:\n'
                + '    ~1.0.0:\n'
                + '      b@1.0.0\n'
                + '✕ conflicting peer a\n'
                + '  Wanted:\n'
                + '    ~1.0.0:\n'
                + '      c@1.0.0\n'
                + '    ~2.0.0:\n'
                + '      a@2.0.0\n',
            );
            expect(conflict === NO_PEER_CONFLICT ? [] : wishes(conflict,),).toEqual([
              {
                peer: 'a',
                range: '~1.0.0',
                wanters: ['b@1.0.0', 'c@1.0.0',],
              },
              {
                peer: 'a',
                range: '~2.0.0',
                wanters: ['a@2.0.0',],
              },
            ],);
          },
        },),
      ],
    },),
    describe({
      name: wantersOf.name,
      children: [
        it({
          name: 'names the packages wanting one peer where the held version is, and not the package itself',
          fn: async () => {
            /**
             The recorded block, read.
             */
            expect(wantersOf({
              wishes: wishes(recordedConflict(),),
              name: '@luma.gl/engine',
              installed: '10.0.0',
            },),).toEqual([
              '@deck.gl/layers@9.4.2',
              '@deck.gl/mesh-layers@9.4.2',
              '@luma.gl/gltf@9.4.2',
            ],);
          },
        },),
      ],
    },),
  ],
},);
