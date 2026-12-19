/**
 The OpenTofu task program reads only the requested credential key and adds it
 to the tofu child environment without changing the task environment.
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
  HCLOUD_TOKEN_NAME,
  runTofuWithHcloudToken,
} from './tofu-with-hcloud-token.ts';

await describe({
  name: '',
  children: [
    describe({
      name: runTofuWithHcloudToken.name,
      children: [
        it({
          name: 'adds only the requested store key to the tofu child environment and returns its exit status',
          fn: async () => {
            const originalEnv: NodeJS.ProcessEnv = {
              PATH: '/usr/bin',
              KEEP_ME: 'kept',
            };
            const reads: ReadEnvLocalJsonOptions[] = [];
            const children: {
              readonly args: readonly string[];
              readonly env: NodeJS.ProcessEnv;
            }[] = [];
            const status = await runTofuWithHcloudToken({
              args: ['plan', '-input=false',],
              env: originalEnv,
              readStore: async function readStub(options,) {
                reads.push(options,);
                return {
                  loaded: true,
                  values: { [HCLOUD_TOKEN_NAME]: 'fixture-token', },
                } satisfies ReadEnvLocalJsonResult;
              },
              runChild: async function childStub(options,) {
                children.push(options,);
                return 23;
              },
            },);
            expect(status,).toBe(23,);
            const seenRead = reads.at(0,);
            if (seenRead === undefined) {
              throw new Error('the store reader stub was not called',);
            }
            expect(seenRead.keys,).toEqual([HCLOUD_TOKEN_NAME,],);
            expect(seenRead.env,).toBe(originalEnv,);
            const seenChild = children.at(0,);
            if (seenChild === undefined) {
              throw new Error('the child runner stub was not called',);
            }
            expect(seenChild.args,).toEqual(['plan', '-input=false',],);
            expect(seenChild.env,).toEqual({
              PATH: '/usr/bin',
              KEEP_ME: 'kept',
              HCLOUD_TOKEN: 'fixture-token',
            },);
            expect(originalEnv,).toEqual({
              PATH: '/usr/bin',
              KEEP_ME: 'kept',
            },);
          },
        },),
      ],
    },),
  ],
},);
