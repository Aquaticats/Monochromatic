/**
 Writes `src/wordnet-nouns.json`: words ending in "-ing" that WordNet counts more often as nouns
 than as verbs.

 WordNet is read here, ahead of time, and nowhere else: the status line neither imports it nor depends on it.
 The written list is never edited: a word the rule gets wrong goes in {@link ACTIVITIES_COUNTED_AS_NOUNS} when the
 status line should show it, and in `src/non-activity-words.ts` when it should not.

 @module
 */

import {
  readFile,
  writeFile,
} from 'node:fs/promises';
import { fileURLToPath, } from 'node:url';
import { parseArgs, } from 'node:util';
import { tagged, } from '@monochromatic-dev/logger-core/ts/tagged.ts';

//region WordNet's sense index

/**
 Parts of speech this step tells apart, by the digit WordNet's sense index writes after `%`.

 Adverbs are left out: the only counted one they would add is "notwithstanding".
 The index gives adjectives two digits, one for head words and one for their satellites.
 */
const PART_OF_SPEECH_BY_DIGIT = {
  1: 'noun',
  2: 'verb',
  3: 'adjective',
  5: 'adjective',
} as const;

/**
 How often WordNet's hand-tagged texts use each word, by part of speech.
 */
type UseCounts = Readonly<Record<'noun' | 'verb' | 'adjective', Map<string, number>>>;

/**
 Checks whether a character is a digit the part-of-speech table names.

 @param digit - character after `%` in a sense key

 @returns whether the table names it
 */
function isKnownDigit(digit: string,): digit is `${keyof typeof PART_OF_SPEECH_BY_DIGIT}` {
  return Object.hasOwn(
    PART_OF_SPEECH_BY_DIGIT,
    digit,
  );
}

/**
 Adds up the uses of every word in WordNet's sense index.

 @param index - text of `index.sense`, one `<word>%<digit>:<sense> <offset> <number> <uses>` per line

 @returns uses by word, one table for each part of speech
 */
function readUseCounts(index: string,): UseCounts {
  /**
   Tables filled while the lines are read.
   */
  const counts: UseCounts = {
    noun: new Map(),
    verb: new Map(),
    adjective: new Map(),
  };
  for (const line of index.split('\n',)) {
    /**
     Sense key first and use count last; the two numbers between them identify the sense.
     */
    const fields = line.split(' ',);
    /**
     Sense key, empty on the blank line that ends the file.
     */
    const [key = '',] = fields;
    /**
     Word and the part of speech its key names.
     */
    const [word = '', sense = '',] = key.split('%',);
    /**
     Digit that stands for the part of speech.
     */
    const digit = sense.charAt(0,);
    if (!isKnownDigit(digit,))
      continue;
    /**
     Table of that part of speech.
     */
    const table = counts[PART_OF_SPEECH_BY_DIGIT[digit]];
    table.set(
      word,
      (table.get(word,) ?? 0) + Number(fields.at(-1,),),
    );
  }
  return counts;
}

//endregion WordNet's sense index

//region Rule

/**
 Exceptions to the rule: WordNet counts these more often as nouns, yet transcripts use them for what is being done.

 They are left out here, not where the list is read, so they take no room in the built file.
 */
const ACTIVITIES_COUNTED_AS_NOUNS: ReadonlySet<string> = new Set([
  'accounting',
  'booking',
  'flooring',
  'grouping',
  'hunting',
  'refocusing',
  'retraining',
  'training',
  'tuning',
],);

/**
 Suffix of every word this step looks at.
 */
const SUFFIX = 'ing';

/**
 Lists the verbs a word could be the "-ing" form of.

 @param word - word ending in the suffix

 @returns spellings to look up: `building` gives `build`, `closing` gives `close`, `setting` gives `set`, `dying` gives `die`
 */
function possibleVerbs(word: string,): readonly string[] {
  /**
   Letters before the suffix.
   */
  const stem = word.slice(
    0,
    -SUFFIX.length,
  );
  /**
   Stem without its last letter.
   */
  const shortened = stem.slice(
    0,
    -1,
  );
  return [
    stem,
    `${stem}e`,
    ...((stem.at(-1,) === stem.at(-2,)) ? [shortened,] : []),
    ...(stem.endsWith('y',) ? [`${shortened}ie`,] : []),
  ];
}

/**
 Decides whether WordNet counts a word more often as a noun than as a verb.

 Uses as an adjective count only when WordNet knows no verb behind the word:
 "upcoming" names no activity, while "regenerating" is listed as an adjective and still is one.

 @param word - word ending in the suffix

 @param counts - uses of every word

 @returns whether the noun uses outnumber the verb's; a tie, such as two zeros, keeps the word an activity
 */
function isCountedAsNoun({
  word,
  counts,
}: {
  readonly word: string;
  readonly counts: UseCounts;
},): boolean {
  /**
   Uses of each verb WordNet knows among the possible spellings.
   */
  const verbUses = possibleVerbs(word,)
    .flatMap(function usesOf(verb,): readonly number[] {
      /**
       Uses of this spelling, absent when it is no verb.
       */
      const uses = counts.verb
        .get(verb,);
      return uses === undefined ? [] : [uses,];
    },);
  /**
   Uses that speak for a noun.
   */
  const nounUses = (counts.noun
    .get(word,)
    ?? 0)
    + (verbUses.length === 0 ? (counts.adjective
      .get(word,)
      ?? 0) : 0);
  return nounUses > Math.max(
    0,
    ...verbUses,
  );
}

/**
 Picks every word the status line should not take for an activity.

 @param counts - uses of every word

 @returns words in alphabetical order, phrases left out
 */
function nounsEndingInSuffix(counts: UseCounts,): readonly string[] {
  return [...new Set([
    ...counts.noun
      .keys(),
    ...counts.adjective
      .keys(),
  ],),]
    .filter(function isCandidate(word,): boolean {
      return word.endsWith(SUFFIX,)
        && (!word.includes('_',))
        && (!word.includes('-',))
        && (!ACTIVITIES_COUNTED_AS_NOUNS.has(word,))
        && isCountedAsNoun({
          word,
          counts,
        },);
    },)
    .toSorted();
}

//endregion Rule

//region Run

/**
 Logger for this step's one line.
 */
const l = tagged({ tag: 'generate-wordnet-nouns', },);

/**
 Arguments of this run: the index to read, and the file to write when it is not the tracked one.
 */
const {
  positionals,
  values,
} = parseArgs({
  allowPositionals: true,
  options: {
    output: {
      type: 'string',
      default: fileURLToPath(new URL(
        'wordnet-nouns.json',
        import.meta.url,
      ),),
    },
  },
},);
/**
 WordNet's sense index, the one argument.
 */
const [indexPath,] = positionals;
if (indexPath === undefined)
  throw new Error('Name the path of WordNet\'s index.sense file; the README section "Where the WordNet words come from" says where to get it.',);

/**
 Text of that index.
 */
const index = await readFile(
  indexPath,
  'utf8',
);
/**
 Words the rule picked.
 */
const words = nounsEndingInSuffix(readUseCounts(index,),);
if (words.length === 0)
  throw new Error(`${indexPath} yields no word, so it is not WordNet's index.sense; nothing was written.`,);
await writeFile(
  values.output,
  `${JSON.stringify(
    words,
    null,
    2,
  )}\n`,
);
l.info(`wrote ${String(words.length,)} words to ${values.output}`,);

//endregion Run
