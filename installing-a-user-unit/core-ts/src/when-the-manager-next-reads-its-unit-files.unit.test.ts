/**
 The three answers of whether the account lingers, and the words that say when the manager next reads its unit files.

 No control asks this machine's login manager: a runner answers for it.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  theLingeringAnswerOf,
  whenTheManagerNextReadsItsUnitFiles,
} from '../dist/final/node/index.mjs';

//region Constants

/**
 What this workstation's login manager answered about this account, captured from `loginctl show-user <account> --property=Linger` on
 2026-12-08: the account lingers, so its manager is spawned at boot and kept around after logouts.
 */
const LINGER_YES = 'Linger=yes';

/**
 What the same question answers about an account that does not linger.
 */
const LINGER_NO = 'Linger=no';

//endregion

await describe({
  name: '',
  children: [
    describe({
      name: theLingeringAnswerOf.name,
      children: [
        it({
          name: 'answers yes or no from the login manager property',
          fn: async () => {
            const pairs: readonly (readonly [string, string])[] = [
              [ LINGER_YES, 'yes', ],
              [ LINGER_NO, 'no', ],
            ];
            const results = await Promise.all(pairs.map(async function answerOne([ answered, expected, ],) {
              /**
               The command the runner was asked for.
               */
              const asked = { text: '', };
              const answer = await theLingeringAnswerOf({
                run: async function answerQuestion(request,) {
                  asked.text = `${request.command} ${request.words.join(' ',)}`;
                  return { status: 0, stdout: `${answered}\n`, stderr: '', };
                },
              },);
              return { answer, expected, asked: asked.text, };
            },),);
            for (const result of results) {
              expect(result.answer,).toBe(result.expected,);
              expect(result.asked,).toContain('loginctl show-user ',);
              expect(result.asked,).toContain('--no-ask-password --property=Linger',);
            }
          },
        },),
        it({
          name: 'reads a refusal or an answer without the property as unreadable',
          fn: async () => {
            const refused = await theLingeringAnswerOf({
              run: async function refuse() {
                return { status: 1, stdout: '', stderr: 'Failed to connect to bus', };
              },
            },);
            expect(refused,).toBe('unreadable',);
            const empty = await theLingeringAnswerOf({
              run: async function answerNothing() {
                return { status: 0, stdout: '', stderr: '', };
              },
            },);
            expect(empty,).toBe('unreadable',);
          },
        },),
      ],
    },),
    describe({
      name: whenTheManagerNextReadsItsUnitFiles.name,
      children: [
        it({
          name: 'names the next boot only for a lingering account',
          fn: async () => {
            expect(whenTheManagerNextReadsItsUnitFiles({ lingering: 'yes', },),).toBe('the next boot',);
          },
        },),
        it({
          name: 'names the next login and the next boot for an account that does not linger',
          fn: async () => {
            const words = whenTheManagerNextReadsItsUnitFiles({ lingering: 'no', },);
            expect(words,).toContain('the next login after every session of this account has ended',);
            expect(words,).toContain('the next boot',);
          },
        },),
        it({
          name: 'names both cases and says it did not answer when the question is unreadable',
          fn: async () => {
            const words = whenTheManagerNextReadsItsUnitFiles({ lingering: 'unreadable', },);
            expect(words,).toContain('if this account does not linger',);
            expect(words,).toContain('this machine would not say whether it does',);
          },
        },),
      ],
    },),
  ],
},);
