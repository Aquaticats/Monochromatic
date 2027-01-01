/**
 Tests for the file a hold changes and the version it puts back: the default catalog of `pnpm-workspace.yaml` and the
 catalog record of `pnpm-lock.yaml`.

 The catalog and lock fragments are copied from this repository's own files, which is what makes the reader's rules about
 indentation and quote style facts about a real file rather than about a made-up one.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  catalogEntryOf,
  catalogValueOf,
  lockCatalogVersionOf,
  NO_CATALOG_ENTRY,
  NO_LOCKED_VERSION,
  NO_PEER_CONFLICT,
  NOT_REWRITTEN,
  peerConflictOf,
  planHold,
  splitLine,
  wishesOfHeld,
  withCatalogValue,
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

//region The file fragments

/**
 The rows of the repository's own `pnpm-workspace.yaml` this reader is about: the default catalog's four entries, a named
 catalog that repeats one of them, and a top-level key after them.
 */
const WORKSPACE: string = `catalog:
  '@deck.gl/core': '>=9.4.2'
  '@luma.gl/engine': '>=9.4.2'
catalogs:
  pinned:
    '@luma.gl/engine': '=9.4.2'
autoInstallPeers: false
`;

/**
 The rows of the repository's own `pnpm-lock.yaml` this reader is about: the catalog section with the default block, one
 named block, and a top-level key after them.
 */
const LOCK: string = `lockfileVersion: '9.0'

catalogs:
  default:
    '@deck.gl/core':
      specifier: '>=9.4.2'
      version: 9.4.2
    '@luma.gl/engine':
      specifier: '>=9.4.2'
      version: 9.4.2
  pinned:
    '@luma.gl/engine':
      specifier: '=9.4.2'
      version: 9.4.2

importers:
`;

//endregion The file fragments

await describe({
  name: 'the catalog a hold writes and the lock it reads',
  children: [
    describe({
      name: splitLine.name,
      children: [
        it({
          name: 'splits an indented entry into its key and the columns of its value, quote styles and comments included',
          fn: async () => {
            expect(splitLine("  '@luma.gl/engine': '>=9.4.2'",),).toEqual({
              indent: 2,
              key: '@luma.gl/engine',
              valueStart: 22,
              valueEnd: 29,
            },);
            expect(splitLine('    version: 9.4.2',),).toEqual({
              indent: 4,
              key: 'version',
              valueStart: 13,
              valueEnd: 18,
            },);
            expect(splitLine('  # a comment',),).toEqual({
              indent: 13,
              key: '',
              valueStart: -1,
              valueEnd: -1,
            },);
            expect(splitLine('  - a list item',),).toEqual({
              indent: 2,
              key: '',
              valueStart: -1,
              valueEnd: -1,
            },);
          },
        },),
      ],
    },),
    describe({
      name: catalogEntryOf.name,
      children: [
        it({
          name: 'finds the default catalog entry and leaves the named catalog that repeats the name alone',
          fn: async () => {
            /**
             The entry the reader found.
             */
            const entry = catalogEntryOf({
              workspaceText: WORKSPACE,
              name: '@luma.gl/engine',
            },);
            if (entry === NO_CATALOG_ENTRY)
              throw new Error('the reader found no entry',);
            expect(entry.value,).toBe('>=9.4.2',);
            expect(entry.lineIndex,).toBe(2,);
          },
        },),
        it({
          name: 'answers nothing for a name the default catalog does not carry',
          fn: async () => {
            expect(catalogEntryOf({
              workspaceText: WORKSPACE,
              name: 'pinned',
            },),).toBe(NO_CATALOG_ENTRY,);
            expect(catalogValueOf({
              workspaceText: 'catalogs:\n  pinned:\n    a: 1.0.0\n',
              name: 'a',
            },),).not.toBe('1.0.0',);
          },
        },),
      ],
    },),
    describe({
      name: withCatalogValue.name,
      children: [
        it({
          name: 'rewrites one default-catalog value in place and keeps every other byte of the file',
          fn: async () => {
            /**
             The file with the family put back.
             */
            const pinned = withCatalogValue({
              workspaceText: WORKSPACE,
              name: '@luma.gl/engine',
              value: '9.4.2',
            },);
            if (pinned === NOT_REWRITTEN)
              throw new Error('the rewrite found no entry',);
            expect(pinned,).toBe(WORKSPACE.replace('\'@luma.gl/engine\': \'>=9.4.2\'\ncatalogs:', '\'@luma.gl/engine\': \'9.4.2\'\ncatalogs:',),);
            // Putting the declared value back returns the file to what it was, which is how a hold is lifted.
            expect(withCatalogValue({
              workspaceText: pinned,
              name: '@luma.gl/engine',
              value: '>=9.4.2',
            },),).toBe(WORKSPACE,);
          },
        },),
        it({
          name: 'answers nothing for an entry that is not there',
          fn: async () => {
            expect(withCatalogValue({
              workspaceText: WORKSPACE,
              name: 'not-there',
              value: '9.4.2',
            },),).toBe(NOT_REWRITTEN,);
          },
        },),
      ],
    },),
    describe({
      name: lockCatalogVersionOf.name,
      children: [
        it({
          name: 'reads the version the default block recorded, not the one a named block records',
          fn: async () => {
            expect(lockCatalogVersionOf({
              lockText: LOCK,
              name: '@luma.gl/engine',
            },),).toBe('9.4.2',);
            expect(lockCatalogVersionOf({
              lockText: LOCK,
              name: '@deck.gl/core',
            },),).toBe('9.4.2',);
          },
        },),
        it({
          name: 'answers nothing for a name the default block does not record, or a lock with no catalog section',
          fn: async () => {
            expect(lockCatalogVersionOf({
              lockText: LOCK,
              name: 'not-there',
            },),).toBe(NO_LOCKED_VERSION,);
            // The name stands in a named block only, which is not the catalog a `catalog:` specifier resolves from.
            expect(lockCatalogVersionOf({
              lockText: 'catalogs:\n  pinned:\n    a:\n      specifier: \'=1.0.0\'\n      version: 1.0.0\n',
              name: 'a',
            },),).toBe(NO_LOCKED_VERSION,);
            expect(lockCatalogVersionOf({
              lockText: 'lockfileVersion: \'9.0\'\n',
              name: 'a',
            },),).toBe(NO_LOCKED_VERSION,);
          },
        },),
      ],
    },),
    describe({
      name: planHold.name,
      children: [
        it({
          name: 'puts a family back to the version the lock held and names what the workspace declared',
          fn: async () => {
            /**
             The recorded block, read.
             */
            expect(planHold({
              conflict: recordedConflict(),
              lockText: LOCK,
              workspaceText: WORKSPACE,
            },),).toMatchObject({
              held: [{
                name: '@luma.gl/engine',
                installed: '10.0.0',
                kept: '9.4.2',
                declared: '>=9.4.2',
              },],
            },);
          },
        },),
        it({
          name: 'refuses to hold a family the lock records no version for, a workspace declares no entry for, or holds where it stands',
          fn: async () => {
            /**
             The recorded block, read.
             */
            const conflict = recordedConflict();
            /**
             What a plan says about the lock that records no version for the family.
             */
            const noRecord = planHold({
              conflict,
              lockText: 'lockfileVersion: \'9.0\'\n',
              workspaceText: WORKSPACE,
            },);
            expect('cannot' in noRecord ? noRecord.cannot : '',).toContain('records no catalog version',);
            /**
             What a plan says about a workspace that declares no entry for the family.
             */
            const noEntry = planHold({
              conflict,
              lockText: LOCK,
              workspaceText: 'catalog:\n  other: \'>=1.0.0\'\n',
            },);
            expect('cannot' in noEntry ? noEntry.cannot : '',).toContain('declares no default catalog entry',);
            /**
             What a plan says about a lock that already holds the version the resolution installed.
             */
            const sameVersion = planHold({
              conflict,
              lockText: LOCK.replace(
                '\'@luma.gl/engine\':\n      specifier: \'>=9.4.2\'\n      version: 9.4.2',
                '\'@luma.gl/engine\':\n      specifier: \'>=9.4.2\'\n      version: 10.0.0',
              ),
              workspaceText: WORKSPACE,
            },);
            expect('cannot' in sameVersion ? sameVersion.cannot : '',).toContain('would change nothing',);
          },
        },),
        it({
          name: 'refuses a block that names no package by a version at all',
          fn: async () => {
            /**
             A block whose only sections name nothing installed.
             */
            const conflict = peerConflictOf(
              '[ERR_PNPM_PEER_DEP_ISSUES] Unmet peer dependencies\n'
                + '✕ missing peer a\n'
                + '  Wanted:\n'
                + '    ~1.0.0:\n'
                + '      b@1.0.0\n',
            );
            if (conflict === NO_PEER_CONFLICT)
              throw new Error('the block was not read',);
            /**
             What a plan says about a block with nothing to put back.
             */
            const plan = planHold({
              conflict,
              lockText: LOCK,
              workspaceText: WORKSPACE,
            },);
            expect('cannot' in plan ? plan.cannot : '',).toContain('named no package by the version',);
          },
        },),
      ],
    },),
    describe({
      name: wishesOfHeld.name,
      children: [
        it({
          name: 'names the ranges other packages want of the held family',
          fn: async () => {
            /**
             The recorded block, read.
             */
            const conflict = recordedConflict();
            /**
             What the hold puts back.
             */
            const plan = planHold({
              conflict,
              lockText: LOCK,
              workspaceText: WORKSPACE,
            },);
            if ('cannot' in plan)
              throw new Error(plan.cannot,);
            expect(wishesOfHeld({
              conflict,
              held: plan.held,
            },),).toEqual([{
              peer: '@luma.gl/engine',
              range: '~9.4.0',
              wanters: ['@deck.gl/layers@9.4.2', '@deck.gl/mesh-layers@9.4.2', '@luma.gl/gltf@9.4.2',],
            },],);
          },
        },),
      ],
    },),
  ],
},);
