import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  admittedGapLead,
  admittedGapReminder,
  dismissalLead,
  questionLead,
  uncertaintyLead,
} from './reminder-lead.ts';

await describe({
  name: 'reminder leads',
  children: [
    describe({
      name: uncertaintyLead.name,
      children: [
        it({
          name: 'names the hedge in parentheses and ends with a full stop',
          fn: async () => {
            expect(uncertaintyLead('probably',),).toBe('Your response contains uncertain language ("probably").',);
          },
        },),
      ],
    },),
    describe({
      name: admittedGapLead.name,
      children: [
        it({
          name: 'is one shared opening sentence that carries no phrase',
          fn: async () => {
            expect(admittedGapLead(),).toBe('Your reply says a check was skipped.',);
            expect(admittedGapLead(),).not.toContain('uncertain language',);
            expect(admittedGapLead(),).not.toContain('(',);
          },
        },),
      ],
    },),
    describe({
      name: admittedGapReminder.name,
      children: [
        it({
          name: 'opens with the shared sentence and puts the matched phrase in the sentence after it',
          fn: async () => {
            const reminder = admittedGapReminder('i have not rerun',);
            expect(reminder[0],).toBe(admittedGapLead(),);
            expect(reminder[1],).toBe('It matched "i have not rerun".',);
            expect(admittedGapReminder('test gap',)[0],).toBe(admittedGapLead(),);
          },
        },),
        it({
          name: 'asks for the check or a stated deliberate skip instead of uncertain-language wording',
          fn: async () => {
            const reminder = admittedGapReminder('i have not rerun',);
            expect(reminder.join(' ',),).not.toContain('uncertain language',);
            expect(reminder.join(' ',),)
              .toContain('Run the check now, or say in the reply that it was skipped on purpose and why.',);
          },
        },),
      ],
    },),
    describe({
      name: dismissalLead.name,
      children: [
        it({
          name: 'names the dismissal in parentheses and ends with a full stop',
          fn: async () => {
            expect(dismissalLead("project doesn't use",),)
              .toBe('Your response contains an uncited categorical dismissal ("project doesn\'t use").',);
          },
        },),
      ],
    },),
    describe({
      name: questionLead.name,
      children: [
        it({
          name: 'names the question sentence in parentheses and ends with a full stop',
          fn: async () => {
            expect(questionLead('Want me to commit?',),)
              .toBe('Your response ends with a question to the user ("Want me to commit?").',);
          },
        },),
      ],
    },),
  ],
},);
