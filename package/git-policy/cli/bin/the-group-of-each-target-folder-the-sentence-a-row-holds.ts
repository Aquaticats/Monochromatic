/**
 The four rules a row's sentence saying what its folder holds meets: one sentence of one line, no placeholder naming
 nothing yet, and no sentence that only repeats the folder's name in other words.

 A row of `layout-placement/the-group-of-each-target-folder.json` holds the sentence the tool that moves folders writes
 as the first line of a folder's new index, so the sentence has to say something a reader of the new index did not
 already read in the folder's name. The rules here are the reading of that sentence, and they read no file.

 Unapproved and non-final: the owner declares completion.
 */

//region What a sentence of what a folder holds is

/**
 The words that carry no subject of their own, so a sentence made of these and the folder's own name says nothing about
 the folder.
 */
const WORDS_THAT_CARRY_NO_SUBJECT: ReadonlySet<string> = new Set([
  'a',
  'an',
  'and',
  'as',
  'at',
  'by',
  'for',
  'from',
  'in',
  'into',
  'is',
  'it',
  'its',
  'of',
  'on',
  'or',
  'that',
  'the',
  'their',
  'these',
  'they',
  'this',
  'to',
  'with',
],);

/**
 The endings English adds to a noun or a verb, longest first, which a comparison of a sentence with a folder's name takes
 off so that `moves` and `moving` meet.
 */
const ENDINGS_A_NOUN_OR_VERB_TAKES: readonly string[] = [
  'ing',
  'ed',
  'es',
  's',
];

/**
 The consonants a last letter may be doubled into, which the ending leaves behind when two of one stand before it.
 */
const CONSONANTS_AN_ENDING_DOUBLES = 'bdfglmnprt';

/**
 The length a word must pass before a last `e` is taken off it, so that a short word such as `the` keeps its shape.
 */
const SHORTEST_WORD_WITH_A_STEM = 4;

/**
 The words of one text, lowercase and without punctuation.

 @param text - the text to read

 @returns its words in order, each as it stands, and an empty list for a text that holds none

 @example
 ```ts
 wordsOf({ text: 'The second, folded folder.' });
 ```
 */
function wordsOf({
  text,
}: {
  readonly text: string;
},): readonly string[] {
  /**
   The text in the letters words are compared in.
   */
  const lower = text.toLowerCase();
  /**
   The words read so far, and where the word being read began.
   */
  const words: string[] = [];
  /**
   Where the word being read begins.
   */
  let start = 0;
  for (let index = 0; index <= lower.length; index += 1) {
    /**
     The character at this place, which is nothing at the end of the text, where its last word ends.
     */
    const character = lower[index] ?? '';
    /**
     Whether a character is a letter a word may hold.
     */
    const isLetter = (character >= 'a') && (character <= 'z');
    /**
     Whether a character is a digit a word may hold.
     */
    const isDigit = (character >= '0') && (character <= '9');
    if (isLetter || isDigit)
      continue;
    if (index > start) {
      words.push(lower.slice(
        start,
        index,
      ),);
    }
    start = index + 1;
  }
  return words;
}

/**
 The shape of a word that a change of tense or number leaves alone.

 @param word - one word, lowercase

 @returns the word with one ending taken off, so `moves` and `moving` answer alike

 @example
 ```ts
 stemOf({ word: 'moving' });
 ```
 */
function stemOf({
  word,
}: {
  readonly word: string;
},): string {
  for (const ending of ENDINGS_A_NOUN_OR_VERB_TAKES) {
    /**
     The length a word must pass before this ending may be taken off it.
     */
    const shortest = ending.length + 2;
    if ((word.length <= shortest) || (!word.endsWith(ending,)))
      continue;
    /**
     The word without the ending taken off it.
     */
    let stem = word.slice(
      0,
      -ending.length,
    );
    /**
     The last letter of the stem.
     */
    const last = stem.at(-1) ?? '';
    /**
     The letter before the last one, which an ending doubles.
     */
    const before = stem.at(-2) ?? '';
    if ((last === before) && CONSONANTS_AN_ENDING_DOUBLES.includes(last,)) {
      stem = stem.slice(
        0,
        -1,
      );
    }
    if ((stem.length >= SHORTEST_WORD_WITH_A_STEM) && stem.endsWith('e',)) {
      stem = stem.slice(
        0,
        -1,
      );
    }
    return stem;
  }
  if ((word.length >= SHORTEST_WORD_WITH_A_STEM) && word.endsWith('e',)) {
    return word.slice(
      0,
      -1,
    );
  }
  return word;
}

/**
 Whether a text is one sentence of one line: it ends with a full stop, no second sentence begins after its first full
 stop, and no line break stands in it.

 A full stop after which no space follows closes a name rather than a sentence, so `index.lock` and `.git` are words of a
 sentence and not its end.

 @param text - the sentence a row holds

 @returns whether the text is one sentence of one line

 @example
 ```ts
 isOneSentence('The row says one thing.');
 ```
 */
export function isOneSentence(text: string,): boolean {
  if ((text === '') || (text !== text.trim()))
    return false;
  if (text.includes('\n',) || text.includes('\r',))
    return false;
  if (!text.endsWith('.',))
    return false;
  /**
   The sentence without the full stop that ends it.
   */
  const body = text.slice(
    0,
    -1,
  );
  if (body.includes('!',) || body.includes('?',))
    return false;
  for (let index = 0; index < body.length; index += 1) {
    if (body[index] !== '.')
      continue;
    /**
     The character after a full stop, which starts a second sentence when it is a space.
     */
    const next = body[index + 1] ?? '';
    if ((next === ' ') || (next === '\t'))
      return false;
  }
  return true;
}

/**
 The words a patch of the placement data writes where a folder's name is not decided yet, which say nothing about what
 the folder holds.
 */
const WORDS_A_PLACEHOLDER_SENTENCE_BEGINS_WITH: readonly string[] = [
  'to',
  'be',
  'named',
];

/**
 Whether a sentence begins with the words a patch writes where a folder's name is not decided yet.

 Such a sentence says nothing about the folder, and the four rules every sentence of what a folder holds meets do not
 refuse it: it is one sentence, it is not empty, and every word of it carries a subject of its own.

 @param sentence - the sentence the row holds

 @returns whether the sentence begins as a placeholder

 @example
 ```ts
 beginsAsAPlaceholder({ sentence: 'To be named: the files that leave this folder, 9 of them.' });
 ```
 */
export function beginsAsAPlaceholder({
  sentence,
}: {
  readonly sentence: string;
},): boolean {
  /**
   The words of the sentence, read the way every comparison of words in this module reads them.
   */
  const words = wordsOf({ text: sentence, },);
  for (let index = 0; index < WORDS_A_PLACEHOLDER_SENTENCE_BEGINS_WITH.length; index += 1) {
    if (words[index] !== WORDS_A_PLACEHOLDER_SENTENCE_BEGINS_WITH[index])
      return false;
  }
  return true;
}

/**
 Whether a sentence says nothing but the folder's own name in other words.

 Every word of the sentence that carries a subject is either a word of the folder's name or a form of one, so the sentence
 adds nothing a reader did not already read in the name.

 @param sentence - the sentence the row holds

 @param folder - the folder the row is about

 @returns whether the sentence only repeats the folder's name

 @example
 ```ts
 onlyRepeatsTheFolderName({ sentence: 'The second folder.', folder: 'the_second_folder' });
 ```
 */
export function onlyRepeatsTheFolderName({
  sentence,
  folder,
}: {
  readonly sentence: string;
  readonly folder: string;
},): boolean {
  /**
   Every word the folder's name holds, and the shape of each.
   */
  const named = new Set<string>();
  for (const word of wordsOf({
    text: folder.replaceAll(
      '_',
      ' ',
    ),
  },)) {
    named.add(word,);
    named.add(stemOf({ word, },),);
  }
  for (const word of wordsOf({ text: sentence, },)) {
    if (WORDS_THAT_CARRY_NO_SUBJECT.has(word,))
      continue;
    if (named.has(word,) || named.has(stemOf({ word, },),))
      continue;
    return false;
  }
  return true;
}

//endregion What a sentence of what a folder holds is
