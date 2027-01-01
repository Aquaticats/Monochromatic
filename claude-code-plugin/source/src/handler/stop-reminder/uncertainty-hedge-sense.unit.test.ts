import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  OUTCOME_WORDS,
  READER_PHRASES,
  withoutOtherSenses,
} from './uncertainty-hedge-sense.ts';
import {
  findUncertainty,
  NO_MATCH,
} from './uncertainty.ts';

await describe({
  name: withoutOtherSenses.name,
  children: [
    it({
      name: "leaves the reader's own doubt alone",
      fn: async () => {
        for (const phrase of READER_PHRASES)
          expect(findUncertainty(`If ${phrase} asked for a PIN, stop.`,),).toBe(NO_MATCH,);
        expect(findUncertainty('**If you’re not sure of the PIN, stop.**',),).toBe(NO_MATCH,);
        expect(findUncertainty('Leave the key alone, because you may be retrying the update.',),).toBe(NO_MATCH,);
      },
    },),
    it({
      name: "still raises the agent's own doubt",
      fn: async () => {
        for (const [text, phrase,] of [
          ["I'm not sure of the cause.", 'not sure',],
          ['The cause may be the disk.', 'may be',],
          ["You're probably on the old version.", 'probably',],
          ['You could be hitting a limit.', 'could be',],
          ["If you're not sure, stop. The disk may be full.", 'may be',],
        ] as const)
          expect(findUncertainty(text,),).toEqual({ family: 'hedge', phrase, },);
      },
    },),
    it({
      name: 'leaves a rule stated with "should be" alone',
      fn: async () => {
        for (const text of [
          'A slot already claimed should be refused.',
          'If someone does state a number, it should be measured.',
          "The next step should be shown on the first screen.",
          'It should be read before the smaller runs.',
        ])
          expect(findUncertainty(text,),).toBe(NO_MATCH,);
      },
    },),
    it({
      name: 'still raises a guess stated with "should be"',
      fn: async () => {
        for (const text of [
          'The answer should be zero.',
          'The lint on main should be green.',
          'It should be.',
          'It should be working now.',
          'A claimed slot should be refused. The lint should be green.',
          ...[...OUTCOME_WORDS,].map(function outcome(word,) {
            return `It should be ${word} now.`;
          },),
        ])
          expect(findUncertainty(text,),).toEqual({ family: 'hedge', phrase: 'should be', },);
      },
    },),
    it({
      name: 'returns prose without those uses unchanged',
      fn: async () => {
        for (const text of ['', 'All good here.', 'Thank you maybe.', 'It should become refused.',])
          expect(withoutOtherSenses(text,),).toBe(text,);
      },
    },),
  ],
},);
