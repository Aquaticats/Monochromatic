/**
 Tests for replay command-line options and the replay concurrency count.
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  CliUsageError,
  parseCliArguments,
  parseReplayConcurrencyText,
  validateReplayConcurrency,
} from '../dist/final/node/index.mjs';

/**
 Captures the failure text of one action.

 @param action - action that may throw

 @returns error text, or empty text when the action succeeded
 */
function failureOf(action: () => unknown,): string {
  try {
    action();
    return '';
  }
  catch (error) {
    return caughtValueText(error,);
  }
}

await describe({
  name: '',
  children: [
    describe({
      name: parseCliArguments.name,
      children: [
        it({
          name: 'parses --concurrency for replay and keeps package order',
          fn: async () => {
            expect(parseCliArguments([
              'replay',
              '--concurrency',
              '3',
              'package/second/cli',
              'package/first/cli',
            ],),).toEqual({
              command: 'replay',
              packagePaths: ['package/second/cli', 'package/first/cli',],
              updateIssue: false,
              concurrency: 3,
            },);
          },
        },),
        it({
          name: 'parses --stage-package-source with --install-in-home and refuses it alone',
          fn: async () => {
            expect(parseCliArguments([
              'record',
              'demo.scenario.ts',
              '--cli',
              'dist/index.mjs',
              '--name',
              'demo',
              '--out',
              'package/demo/asset/readme/demo.cast',
              '--install-in-home',
              '--stage-package-source',
            ],),).toMatchObject({
              command: 'record',
              installInHome: true,
              stagePackageSource: true,
            },);
            expect(failureOf(function parseAlone(): unknown {
              return parseCliArguments([
                'record',
                'demo.scenario.ts',
                '--cli',
                'dist/index.mjs',
                '--name',
                'demo',
                '--out',
                'package/demo/asset/readme/demo.cast',
                '--stage-package-source',
              ],);
            },),).toContain('--stage-package-source needs --install-in-home',);
          },
        },),
        it({
          name: 'leaves concurrency absent when the option is not given',
          fn: async () => {
            const command = parseCliArguments([
              'replay',
              'package/demo/cli',
            ],);
            expect(command.command,).toBe('replay',);
            expect('concurrency' in command,).toBe(false,);
          },
        },),
        it({
          name: 'refuses invalid or repeated --concurrency values',
          fn: async () => {
            const cases: readonly (readonly string[])[] = [
              ['replay', '--concurrency', '0',],
              ['replay', '--concurrency', '-1',],
              ['replay', '--concurrency', '1.5',],
              ['replay', '--concurrency', 'many',],
              ['replay', '--concurrency', '',],
              ['replay', '--concurrency', '2', '--concurrency', '3',],
              ['replay', '--concurrency',],
            ];
            for (const args of cases) {
              const failure = failureOf(function parse(): unknown {
                return parseCliArguments(args,);
              },);
              expect(failure,).toContain('--concurrency',);
            }
            let caught: unknown;
            try {
              parseCliArguments(['replay', '--concurrency', '0',],);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(CliUsageError,);
            const repeatedFailure = failureOf(function parseRepeated(): unknown {
              return parseCliArguments([
                'replay',
                '--concurrency',
                '2',
                '--concurrency',
                '3',
              ],);
            },);
            expect(repeatedFailure,).toContain('one --concurrency count',);
          },
        },),
      ],
    },),
    describe({
      name: parseReplayConcurrencyText.name,
      children: [
        it({
          name: 'parses positive whole numbers and refuses every other text',
          fn: async () => {
            expect(parseReplayConcurrencyText('1',),).toBe(1,);
            expect(parseReplayConcurrencyText('12',),).toBe(12,);
            const invalid = ['0', '-2', '1.5', 'many', '', ' 2', '2 ', '+2', '9007199254740993',];
            for (const value of invalid) {
              expect(failureOf(function parseText(): unknown {
                return parseReplayConcurrencyText(value,);
              },),).toContain('positive whole number',);
            }
          },
        },),
      ],
    },),
    describe({
      name: validateReplayConcurrency.name,
      children: [
        it({
          name: 'accepts positive whole numbers and refuses other counts',
          fn: async () => {
            expect(validateReplayConcurrency(1,),).toBe(1,);
            expect(validateReplayConcurrency(8,),).toBe(8,);
            const invalid = [0, -1, 1.5, Number.NaN, Number.POSITIVE_INFINITY,];
            for (const count of invalid) {
              expect(failureOf(function validateCount(): unknown {
                return validateReplayConcurrency(count,);
              },),).toContain('positive whole number',);
            }
          },
        },),
      ],
    },),
  ],
},);
