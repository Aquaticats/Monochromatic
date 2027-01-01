import type {
  UserPromptSubmitInput,
} from '@monochromatic-dev/claude-code-plugin-hook-type/ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  correctionReminderHandler,
  correctionReminderParser,
  correctionReminderWriter,
  detectCorrection,
} from './correction-reminder.ts';

function makeEvent(prompt: string,): UserPromptSubmitInput {
  return {
    hook_event_name: 'UserPromptSubmit',
    session_id: 'session-test',
    transcript_path: '/tmp/transcript.jsonl',
    cwd: '/tmp/cwd',
    permission_mode: 'default',
    prompt,
  };
}

/**
 Correction phrases the hook must recognise, each written as the prompt that
 carries it alone.
 */
const RECOGNISED_CORRECTION_PROMPTS: readonly string[] = [
  'demonstrably false',
  'demonstrably wrong',
  'you missed',
  "didn't you",
  'didnt you',
  "you're wrong",
  'youre wrong',
  'you are wrong',
  "shouldn't have",
  'shouldnt have',
  'should not have',
  'why would you',
  "that's wrong",
  'thats wrong',
  'this is wrong',
  'you got that wrong',
  'you got this wrong',
  'you got it wrong',
  "you're not paying attention",
  'youre not paying attention',
  'please be more careful',
  'are you paying attention',
  'are you not paying attention',
  "aren't you paying attention",
  'arent you paying attention',
];

/**
 Phrases that name the opposite condition or combine an unrelated feeling with
 attention, so they must not trigger the correction reminder.
 */
const REJECTED_CORRECTION_PROMPTS: readonly string[] = [
  "you're not feeling well",
  "you're not feeling attention",
  "you're not paying well",
  'youre not feeling well',
  'youre not feeling attention',
  'youre not paying well',
  "aren't you not paying attention",
  'arent you not paying attention',
];

await describe({
  name: 'correction-reminder handler',
  children: [
    describe({
      name: detectCorrection.name,
      children: [
        it({
          name: 'detects "demonstrably false"',
          fn: async () => {
            expect(detectCorrection("That's demonstrably false.",),).toBe(true,);
          },
        },),
        it({
          name: 'detects "you missed"',
          fn: async () => {
            expect(detectCorrection('You missed the JSX runtime.',),).toBe(true,);
          },
        },),
        it({
          name: 'detects "didn\'t you"',
          fn: async () => {
            expect(detectCorrection("Didn't you check the config first?",),).toBe(
              true,
            );
          },
        },),
        it({
          name: 'detects "you\'re wrong"',
          fn: async () => {
            expect(detectCorrection("You're wrong about that claim.",),).toBe(
              true,
            );
          },
        },),
        it({
          name: 'detects "shouldn\'t have"',
          fn: async () => {
            expect(
              detectCorrection("You shouldn't have included that.",),
            )
              .toBe(true,);
          },
        },),
        it({
          name: 'detects "why would you"',
          fn: async () => {
            expect(
              detectCorrection('Why would you skip the AGENTS.md check?',),
            )
              .toBe(true,);
          },
        },),
        it({
          name: 'detects "please be more careful"',
          fn: async () => {
            expect(detectCorrection('Please be more careful next time.',),).toBe(
              true,
            );
          },
        },),
        ...RECOGNISED_CORRECTION_PROMPTS.map(function recognisePhrase(phrase,) {
          return it({
            name: `recognises the shipped correction phrase "${phrase}"`,
            fn: async () => {
              expect(detectCorrection(phrase,),).toBe(true,);
            },
          },);
        },),
        ...REJECTED_CORRECTION_PROMPTS.map(function rejectPhrase(phrase,) {
          return it({
            name: `ignores the retired phrase "${phrase}"`,
            fn: async () => {
              expect(detectCorrection(phrase,),).toBe(false,);
            },
          },);
        },),
        it({
          name: 'returns false for a neutral prompt',
          fn: async () => {
            expect(detectCorrection("What's the build status?",),).toBe(false,);
          },
        },),
        it({
          name: 'returns false for a clarifying question',
          fn: async () => {
            expect(
              detectCorrection('Can you tell me more about the next step?',),
            )
              .toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: correctionReminderHandler.name,
      children: [
        it({
          name: 'injects reminder when a correction phrase fires',
          fn: async () => {
            const out = correctionReminderHandler(
              makeEvent("That's demonstrably false.",),
            );
            expect(out.hookSpecificOutput?.additionalContext,).toContain(
              'correction-detected',
            );
          },
        },),
        it({
          name: 'reminder rejects same-session self-review',
          fn: async () => {
            const out = correctionReminderHandler(
              makeEvent('You missed the JSX runtime.',),
            );
            expect(out.hookSpecificOutput?.additionalContext,).toContain(
              'self-review is not',
            );
          },
        },),
        it({
          name: 'reminder cites AGENTS.md rule CKB',
          fn: async () => {
            const out = correctionReminderHandler(
              makeEvent('Why would you include that rule?',),
            );
            expect(out.hookSpecificOutput?.additionalContext,).toContain(
              'rule CKB',
            );
          },
        },),
        it({
          name: 'emits empty additionalContext for non-correction prompts',
          fn: async () => {
            const out = correctionReminderHandler(
              makeEvent("What's the build status?",),
            );
            expect(out.hookSpecificOutput?.additionalContext,).toBe('',);
          },
        },),
        it({
          name: 'always tags hookEventName as UserPromptSubmit',
          fn: async () => {
            const out = correctionReminderHandler(makeEvent('anything',),);
            expect(out.hookSpecificOutput?.hookEventName,).toBe(
              'UserPromptSubmit',
            );
          },
        },),
      ],
    },),
    describe({
      name: correctionReminderParser.name,
      children: [
        it({
          name: 'round-trips a serialized UserPromptSubmit event',
          fn: async () => {
            const event = makeEvent('test',);
            const parsed = correctionReminderParser(JSON.stringify(event,),);
            expect(parsed.prompt,).toBe('test',);
            expect(parsed.hook_event_name,).toBe('UserPromptSubmit',);
          },
        },),
      ],
    },),
    describe({
      name: correctionReminderWriter.name,
      children: [
        it({
          name: 'serializes the output as JSON with no trailing newline',
          fn: async () => {
            const written = correctionReminderWriter({
              hookSpecificOutput: {
                hookEventName: 'UserPromptSubmit',
                additionalContext: '',
              },
            },);
            expect(written.endsWith('\n',),).toBe(false,);
            expect(written.startsWith('{',),).toBe(true,);
            expect(written.endsWith('}',),).toBe(true,);
          },
        },),
      ],
    },),
  ],
},);
