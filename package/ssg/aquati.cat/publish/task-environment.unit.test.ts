/**
 Tests that a publish child environment gains only the requested store fill-ins
 and never changes the task environment object.
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import type {
  ReadEnvLocalJsonOptions,
  ReadEnvLocalJsonResult,
} from '@monochromatic-dev/env-local-json-core/ts';

import {
  environmentWithStoredValues,
} from '../dist/final/node/index.mjs';

await describe({
  name: '',
  children: [
    describe({
      name: environmentWithStoredValues.name,
      children: [
        it({
          name: 'adds the store fill-ins to the child environment without mutating the task environment',
          fn: async () => {
            const taskEnvironment: NodeJS.ProcessEnv = {
              PATH: '/usr/bin',
              KEEP_ME: 'kept',
            };
            const reads: ReadEnvLocalJsonOptions[] = [];
            const childEnvironment = await environmentWithStoredValues({
              keys: ['FASTLY_API_TOKEN', 'FASTLY_SERVICE',],
              env: taskEnvironment,
              cwd: '/repo/package/ssg/aquati.cat/publish',
              readStore: async function readStub(options,) {
                reads.push(options,);
                return {
                  loaded: true,
                  values: {
                    FASTLY_API_TOKEN: 'fixture-token',
                    FASTLY_SERVICE: 'fixture-service',
                  },
                } satisfies ReadEnvLocalJsonResult;
              },
            },);
            expect(childEnvironment,).toEqual({
              PATH: '/usr/bin',
              KEEP_ME: 'kept',
              FASTLY_API_TOKEN: 'fixture-token',
              FASTLY_SERVICE: 'fixture-service',
            },);
            expect(taskEnvironment,).toEqual({
              PATH: '/usr/bin',
              KEEP_ME: 'kept',
            },);
            const seenRead = reads.at(0,);
            if (seenRead === undefined) {
              throw new Error('the store reader stub was not called',);
            }
            expect(seenRead.keys,).toEqual(['FASTLY_API_TOKEN', 'FASTLY_SERVICE',],);
            expect(seenRead.env,).toBe(taskEnvironment,);
            expect(seenRead.cwd,).toBe('/repo/package/ssg/aquati.cat/publish',);
          },
        },),
      ],
    },),
  ],
},);
