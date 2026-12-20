/**
 Controls for the leftover-kind registry: every kind has a remover, every line
 prints the command of its own kind and no other, and every backend that reports
 a kind implements the method its remover names.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  LEFTOVER_KINDS,
  leftoverLine,
  leftoverRemovalCommand,
  leftoverRemoverFor,
  machineFolderLeftover,
  runCommitTemplateLeftover,
  selectBackend,
  type BackendKind,
  type Leftover,
  type LeftoverKind,
} from '../dist/final/node/index.mjs';

/**
 Literal sample entry for one leftover kind.

 @param kind - kind to build an entry for

 @returns the sample entry

 @example
 ```ts
 sampleLeftover('machine-folder');
 ```
 */
function sampleLeftover(kind: LeftoverKind,): Leftover {
  return (kind === 'machine-folder')
    ? machineFolderLeftover({
      backend: 'libvirt',
      name: 'target',
    },)
    : runCommitTemplateLeftover({
      backend: 'libvirt',
      display: 'sample template',
      name: 'target',
    },);
}

await describe({
  name: 'leftover removal',
  children: [
    ...LEFTOVER_KINDS.map(function removerCase(kind,) {
      return it({
        name: `gives ${kind} a remover`,
        fn: async () => {
          /**
           The remover registered for this kind.
           */
          const remover = leftoverRemoverFor(kind,);
          expect(remover.method,).toBeTypeOf('string',);
          expect(remover.subcommand,).toBeTypeOf('string',);
          /**
           Backends that can report this kind.
           */
          const backends: readonly BackendKind[] = (kind === 'run-commit-template')
            ? ['gcloud', 'libvirt', 'beam',]
            : ['gcloud', 'libvirt', 'beam', 'ovh', 'hetzner',];
          for (const backendKind of backends) {
            // oxlint-disable-next-line no-await-in-loop -- one backend loaded at a time, each checked
            const backend = await selectBackend(backendKind,);
            expect(typeof backend[remover.method],).toBe('function',);
          }
        },
      },);
    },),
    it({
      name: 'prints the command of its own kind and no other kind',
      fn: async () => {
        /**
         Expected removal command per kind.
         */
        const expected: Readonly<Record<LeftoverKind, string>> = {
          'machine-folder': 'mvm --backend libvirt destroy target',
          'run-commit-template': 'mvm --backend libvirt remove-template target',
        };
        for (const kind of LEFTOVER_KINDS) {
          /**
           Rendered line for a sample entry of this kind.
           */
          const line = leftoverLine(sampleLeftover(kind,),);
          expect(
            leftoverRemovalCommand({
              backend: 'libvirt',
              kind,
              name: 'target',
            },),
          ).toBe(expected[kind],);
          expect(line,).toContain(expected[kind],);
          for (const other of LEFTOVER_KINDS) {
            if (other === kind)
              continue;
            expect(line,).not.toContain(expected[other],);
          }
        }
      },
    },),
  ],
},);
