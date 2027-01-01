/**
 Command words read from a fish or PowerShell script, and the redirection words dropped before targets are judged.

 A redirection target is a file the command reads or writes, not a path it deletes,
 so a computed redirection target must never be read as a deletion operand.
 Quoted spellings such as `'>'` stay operands because only an unquoted redirection operator redirects.

 @module
 */

//region Types

/**
 One word of a fish or PowerShell command, with its shell spelling and its value after quote removal.
 */
type ScriptCommandWord = {
  /**
   Word value after quote removal, which the deletion checks judge for collapsed targets.
   */
  readonly value: string;
  /**
   Original source spelling, which says whether the shell computes the word.
   */
  readonly sourceText: string;
  /**
   Offset of the word's first character in the script text.
   */
  readonly offset: number;
};

/**
 One simple command read from a script, with the pipeline flag a PowerShell pipeline sets.
 */
type ScriptCommand = {
  /**
   Words of the command, in source order.
   */
  readonly words: readonly ScriptCommandWord[];
  /**
   Offset where the command starts.
   */
  readonly offset: number;
  /**
   Whether the command sits after a pipe and receives its paths from the pipeline.
   */
  readonly pipedFromPrevious: boolean;
};

/**
 What a word does as a redirection operator.
 */
type RedirectionKind =
  | 'attached-target'
    | 'needs-next-word'
    | 'self-contained'
    | 'none';

//endregion Types

//region Reads

/**
 Reports whether one character is an ASCII digit.

 @param character - character to inspect

 @returns whether the character is `0` through `9`

 @example
 ```ts
 isAsciiDigit('7'); // true
 ```
 */
function isAsciiDigit(character: string,): boolean {
  return (character >= '0') && (character <= '9');
}

/**
 Reads the optional file descriptor prefix of one redirection word.

 @param sourceText - word's source spelling

 @returns offset of the first character after the prefix

 @example
 ```ts
 afterFileDescriptorPrefix('2>log'); // 1
 ```
 */
function afterFileDescriptorPrefix(sourceText: string,): number {
  /**
   Offset of the first character after the prefix being read.
   */
  let index = 0;
  while (index < sourceText.length) {
    /**
     Character at the inspected offset.
     */
    const character = sourceText.charAt(index,);
    if ((character === '*') || isAsciiDigit(character,)) {
      index += 1;
      continue;
    }
    break;
  }
  return index;
}

/**
 Classifies one unquoted word as a redirection operator, its attached target, or neither.

 @param sourceText - word's source spelling

 @returns what the word does as a redirection

 @example
 ```ts
 redirectionKindOf('2>&1'); // 'self-contained'
 redirectionKindOf('>$log'); // 'attached-target'
 redirectionKindOf('>'); // 'needs-next-word'
 ```
 */
function redirectionKindOf(sourceText: string,): RedirectionKind {
  return (function readsRedirectionKind(): RedirectionKind {
    if (sourceText.length === 0)
      return 'none';
    /**
     Offset of the redirection direction character being read.
     */
    let index = afterFileDescriptorPrefix(sourceText,);
    if (sourceText.charAt(index,) === '&') {
      index += 1;
      if (sourceText.charAt(index,) !== '>')
        return 'none';
      index += 1;
      if (sourceText.charAt(index,) === '>')
        index += 1;
      return (index === sourceText.length) ? 'needs-next-word' : 'attached-target';
    }
    /**
     Redirection direction character, or empty text when the word is no redirection.
     */
    const direction = sourceText.charAt(index,);
    if ((direction !== '>') && (direction !== '<'))
      return 'none';
    index += 1;
    if (sourceText.charAt(index,) === direction)
      index += 1;
    if (sourceText.charAt(index,) === '&') {
      /**
       Offset just after the descriptor digits following the ampersand.
       */
      let digitEnd = index + 1;
      /**
       Number of descriptor digits read after the ampersand.
       */
      let digitCount = 0;
      while ((digitEnd < sourceText.length) && isAsciiDigit(sourceText.charAt(digitEnd,))) {
        digitEnd += 1;
        digitCount += 1;
      }
      if ((digitCount > 0) && (digitEnd === sourceText.length))
        return 'self-contained';
    }
    if (index === sourceText.length)
      return 'needs-next-word';
    return 'attached-target';
  })();
}

/**
 Drops redirection operators and their targets from a command's words.

 @param words - words of one command in source order

 @returns the words that are command arguments rather than redirection syntax

 @example
 ```ts
 withoutRedirectionWords([{ value: 'rm', sourceText: 'rm', offset: 0 }, { value: '>$log', sourceText: '>$log', offset: 3 }]);
 ```
 */
function withoutRedirectionWords(words: readonly ScriptCommandWord[],): readonly ScriptCommandWord[] {
  /**
   Words kept as command arguments.
   */
  const kept: ScriptCommandWord[] = [];
  for (let index = 0; index < words.length; index += 1) {
    /**
     Word inspected as redirection syntax or argument.
     */
    const word = words[index];
    if (word === undefined)
      break;
    /**
     What this word does as a redirection.
     */
    const kind = redirectionKindOf(word.sourceText,);
    if (kind === 'needs-next-word') {
      index += 1;
      continue;
    }
    if (kind !== 'none')
      continue;
    kept.push(word,);
  }
  return kept;
}

/**
 Spells one command as the line its source wrote, joining its words with spaces.

 @param words - words of one command in source order

 @returns command line text reported in a finding

 @example
 ```ts
 commandLineOfWords([{ value: 'rm', sourceText: 'rm', offset: 0 }, { value: '$d', sourceText: '$d', offset: 3 }]); // 'rm $d'
 ```
 */
function commandLineOfWords(words: readonly ScriptCommandWord[],): string {
  return words
    .map(function sourceOf(word,): string {
      return word.sourceText;
    },)
    .join(' ',);
}

//endregion Reads

export {
  commandLineOfWords,
  redirectionKindOf,
  withoutRedirectionWords,
};
export type {
  RedirectionKind,
  ScriptCommand,
  ScriptCommandWord,
};
