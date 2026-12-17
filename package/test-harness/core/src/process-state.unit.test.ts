/**
 Tests for process-global state disposables: environment variables, argument
 vectors, working directory, property values, and the release-or-cancel
 disposal contract.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core';

import {
  disposableWithEffect,
  replacePropertyValue,
  withEnvironmentVariable,
  withEnvironmentVariables,
  withProcessArguments,
  withWorkingDirectory,
} from '../dist/final/node/process-state.mjs';
import { usingTempDirectory, } from '../dist/final/node/scratch-root.mjs';

//region Helpers

/**
 Restores one environment variable to the value a test captured before changing
 it.
 */
function keepEnvironmentVariable(name: string,): Disposable {
  /**
   Value before the test, or absent when it was unset.
   */
  const previous = process.env[name];
  return {
    [Symbol.dispose](): void {
      if (previous === undefined)
        Reflect.deleteProperty(
          process.env,
          name,
        );
      else
        process.env[name] = previous;
    },
  };
}

/**
 Restores the process argument vector to the value a test captured before
 changing it.
 */
function keepProcessArguments(): Disposable {
  /**
   Argument vector before the test.
   */
  const previous = [...process.argv,];
  return {
    [Symbol.dispose](): void {
      process.argv = [...previous,];
    },
  };
}

//endregion Helpers

await describe({
  name: 'process state disposables',
  concurrency: 1,
  children: [
    describe({
      name: withEnvironmentVariable.name,
      children: [
        it({
          name: 'sets an absent variable for the scope and removes it afterwards',
          fn: async () => {
            using _keep = keepEnvironmentVariable('MONOCHROMATIC_TEST_PROCESS_STATE_ABSENT',);
            Reflect.deleteProperty(
              process.env,
              'MONOCHROMATIC_TEST_PROCESS_STATE_ABSENT',
            );
            {
              using _set = withEnvironmentVariable({
                name: 'MONOCHROMATIC_TEST_PROCESS_STATE_ABSENT',
                value: 'true',
              },);
              expect(process.env.MONOCHROMATIC_TEST_PROCESS_STATE_ABSENT,).toBe('true',);
            }
            expect(Object.hasOwn(
              process.env,
              'MONOCHROMATIC_TEST_PROCESS_STATE_ABSENT',
            ),).toBe(false,);
          },
        },),
        it({
          name: 'restores a value that was set before the scope',
          fn: async () => {
            using _keep = keepEnvironmentVariable('MONOCHROMATIC_TEST_PROCESS_STATE_SET',);
            process.env.MONOCHROMATIC_TEST_PROCESS_STATE_SET = 'before';
            {
              using _set = withEnvironmentVariable({
                name: 'MONOCHROMATIC_TEST_PROCESS_STATE_SET',
                value: 'during',
              },);
              expect(process.env.MONOCHROMATIC_TEST_PROCESS_STATE_SET,).toBe('during',);
            }
            expect(process.env.MONOCHROMATIC_TEST_PROCESS_STATE_SET,).toBe('before',);
          },
        },),
        it({
          name: 'removes a set variable for the scope and restores it afterwards',
          fn: async () => {
            using _keep = keepEnvironmentVariable('MONOCHROMATIC_TEST_PROCESS_STATE_CLEAR',);
            process.env.MONOCHROMATIC_TEST_PROCESS_STATE_CLEAR = 'before';
            {
              using _clear = withEnvironmentVariable({ name: 'MONOCHROMATIC_TEST_PROCESS_STATE_CLEAR', },);
              expect(Object.hasOwn(
                process.env,
                'MONOCHROMATIC_TEST_PROCESS_STATE_CLEAR',
              ),).toBe(false,);
            }
            expect(process.env.MONOCHROMATIC_TEST_PROCESS_STATE_CLEAR,).toBe('before',);
          },
        },),
        it({
          name: 'restores the variable when the work in between throws',
          fn: async () => {
            using _keep = keepEnvironmentVariable('MONOCHROMATIC_TEST_PROCESS_STATE_THROW',);
            process.env.MONOCHROMATIC_TEST_PROCESS_STATE_THROW = 'before';
            /**
             Error thrown inside the scope.
             */
            const failure = new Error('scope failed',);
            try {
              using _set = withEnvironmentVariable({
                name: 'MONOCHROMATIC_TEST_PROCESS_STATE_THROW',
                value: 'during',
              },);
              throw failure;
            }
            catch (error) {
              expect(error,).toBe(failure,);
            }
            expect(process.env.MONOCHROMATIC_TEST_PROCESS_STATE_THROW,).toBe('before',);
          },
        },),
      ],
    },),
    describe({
      name: withEnvironmentVariables.name,
      children: [
        it({
          name: 'changes several variables and restores every previous value or absence',
          fn: async () => {
            using _keepSet = keepEnvironmentVariable('MONOCHROMATIC_TEST_PROCESS_STATE_MULTI_SET',);
            using _keepAbsent = keepEnvironmentVariable('MONOCHROMATIC_TEST_PROCESS_STATE_MULTI_ABSENT',);
            process.env.MONOCHROMATIC_TEST_PROCESS_STATE_MULTI_SET = 'before';
            Reflect.deleteProperty(
              process.env,
              'MONOCHROMATIC_TEST_PROCESS_STATE_MULTI_ABSENT',
            );
            {
              using _changes = withEnvironmentVariables({
                changes: [
                  {
                    name: 'MONOCHROMATIC_TEST_PROCESS_STATE_MULTI_SET',
                    value: 'during',
                  },
                  {
                    name: 'MONOCHROMATIC_TEST_PROCESS_STATE_MULTI_ABSENT',
                    value: 'added',
                  },
                ],
              },);
              expect(process.env.MONOCHROMATIC_TEST_PROCESS_STATE_MULTI_SET,).toBe('during',);
              expect(process.env.MONOCHROMATIC_TEST_PROCESS_STATE_MULTI_ABSENT,).toBe('added',);
            }
            expect(process.env.MONOCHROMATIC_TEST_PROCESS_STATE_MULTI_SET,).toBe('before',);
            expect(Object.hasOwn(
              process.env,
              'MONOCHROMATIC_TEST_PROCESS_STATE_MULTI_ABSENT',
            ),).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: withProcessArguments.name,
      children: [
        it({
          name: 'appends arguments and restores the argument vector from before the scope',
          fn: async () => {
            using _keep = keepProcessArguments();
            /**
             Argument vector before the scope.
             */
            const before = [...process.argv,];
            {
              using _set = withProcessArguments({ append: ['--verbose',], },);
              expect(process.argv,).toEqual([...before, '--verbose',],);
            }
            expect(process.argv,).toEqual(before,);
          },
        },),
        it({
          name: 'restores the snapshot when another writer appends during the scope',
          fn: async () => {
            using _keep = keepProcessArguments();
            /**
             Argument vector before the scope.
             */
            const before = [...process.argv,];
            {
              using _set = withProcessArguments({ append: ['--verbose',], },);
              process.argv.push('--appended-by-another-writer',);
            }
            expect(process.argv,).toEqual(before,);
          },
        },),
        it({
          name: 'restores the snapshot when the work in between throws',
          fn: async () => {
            using _keep = keepProcessArguments();
            /**
             Argument vector before the scope.
             */
            const before = [...process.argv,];
            /**
             Error thrown inside the scope.
             */
            const failure = new Error('scope failed',);
            try {
              using _set = withProcessArguments({ append: ['--verbose',], },);
              throw failure;
            }
            catch (error) {
              expect(error,).toBe(failure,);
            }
            expect(process.argv,).toEqual(before,);
          },
        },),
      ],
    },),
    describe({
      name: withWorkingDirectory.name,
      children: [
        it({
          name: 'enters the directory and returns to the previous one on disposal',
          fn: async () => {
            /**
             Working directory before the scope.
             */
            const original = process.cwd();
            await using directory = await usingTempDirectory({ prefix: 'process-state-working-', },);
            {
              using _workspace = withWorkingDirectory({ path: directory.path, },);
              expect(process.cwd(),).toBe(directory.path,);
            }
            expect(process.cwd(),).toBe(original,);
          },
        },),
        it({
          name: 'returns to the previous directory when the work in between throws',
          fn: async () => {
            /**
             Working directory before the scope.
             */
            const original = process.cwd();
            await using directory = await usingTempDirectory({ prefix: 'process-state-working-throw-', },);
            /**
             Error thrown inside the scope.
             */
            const failure = new Error('scope failed',);
            try {
              using _workspace = withWorkingDirectory({ path: directory.path, },);
              throw failure;
            }
            catch (error) {
              expect(error,).toBe(failure,);
            }
            expect(process.cwd(),).toBe(original,);
          },
        },),
      ],
    },),
    describe({
      name: replacePropertyValue.name,
      children: [
        it({
          name: 'replaces an own property and restores its descriptor on disposal',
          fn: async () => {
            /**
             Object whose property is replaced.
             */
            const target = { value: 1, };
            {
              using _replace = replacePropertyValue({
                target,
                name: 'value',
                value: 2,
              },);
              expect(target.value,).toBe(2,);
            }
            expect(target.value,).toBe(1,);
          },
        },),
        it({
          name: 'removes an absent property again on disposal',
          fn: async () => {
            /**
             Object without the replaced property.
             */
            const target: Record<string, unknown> = {};
            {
              using _replace = replacePropertyValue({
                target,
                name: 'added',
                value: {},
              },);
              expect(Object.hasOwn(target, 'added',),).toBe(true,);
            }
            expect(Object.hasOwn(target, 'added',),).toBe(false,);
          },
        },),
        it({
          name: 'restores an inherited property by removing the own shadow',
          fn: async () => {
            /**
             Prototype holding the original method.
             */
            const prototype = {
              method(): string {
                return 'original';
              },
            };
            /**
             Object with only the inherited method.
             */
            const target = Object.create(prototype,) as { method: () => string; };
            {
              using _replace = replacePropertyValue({
                target,
                name: 'method',
                value: function replaced(): string {
                  return 'replaced';
                },
              },);
              expect(target.method(),).toBe('replaced',);
            }
            expect(target.method(),).toBe('original',);
            expect(Object.hasOwn(target, 'method',),).toBe(false,);
          },
        },),
        it({
          name: 'keeps the property present when value is omitted',
          fn: async () => {
            /**
             Object without the replaced property.
             */
            const target: Record<string, unknown> = {};
            {
              using _replace = replacePropertyValue({
                target,
                name: 'present',
              },);
              expect(Object.hasOwn(target, 'present',),).toBe(true,);
              expect(target.present,).toBeUndefined();
            }
            expect(Object.hasOwn(target, 'present',),).toBe(false,);
          },
        },),
        it({
          name: 'restores the property when the work in between throws',
          fn: async () => {
            /**
             Object whose property is replaced.
             */
            const target = { value: 1, };
            /**
             Error thrown inside the scope.
             */
            const failure = new Error('scope failed',);
            try {
              using _replace = replacePropertyValue({
                target,
                name: 'value',
                value: 2,
              },);
              throw failure;
            }
            catch (error) {
              expect(error,).toBe(failure,);
            }
            expect(target.value,).toBe(1,);
          },
        },),
      ],
    },),
    describe({
      name: disposableWithEffect.name,
      children: [
        it({
          name: 'states that disposal releases membership and runs the disposer',
          fn: async () => {
            /**
             Whether disposal ran.
             */
            let disposed = false;
            /**
             Disposable whose effect is releasing a membership.
             */
            const disposable = disposableWithEffect({
              effect: 'releases',
              dispose(): void {
                disposed = true;
              },
            },);
            expect(disposable.disposalEffect,).toBe('releases',);
            disposable[Symbol.dispose]();
            expect(disposed,).toBe(true,);
          },
        },),
        it({
          name: 'states that disposal cancels work and runs the disposer',
          fn: async () => {
            /**
             Whether disposal ran.
             */
            let disposed = false;
            /**
             Disposable whose effect is cancelling work.
             */
            const disposable = disposableWithEffect({
              effect: 'cancels',
              dispose(): void {
                disposed = true;
              },
            },);
            expect(disposable.disposalEffect,).toBe('cancels',);
            disposable[Symbol.dispose]();
            expect(disposed,).toBe(true,);
          },
        },),
      ],
    },),
  ],
},);
