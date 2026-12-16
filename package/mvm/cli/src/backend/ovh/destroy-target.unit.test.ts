/**
 Unit tests for reading the one word an OVHcloud destroy ends machines by: a name
 ends every machine the listing holds under it, an identifier ends the one machine
 OVHcloud numbers that way, a word that is both is refused with the two commands
 that settle it, and an identifier of an instance mvm does not own is refused
 rather than deleted.

 Instance bodies here are stand-ins written by hand from OVHcloud's schema
 (`cloud.instance.Instance`), never a recording, so nothing in this file claims
 what OVHcloud really answers.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  bothReadingsMessage,
  noMachineWithIdentifierMessage,
  ovhDestroyTarget,
  type OvhInstance,
} from '../../../dist/final/node/index.mjs';
import { instanceAnswer, } from './fixture.ovh-api-stand-in.ts';

//region Fixtures

/**
 What the project holds: two machines of one name, one machine of another name, and
 one instance whose name carries no mvm prefix, so it is somebody else's.
 */
const PROJECT_INSTANCES = [
  instanceAnswer({
    id: 'instance-dev-one',
    name: 'mvm-dev',
    status: 'ACTIVE',
  },),
  instanceAnswer({
    id: 'instance-dev-two',
    name: 'mvm-dev',
    status: 'SHUTOFF',
  },),
  instanceAnswer({
    id: 'instance-build',
    name: 'mvm-build',
  },),
  instanceAnswer({
    id: 'instance-web',
    name: 'web-1',
  },),
] as const satisfies readonly OvhInstance[];

//endregion Fixtures

await describe({
  name: '',
  children: [
    describe({
      name: ovhDestroyTarget.name,
      children: [
        //region A name

        it({
          name: 'reads a name every machine of which the listing holds, in the listing order',
          fn: async () => {
            const target = ovhDestroyTarget({
              instances: PROJECT_INSTANCES,
              word: 'dev',
            },);
            expect(target.by,).toBe('name',);
            expect(target.instances.map(function identifier(instance,) {
              return instance.id;
            },),).toEqual([
              'instance-dev-one',
              'instance-dev-two',
            ],);
            expect(target.name,).toBe('dev',);
          },
        },),
        it({
          name: 'reads a name the caller named as a name even where the same word is also an identifier',
          fn: async () => {
            expect(
              ovhDestroyTarget({
                by: 'name',
                instances: PROJECT_INSTANCES,
                word: 'instance-build',
              },),
            ).toEqual({
              by: 'name',
              instances: [],
              name: 'instance-build',
            },);
          },
        },),
        it({
          name: 'reads a name no machine holds as no machine at all, which the destroy says instead of refusing',
          fn: async () => {
            expect(
              ovhDestroyTarget({
                instances: PROJECT_INSTANCES,
                word: 'ghost',
              },),
            ).toEqual({
              by: 'name',
              instances: [],
              name: 'ghost',
            },);
          },
        },),

        //endregion A name

        //region An identifier

        it({
          name: 'reads an identifier as the one machine of it, with the name this host\'s folder carries',
          fn: async () => {
            const target = ovhDestroyTarget({
              by: 'id',
              instances: PROJECT_INSTANCES,
              word: 'instance-build',
            },);
            expect(target.by,).toBe('id',);
            expect(target.instances.map(function identifier(instance,) {
              return instance.id;
            },),).toEqual(['instance-build',],);
            expect(target.name,).toBe('build',);
          },
        },),
        it({
          name: 'reads an identifier of one of two machines of a name as that one machine alone',
          fn: async () => {
            const target = ovhDestroyTarget({
              by: 'id',
              instances: PROJECT_INSTANCES,
              word: 'instance-dev-two',
            },);
            expect(target.instances,).toHaveLength(1,);
            expect(target.instances[0]?.id,).toBe('instance-dev-two',);
            expect(target.name,).toBe('dev',);
          },
        },),
        it({
          name: 'refuses an identifier no machine the backend owns carries',
          fn: async () => {
            let caught: unknown;
            try {
              ovhDestroyTarget({
                by: 'id',
                instances: PROJECT_INSTANCES,
                word: 'instance-ghost',
              },);
            }
            catch (error) {
              caught = error;
            }
            expect(Error.isError(caught,),).toBe(true,);
            expect((caught as Error).message,).toBe(
              noMachineWithIdentifierMessage({ word: 'instance-ghost', },),
            );
            expect((caught as Error).message,).toContain('instance-ghost',);
            expect((caught as Error).message,).toContain('mvm-',);
          },
        },),
        it({
          name: 'refuses an identifier of an instance whose name carries no mvm prefix, so it is never deleted',
          fn: async () => {
            let caught: unknown;
            try {
              ovhDestroyTarget({
                by: 'id',
                instances: PROJECT_INSTANCES,
                word: 'instance-web',
              },);
            }
            catch (error) {
              caught = error;
            }
            expect(Error.isError(caught,),).toBe(true,);
            expect((caught as Error).message,).toContain('never deleted',);
          },
        },),
        it({
          name: 'refuses an identifier of an instance the listing calls deleted, because it runs nowhere',
          fn: async () => {
            let caught: unknown;
            try {
              ovhDestroyTarget({
                by: 'id',
                instances: [
                  instanceAnswer({
                    id: 'instance-gone',
                    name: 'mvm-dev',
                    status: 'DELETED',
                  },),
                ],
                word: 'instance-gone',
              },);
            }
            catch (error) {
              caught = error;
            }
            expect(Error.isError(caught,),).toBe(true,);
            expect((caught as Error).message,).toBe(
              noMachineWithIdentifierMessage({ word: 'instance-gone', },),
            );
          },
        },),

        //endregion An identifier

        //region A word that is both

        it({
          name: 'refuses a word that is both a machine\'s name and another machine\'s identifier, naming the two commands',
          fn: async () => {
            let caught: unknown;
            try {
              ovhDestroyTarget({
                instances: [
                  instanceAnswer({
                    id: 'instance-holder',
                    name: 'mvm-instance-build',
                  },),
                  instanceAnswer({
                    id: 'instance-build',
                    name: 'mvm-build',
                  },),
                ],
                word: 'instance-build',
              },);
            }
            catch (error) {
              caught = error;
            }
            expect(Error.isError(caught,),).toBe(true,);
            expect((caught as Error).message,).toBe(
              'instance-build is both a machine\'s name and another machine\'s identifier, so this destroy would end a machine the caller did not mean. Say which reading: mvm --backend ovh destroy --by name instance-build ends every machine the project\'s listing holds under that name, and mvm --backend ovh destroy --by id instance-build ends the one machine with that identifier.',
            );
          },
        },),
        it({
          name: 'reads an identifier alone when no machine holds that word as a name',
          fn: async () => {
            const target = ovhDestroyTarget({
              instances: PROJECT_INSTANCES,
              word: 'instance-dev-one',
            },);
            expect(target.by,).toBe('id',);
            expect(target.instances.map(function identifier(instance,) {
              return instance.id;
            },),).toEqual(['instance-dev-one',],);
            expect(target.name,).toBe('dev',);
          },
        },),
        it({
          name: 'refuses a word that is both readings even where one machine carries it as its name and as its identifier',
          fn: async () => {
            expect(
              () => ovhDestroyTarget({
                instances: [
                  instanceAnswer({
                    id: 'instance-two',
                    name: 'mvm-instance-two',
                  },),
                ],
                word: 'instance-two',
              },),
            ).toThrow();
          },
        },),

        //endregion A word that is both
      ],
    },),

    describe({
      name: bothReadingsMessage.name,
      children: [
        it({
          name: 'prints both readings and the word as typed',
          fn: async () => {
            const message = bothReadingsMessage({ word: 'dev', },);
            expect(message,).toContain('--by name dev',);
            expect(message,).toContain('--by id dev',);
          },
        },),
      ],
    },),

    describe({
      name: noMachineWithIdentifierMessage.name,
      children: [
        it({
          name: 'names the identifier as typed, the scope it was looked for in, and the listing command',
          fn: async () => {
            const message = noMachineWithIdentifierMessage({ word: 'instance-web', },);
            expect(message,).toContain('instance-web',);
            expect(message,).toContain('begins mvm-',);
            expect(message,).toContain('mvm --backend ovh list',);
          },
        },),
      ],
    },),
  ],
},);
