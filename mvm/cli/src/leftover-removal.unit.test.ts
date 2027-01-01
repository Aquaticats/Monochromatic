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
  iapNatPairLeftover,
  awsKeptLeftover,
  awsLeftByCreateLeftover,
  LEFTOVER_KINDS,
  leftoverLine,
  leftoverRemovalCommand,
  leftoverRemoverFor,
  machineFolderLeftover,
  runCommitTemplateLeftover,
  storedImageLeftover,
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
  if (kind === 'aws-left-by-create') {
    return awsLeftByCreateLeftover({
      display: 'sample template left by a create',
      name: 'target',
    },);
  }
  if (kind === 'machine-folder') {
    return machineFolderLeftover({
      backend: 'libvirt',
      name: 'target',
    },);
  }
  if (kind === 'host-leftover') {
    return {
      backend: 'utm',
      display: 'sample host leftover',
      kind: 'host-leftover',
      name: 'target',
    };
  }
  if (kind === 'iap-nat-pair') {
    return iapNatPairLeftover({
      backend: 'gcloud',
      display: 'kept on purpose: sample pair',
      name: 'target',
    },);
  }
  if (kind === 'stored-image') {
    return storedImageLeftover({
      backend: 'gcloud',
      display: 'sample stored image',
      name: 'target',
    },);
  }
  return runCommitTemplateLeftover({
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
            : ((kind === 'aws-left-by-create')
              ? ['aws',]
              : (kind === 'iap-nat-pair')
                ? ['gcloud',]
                : ((kind === 'stored-image')
                  ? ['gcloud',]
                  : ['gcloud', 'libvirt', 'beam', 'ovh', 'hetzner',]));
          for (const backendKind of backends) {
            // oxlint-disable-next-line no-await-in-loop -- one backend loaded at a time, each checked
            const backend = await selectBackend(backendKind,);
            expect(typeof backend[remover.method],).toBe('function',);
          }
        },
      },);
    },),
    it({
      name: 'names no command for what AWS keeps for later machines',
      fn: async () => {
        const line = leftoverLine(awsKeptLeftover('IAM role mvm-machine',),);
        expect(line,).toContain('kept on purpose: IAM role mvm-machine',);
        expect(line,).not.toContain('mvm --backend',);
      },
    },),
    it({
      name: 'prints the command of its own kind and no other kind',
      fn: async () => {
        /**
         Expected removal command per kind.
         */
        const expected: Readonly<Record<Exclude<LeftoverKind, 'aws-kept'>, string>> = {
          'aws-left-by-create': 'mvm --backend aws destroy target',
          'host-leftover': 'mvm --backend utm destroy target',
          'iap-nat-pair': 'mvm --backend gcloud remove-network target',
          'machine-folder': 'mvm --backend libvirt destroy target',
          'run-commit-template': 'mvm --backend libvirt remove-template target',
          'stored-image': 'mvm --backend gcloud remove-image target',
        };
        for (const kind of LEFTOVER_KINDS) {
          /**
           Backend the sample entry of this kind names.
           */
          const sampleBackend: BackendKind = (kind === 'aws-left-by-create')
            ? 'aws'
            : (((kind === 'iap-nat-pair') || (kind === 'stored-image')) ? 'gcloud' : ((kind === 'host-leftover') ? 'utm' : 'libvirt'));
          /**
           Rendered line for a sample entry of this kind.
           */
          const line = leftoverLine(sampleLeftover(kind,),);
          expect(
            leftoverRemovalCommand({
              backend: sampleBackend,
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
