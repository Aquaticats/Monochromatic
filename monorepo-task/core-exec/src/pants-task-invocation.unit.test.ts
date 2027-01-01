/**
 Controls for the conversion of a push-check task line into the Pants invocation and the environment its target reads.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  PANTS_PROGRAM,
  pantsExportCodegenArgsOf,
  pantsExportCodegenArgsOfTasks,
  pantsForwardedEnvironmentOf,
  pantsTargetAddressOf,
  pantsTargetKindOf,
  pantsTaskInvocationOf,
} from '../dist/final/node/ci-push-checks-testing.mjs';

await describe({
  name: '',
  children: [
    describe({
      name: pantsTargetAddressOf.name,
      children: [
        it({
          name: 'replaces each task-name colon with a dot and keeps a root or already dotted reference addressable',
          fn: async () => {
            expect(pantsTargetAddressOf({ task: '//package/logger/core:test:unit', },),)
              .toBe('//package/logger/core:test.unit',);
            expect(pantsTargetAddressOf({ task: '//:prepare:pnpm', },),).toBe('//:prepare.pnpm',);
            expect(pantsTargetAddressOf({ task: 'prepare:pnpm', },),).toBe('//:prepare.pnpm',);
            expect(pantsTargetAddressOf({ task: '//package/logger/core:build', },),)
              .toBe('//package/logger/core:build',);
            expect(pantsTargetAddressOf({ task: '//package/logger/core', },),).toBe('//package/logger/core',);
          },
        },),
      ],
    },),
    describe({
      name: pantsTargetKindOf.name,
      children: [
        it({
          name: 'reads a converted target as runnable and a codegen task as an adhoc tool',
          fn: async () => {
            expect(pantsTargetKindOf({ task: '//package/mvm/cli:run', },),).toBe('run_shell_command',);
            expect(pantsTargetKindOf({ task: '//package/logger/core:build', },),).toBe('adhoc_tool',);
          },
        },),
      ],
    },),
    describe({
      name: pantsExportCodegenArgsOf.name,
      children: [
        it({
          name: 'runs the converted target through export-codegen with no daemon',
          fn: async () => {
            expect(PANTS_PROGRAM,).toBe('pants',);
            expect(pantsExportCodegenArgsOf({ task: '//package/config/pnpr:check:config', },),)
              .toStrictEqual(['--no-pantsd', 'export-codegen', '//package/config/pnpr:check.config',],);
          },
        },),
        it({
          name: 'runs a converted task target through the run goal',
          fn: async () => {
            expect(pantsExportCodegenArgsOf({ task: '//:chromapm.update', },),)
              .toStrictEqual(['--no-pantsd', 'run', '//:chromapm.update',],);
          },
        },),
      ],
    },),
    describe({
      name: pantsExportCodegenArgsOfTasks.name,
      children: [
        it({
          name: 'runs several task addresses through one export-codegen call',
          fn: async () => {
            expect(pantsExportCodegenArgsOfTasks({
              tasks: ['//package/a/b:test:x', '//package/a/b:lint:y',],
            },),).toStrictEqual([
              '--no-pantsd',
              'export-codegen',
              '//package/a/b:test.x',
              '//package/a/b:lint.y',
            ],);
          },
        },),
        it({
          name: 'refuses a call with no task',
          fn: async () => {
            let caught: unknown;
            try {
              pantsExportCodegenArgsOfTasks({ tasks: [], },);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(Error,);
          },
        },),
      ],
    },),
    describe({
      name: pantsTaskInvocationOf.name,
      children: [
        it({
          name: 'passes a runnable target its words after the separator and leaves the environment alone',
          fn: async () => {
            expect(pantsTaskInvocationOf({
              words: ['//package/logger/core.fuzz:fuzz', '--', '--budget', '3000',],
            },),).toStrictEqual({
              args: ['--no-pantsd', 'run', '//package/logger/core.fuzz:fuzz', '--', '--budget', '3000',],
              env: {},
            },);
          },
        },),
        it({
          name: 'keeps an adhoc target its usage environment and has no extra words',
          fn: async () => {
            expect(pantsTaskInvocationOf({
              words: ['//package/config/pnpr:check.config', '--', '--flag', 'value',],
            },),).toStrictEqual({
              args: ['--no-pantsd', 'export-codegen', '//package/config/pnpr:check.config',],
              env: { usage_flag: 'value', },
            },);
          },
        },),
      ],
    },),
    describe({
      name: pantsForwardedEnvironmentOf.name,
      children: [
        it({
          name: 'turns forwarded usage flags into the usage_* environment variables the target reads',
          fn: async () => {
            expect(pantsForwardedEnvironmentOf({
              words: ['//package/logger/core.fuzz:fuzz', '--', '--budget', '3000',],
            },),).toStrictEqual({ usage_budget: '3000', },);
            expect(pantsForwardedEnvironmentOf({
              words: ['//package/logger/core.fuzz:fuzz', '--budget=3000',],
            },),).toStrictEqual({ usage_budget: '3000', },);
            expect(pantsForwardedEnvironmentOf({
              words: ['//package/toml-edit/core.fuzz:fuzz', '--write',],
            },),).toStrictEqual({ usage_write: 'true', },);
            expect(pantsForwardedEnvironmentOf({
              words: ['//package/logger/core:build',],
            },),).toStrictEqual({},);
            expect(pantsForwardedEnvironmentOf({
              words: ['//package/logger/core:build', '--',],
            },),).toStrictEqual({},);
          },
        },),
        it({
          name: 'refuses a forwarded word it cannot express as a usage variable',
          fn: async () => {
            for (const words of [
              ['//package/logger/core:build', 'positional',],
              ['//package/logger/core:build', '--', '--',],
              ['//package/logger/core:build', '--', '--=value',],
            ]) {
              let caught: unknown;
              try {
                pantsForwardedEnvironmentOf({ words, },);
              }
              catch (error) {
                caught = error;
              }
              expect(caught,).toBeInstanceOf(Error,);
            }
          },
        },),
      ],
    },),
  ],
},);
