import {
  BECAUSE_CONNECTIVE,
  MIN_DISTINCT_WORD_COUNT,
  MIN_NAMESPACED_TAIL_WORD_COUNT,
  MIN_WORD_COUNT,
  NEGATION_PREFIX_NO,
  NEGATION_PREFIX_NOT,
  SHORT_PHRASE_WORD_COUNT,
} from './constants.ts';
import {
  endsVerbLike,
  hasSpecificityMarker,
  isBareCamelIdentifier,
} from './markers.ts';
import {
  allAlphabeticWordsUppercase,
  repeatedMeaningfulWord,
  repeatsSamePhraseAcrossBecause,
} from './repetition.ts';
import {
  lowerWords,
  namespaceParts,
  splitDescriptionWords,
} from './tokenize.ts';
import type { SymbolDescriptionVerdict, } from './types.ts';

/**
 Classifies a static Symbol description, returning the first matching failure
 branch in the calibrated order, or a pass. Tokenizes via
 {@link splitDescriptionWords} and {@link lowerWords}, reads namespace shape
 via {@link namespaceParts}, and checks structural markers and repetition
 via {@link hasSpecificityMarker}, {@link repeatsSamePhraseAcrossBecause},
 {@link repeatedMeaningfulWord}, {@link allAlphabeticWordsUppercase},
 {@link isBareCamelIdentifier}, and {@link endsVerbLike}. Ported from the
 persisted benchmark classifier, not the threshold baseline.
 
 @param description - raw static Symbol description text
 
 @returns pass verdict, or fail verdict with the branch message id
 
 @example
 ```ts
 classifySymbolDescription({ description: 'github token expired' }); // { status: 'pass' }
 classifySymbolDescription({ description: 'meow' });
 // { status: 'fail', messageId: 'tooFewWords' }
 ```
 */
export function classifySymbolDescription(
  { description, }: { readonly description: string; },
): SymbolDescriptionVerdict {
  return classify({
    description,
    runsTheRepetitionTest: true,
  },);
}

/**
 Classifies a name the same way {@link classifySymbolDescription} does, with the
 repeated-word branch left out: a name that only repetition refused passes here,
 and every later branch still judges it.
 
 The Git wrapper's name policy of issue 574 asks this question of a branch or a
 worktree name, because a name that repeats a word is still a name (owner's
 answer of 2026-12-04, "the name policy judges a name by its structure, with the
 repetition test left out"). Nothing in the oxlint rule calls this: the rule
 keeps its own behaviour.
 
 @param description - branch or worktree name, or any description text
 
 @returns pass verdict, or the fail verdict of the first branch after repetition
 
 @example
 ```ts
 classifySymbolDescriptionWithoutRepetitionTest({ description: 'file file exists' });
 // { status: 'pass' }
 classifySymbolDescription({ description: 'file file exists' });
 // { status: 'fail', messageId: 'repeatedMeaningfulWord' }
 ```
 */
export function classifySymbolDescriptionWithoutRepetitionTest(
  { description, }: { readonly description: string; },
): SymbolDescriptionVerdict {
  return classify({
    description,
    runsTheRepetitionTest: false,
  },);
}

/**
 Classifies one description, with the repeated-word branch run or left out.
 
 @param description - raw static Symbol description text, or a name
 
 @param runsTheRepetitionTest - whether the repeated-word branch may refuse
 
 @returns pass verdict, or fail verdict with the branch message id
 
 @example
 ```ts
 classify({ description: 'meow', runsTheRepetitionTest: true });
 // { status: 'fail', messageId: 'tooFewWords' }
 ```
 */
function classify(
  {
    description,
    runsTheRepetitionTest,
  }: {
    readonly description: string;
    readonly runsTheRepetitionTest: boolean;
  },
): SymbolDescriptionVerdict {
  /**
   Words in source order with original casing.
   */
  const words = splitDescriptionWords({ description, },);
  /**
   Lowercased words for case-insensitive comparison.
   */
  const lowered = lowerWords({ words, },);
  /**
   Count of distinct lowercased words.
   */
  const distinctCount = new Set(lowered,).size;
  /**
   Namespace structure of the description.
   */
  const namespace = namespaceParts({ description, },);
  /**
   Whether any structural specificity marker is present.
   */
  const marker = hasSpecificityMarker({
    description,
    words,
  },);
  /**
   Whether a meaningful word repeats, using the narrow `because` form when
   the connective is present.
   */
  const repeated = runsTheRepetitionTest
    && (lowered.includes(BECAUSE_CONNECTIVE,)
      ? repeatsSamePhraseAcrossBecause({
        words,
        namespaceWords: namespace.namespaceWords,
      },)
      : repeatedMeaningfulWord({
        words,
        namespaceWords: namespace.namespaceWords,
      },));
  if ((words.length < MIN_WORD_COUNT) || (distinctCount < MIN_DISTINCT_WORD_COUNT))
    return {
      status: 'fail',
      messageId: 'tooFewWords',
    };
  if (allAlphabeticWordsUppercase({ words, },))
    return {
      status: 'fail',
      messageId: 'allUppercase',
    };
  if (isBareCamelIdentifier({
    description,
    words,
  },))
    return {
      status: 'fail',
      messageId: 'bareCamelIdentifier',
    };
  if (repeated)
    return {
      status: 'fail',
      messageId: 'repeatedMeaningfulWord',
    };
  if (namespace.isNamespaced && (namespace.tailWords
    .length
    < MIN_NAMESPACED_TAIL_WORD_COUNT))
    return {
      status: 'fail',
      messageId: 'shortNamespacedTail',
    };
  if ((!namespace.isNamespaced) && (lowered[0] === NEGATION_PREFIX_NO)
    && (!marker))
    return {
      status: 'fail',
      messageId: 'startsWithNoWithoutMarker',
    };
  if ((!namespace.isNamespaced) && (lowered[0] === NEGATION_PREFIX_NOT)
    && (!marker))
    return {
      status: 'fail',
      messageId: 'startsWithNotWithoutMarker',
    };
  if ((!namespace.isNamespaced) && (words.length === SHORT_PHRASE_WORD_COUNT)
    && (!marker)) {
    /**
     Third word of a 3-word phrase, gated for verb-like endings.
     */
    const thirdWord = words.at(2,);
    if ((thirdWord !== undefined) && (!endsVerbLike({ word: thirdWord, },)))
      return {
        status: 'fail',
        messageId: 'shortPhraseLacksSpecificityMarker',
      };
  }
  return { status: 'pass', };
}
