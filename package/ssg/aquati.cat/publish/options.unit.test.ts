/**
 Tests for the publish tasks' command-line parser.

 The cases are what a caller can actually write: a value in the two forms the
 parser accepts, a repeated value, a switch, and the five shapes it must refuse.
 Each refusal is checked by the failure's own message, so a refusal that names
 the wrong word is a failing test rather than a passing one.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  UsageError,
  optionValues,
  parseOptions,
  requireOption,
  switchGiven,
} from '../dist/final/node/index.mjs';

//region Fixtures

/**
 The option spec these tests parse against: one single-value flag, one repeated
 flag, and one switch.
 */
const SPEC = new Map<string, 'value' | 'repeat' | 'switch'>([
  ['--build', 'value',],
  ['--base', 'repeat',],
  ['--only-content', 'switch',],
],);

/**
 Run one parse and answer what it threw.

 @param argv - the words a caller wrote

 @returns whatever the parse threw

 @throws Error when the parse returns instead of throwing
 */
async function parseErrorFrom(argv: readonly string[],): Promise<unknown> {
  try {
    parseOptions({
      argv,
      spec: SPEC,
    },);
  }
  catch (error) {
    return error;
  }
  throw new Error('the parse returned a value instead of throwing',);
}

//endregion Fixtures

await describe({
  name: '',
  children: [
    //region The values it reads

    describe({
      name: parseOptions.name,
      children: [
        it({
          name: 'reads a value written as the word after its flag',
          fn: async () => {
            /**
             The parsed command line.
             */
            const parsed = parseOptions({
              argv: ['--build', 'a-build',],
              spec: SPEC,
            },);
            expect(requireOption({
              parsed,
              flag: '--build',
            },),).toBe('a-build',);
          },
        },),
        it({
          name: 'reads a value written after an equals sign',
          fn: async () => {
            /**
             The parsed command line.
             */
            const parsed = parseOptions({
              argv: ['--build=a-build',],
              spec: SPEC,
            },);
            expect(requireOption({
              parsed,
              flag: '--build',
            },),).toBe('a-build',);
          },
        },),
        it({
          name: 'reads every value of a repeating flag, in order',
          fn: async () => {
            /**
             The parsed command line.
             */
            const parsed = parseOptions({
              argv: [
                '--base',
                'https://one.invalid',
                '--base=https://two.invalid',
              ],
              spec: SPEC,
            },);
            expect(optionValues({
              parsed,
              flag: '--base',
            },),).toStrictEqual([
              'https://one.invalid',
              'https://two.invalid',
            ],);
          },
        },),
        it({
          name: 'answers no values for a flag the command line left out',
          fn: async () => {
            /**
             The parsed command line.
             */
            const parsed = parseOptions({
              argv: [],
              spec: SPEC,
            },);
            expect(optionValues({
              parsed,
              flag: '--base',
            },),).toStrictEqual([],);
          },
        },),
        it({
          name: 'records a switch as given, with no value',
          fn: async () => {
            /**
             The parsed command line.
             */
            const parsed = parseOptions({
              argv: ['--only-content',],
              spec: SPEC,
            },);
            expect(switchGiven({
              parsed,
              flag: '--only-content',
            },),).toBe(true,);
            expect(switchGiven({
              parsed,
              flag: '--build',
            },),).toBe(false,);
          },
        },),
        it({
          name: 'accepts the separator as the last word, and refuses a word after it',
          fn: async () => {
            /**
             The parsed command line whose separator ends the words.
             */
            const parsed = parseOptions({
              argv: ['--build', 'a-build', '--',],
              spec: SPEC,
            },);
            expect(requireOption({
              parsed,
              flag: '--build',
            },),).toBe('a-build',);
            /**
             The failure a word after the separator raised.
             */
            const thrown = await parseErrorFrom([
              '--build',
              'a-build',
              '--',
              'stray',
            ],);
            expect(thrown,).toBeInstanceOf(UsageError,);
          },
        },),
      ],
    },),

    //endregion The values it reads

    //region What it refuses

    describe({
      name: UsageError.name,
      children: [
        it({
          name: 'refuses a flag the task does not accept, naming the ones it does',
          fn: async () => {
            /**
             The failure an unknown flag raised.
             */
            const thrown = await parseErrorFrom(['--nope', 'x',],);
            expect(thrown,).toBeInstanceOf(UsageError,);
            expect((thrown as Error).message,).toContain('--nope',);
            expect((thrown as Error).message,).toContain('--build',);
          },
        },),
        it({
          name: 'refuses a word that names no option',
          fn: async () => {
            /**
             The failure a bare word raised.
             */
            const thrown = await parseErrorFrom(['stray',],);
            expect(thrown,).toBeInstanceOf(UsageError,);
            expect((thrown as Error).message,).toContain('stray',);
          },
        },),
        it({
          name: 'refuses a value flag left with no value',
          fn: async () => {
            /**
             The failure a trailing flag raised.
             */
            const thrown = await parseErrorFrom(['--build',],);
            expect(thrown,).toBeInstanceOf(UsageError,);
            expect((thrown as Error).message,).toContain('--build',);
          },
        },),
        it({
          name: 'refuses a value that is the next option',
          fn: async () => {
            /**
             The failure two flags in a row raised.
             */
            const thrown = await parseErrorFrom(['--build', '--only-content',],);
            expect(thrown,).toBeInstanceOf(UsageError,);
            expect((thrown as Error).message,).toContain('--only-content',);
          },
        },),
        it({
          name: 'refuses a switch given a value',
          fn: async () => {
            /**
             The failure a switch with a value raised.
             */
            const thrown = await parseErrorFrom(['--only-content=yes',],);
            expect(thrown,).toBeInstanceOf(UsageError,);
            expect((thrown as Error).message,).toContain('takes no value',);
          },
        },),
        it({
          name: 'refuses a single-value flag given twice',
          fn: async () => {
            /**
             The failure a doubled flag raised.
             */
            const thrown = await parseErrorFrom(['--build', 'one', '--build', 'two',],);
            expect(thrown,).toBeInstanceOf(UsageError,);
            expect((thrown as Error).message,).toContain('twice',);
          },
        },),
        it({
          name: 'refuses to read a required option the command line left out',
          fn: async () => {
            /**
             The parsed command line with no build id.
             */
            const parsed = parseOptions({
              argv: [],
              spec: SPEC,
            },);
            expect(() => requireOption({
              parsed,
              flag: '--build',
            },),).toThrow('--build',);
          },
        },),
      ],
    },),

    //endregion What it refuses
  ],
},);
