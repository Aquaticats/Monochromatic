/**
 What one command line of a rented gate asks for, and what it refuses before anything reaches a provider.

 The refusals are the point of this file. A machine this round may not make is the one a call must never reach a provider
 with: a name outside the round's prefix belongs to another round, a step this script does not run would otherwise start
 nothing and report nothing, and a deadline that is not a number would reach `native:ts-checks` as a word it refuses. Each
 case here is one such call, and each reads the sentence it answers with.

 Unapproved and non-final: the owner declares completion.
 */
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  DEFAULT_CHECKS_DEADLINE_SECONDS,
  gateNameVerdict,
  rentedGateOptionsOf,
} from './native-rented-gate-options.ts';

/**
 The prefix the round's own machines begin with, which every case here gives as the call's own word.
 */
const prefix = 'xb-';

/**
 One call's words, read as a run reads them, with the round's prefix given where a case does not give its own.

 @param words - the words after the script's path

 @returns what the call asks for

 @example
 ```ts
 const options = read({ words: ['gate', 'xb-r1'] });
 ```
 */
function read({ words, }: { readonly words: readonly string[]; },): ReturnType<typeof rentedGateOptionsOf> {
  return rentedGateOptionsOf({ argv: [
    '--prefix',
    prefix,
    ...words,
  ], },);
}

/**
 What one call threw, as its own value rather than as the sentence this file prints.

 @param call - the call that is expected to refuse

 @returns what the call threw

 @throws Error when the call was read instead of refused

 @example
 ```ts
 caughtValueText(rentedGateOptionsOfOrThrow({ argv: ['--prefix', '', 'gate', 'xb-r1'] }));
 ```
 */
function rentedGateOptionsOfOrThrow({ argv }: { readonly argv: readonly string[]; }): unknown {
  try {
    rentedGateOptionsOf({ argv, },);
  }
  catch (error) {
    return error;
  }
  throw new Error(`the call ${argv.join(' ',)} was not refused`);
}

/**
 The sentence one call refuses with.

 @param words - the words after the script's path

 @returns what the call threw, as text

 @example
 ```ts
 const sentence = refusalOf({ words: ['gate', 'zh-r1'] });
 ```
 */
function refusalOf({ words, }: { readonly words: readonly string[]; },): string {
  try {
    read({ words, },);
  }
  catch (error) {
    return caughtValueText(error,);
  }
  throw new Error(`the call ${words.join(' ',)} was not refused`);
}

await describe({
  name: '',
  children: [
    describe({
      name: 'a rented gate\'s command line',
      children: [
        it({
          name: 'reads the step, the name, the size and the checks\' deadline',
          fn: async () => {
            expect(read({ words: [
              'gate',
              '--backend',
              'ovh',
              '--flavor',
              'c3-16-flex',
              '--checks-deadline-seconds',
              '1200',
              'xb-r1',
            ], },),).toEqual({
              step: 'gate',
              name: 'xb-r1',
              flavor: 'c3-16-flex',
              checksDeadlineSeconds: 1_200,
            },);
          },
        },),
        it({
          name: 'gives a check the task\'s own deadline when the call names none',
          fn: async () => {
            expect(read({ words: ['gate', 'xb-r1',], },).checksDeadlineSeconds,).toBe(DEFAULT_CHECKS_DEADLINE_SECONDS,);
          },
        },),
        it({
          name: 'refuses a name outside the round\'s prefix, naming the prefix',
          fn: async () => {
            expect(refusalOf({ words: ['gate', 'zh-r1',], },),).toContain(`'zh-r1' does not begin with this round's prefix 'xb-'`,);
            expect(gateNameVerdict({
              name: 'xb-r1',
              prefix,
            },),).toEqual({ kind: 'allowed', },);
          },
        },),
        it({
          name: 'takes a whole gate when the line names no step, with the flags anywhere',
          fn: async () => {
            expect(read({ words: ['--flavor', 'c3-16-flex', 'xb-r1',], },),).toEqual({
              step: 'gate',
              name: 'xb-r1',
              flavor: 'c3-16-flex',
              checksDeadlineSeconds: DEFAULT_CHECKS_DEADLINE_SECONDS,
            },);
            expect(read({ words: ['--backend', 'ovh', 'xb-r1',], },).name,).toBe('xb-r1',);
          },
        },),
        it({
          name: 'reads a step after a flag as the step it names',
          fn: async () => {
            expect(read({ words: ['--backend', 'ovh', 'checks', 'xb-r1',], },),).toEqual({
              step: 'checks',
              name: 'xb-r1',
              checksDeadlineSeconds: DEFAULT_CHECKS_DEADLINE_SECONDS,
            },);
          },
        },),
        it({
          name: 'refuses a word after the machine\'s name',
          fn: async () => {
            expect(refusalOf({ words: ['gate', 'xb-r1', 'extra',], },),).toContain(`takes one machine and no words after it`,);
          },
        },),
        it({
          name: 'refuses a flag with no value',
          fn: async () => {
            expect(refusalOf({ words: ['gate', 'xb-r1', '--flavor',], },),).toContain('--flavor needs a value after it',);
          },
        },),
        it({
          name: 'refuses a deadline that is not a whole number of seconds',
          fn: async () => {
            expect(refusalOf({ words: ['gate', 'xb-r1', '--checks-deadline-seconds', 'soon',], },),).toContain('takes a whole number of seconds',);
          },
        },),
        it({
          name: 'refuses a call that names no machine',
          fn: async () => {
            expect(refusalOf({ words: ['gate',], },),).toContain('no machine named',);
          },
        },),
        it({
          name: 'refuses a prefix of empty text, saying what to give',
          fn: async () => {
            /**
             What this call threw, as its own message.
             */
            const said = caughtValueText(rentedGateOptionsOfOrThrow({
              argv: [
                '--prefix',
                '',
                'gate',
                'xb-r1',
              ],
            },),);
            expect(said,).toContain('the machine-name prefix this call gave is empty text',);
            expect(said,).toContain('--prefix <the round\'s two letters>',);
          },
        },),
        it({
          name: 'refuses a prefix word that is not the round\'s two lowercase Latin letters, before any call',
          fn: async () => {
            // Every word but the round's own two letters, with the hyphen `mvm` writes after them if the call gives it,
            // is refused: a longer word bounds no machine, because the destroy of a machine ends every machine whose name
            // begins those two letters and the hyphen.
            for (const word of ['xby', 'xb-r', 'xb-r1', 'XB-', 'x', 'xb--', 'xb x',]) {
              expect(
                caughtValueText(rentedGateOptionsOfOrThrow({ argv: [
                  '--prefix',
                  word,
                  'gate',
                  'xb-r1',
                ], },),),
              ).toContain(`'${word}' is not two lowercase Latin letters`,);
            }
            // The positive control: both spellings of the round's own prefix are read rather than refused, so a green
            // here is the check accepting what it must and not a reader that refuses every word.
            expect(rentedGateOptionsOf({ argv: ['--prefix', 'xb', 'gate', 'xb-r1',], },).name,).toBe('xb-r1',);
            expect(rentedGateOptionsOf({ argv: ['--prefix', 'xb-', 'gate', 'xb-r1',], },).name,).toBe('xb-r1',);
          },
        },),
        it({
          name: 'refuses a call that gives two prefixes',
          fn: async () => {
            /**
             What this call threw, as text.
             */
            const said = caughtValueText(rentedGateOptionsOfOrThrow({
              argv: [
                '--prefix',
                'xb-',
                '--prefix',
                'xc-',
                'gate',
                'xb-r1',
              ],
            },),);
            expect(said,).toContain('--prefix was given twice',);
          },
        },),
      ],
    },),
  ],
},);
