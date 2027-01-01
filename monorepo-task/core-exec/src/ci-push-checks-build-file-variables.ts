/**
 The top-level assignments of a `BUILD` file: a name set to a string, a number, a list, a dictionary, another name, or
 several of these joined by `+`.

 A declaration that names a variable carries the variable's value in its own text and references, so a change of the
 variable changes every declaration that uses it. Strings are read as strings, so a name inside one is no use of a
 variable. A comprehension or a statement keyword is left unread.

 Imports only `node:` modules and sibling files that do, because the check chooser runs with the runner's own Node.

 @module
 */

import {
  BLANKS,
  WORD_CHARACTERS,
  WORD_STARTS,
  endOfRun,
  shown,
  stoppedAt,
  stringAt,
  type ReadResult,
} from './ci-push-checks-build-file-text.ts';
import {
  bracketAt,
  endOfNumber,
  isDigit,
  RESERVED_WORDS,
  skipTrivia,
  type BuildVariable,
} from './ci-push-checks-build-file-value-syntax.ts';

//region What an assignment holds

/**
 One assignment and where it ends.
 */
export type ReadAssignment = {
  /**
   What the name holds.
   */
  readonly variable: BuildVariable;
  /**
   Where the reader stands after the value.
   */
  readonly end: number;
};

//endregion What an assignment holds

//region Reading one value

/**
 One value's piece of an expression and where it ends.
 */
type Term = {
  /**
   Its words, marks and strings.
   */
  readonly pieces: readonly string[];
  /**
   Every `:name` address its strings write.
   */
  readonly references: readonly string[];
  /**
   Its text when it is one string, else nothing.
   */
  readonly stringValue?: string;
  /**
   Where it ends.
   */
  readonly end: number;
};

/**
 One piece of an expression: a string, a number, a name, a list or a dictionary.

 @param text - the text

 @param at - where the piece stands

 @param variables - the names already assigned

 @returns the piece, or where its reading stopped

 @example
 ```ts
 termAt({ text: '"a"', at: 0, variables: new Map() });
 ```
 */
function termAt({
  text,
  at,
  variables,
}: {
  readonly text: string;
  readonly at: number;
  readonly variables: ReadonlyMap<string, BuildVariable>;
},): ReadResult<Term> {
  if (at >= text.length) return stoppedAt(at,);
  /**
   The character the piece starts with.
   */
  const character = text.charAt(at,);
  if ((character === '"') || (character === '\'')) {
    /**
     The string that opens here.
     */
    const read = stringAt({
      text,
      at,
    },);
    if (!read.present) return stoppedAt(read.at,);
    return shown({
      pieces: [text.slice(
        at,
        read.value
          .end,
      ),],
      references: read.value
        .inner
        .startsWith(':',)
        ? [read.value
          .inner,]
        : [],
      stringValue: read.value
        .inner,
      end: read.value
        .end,
    },);
  }
  if ((character === '[') || (character === '{')) {
    /**
     The bracketed value.
     */
    const read = bracketAt({
      text,
      at,
      variables,
    },);
    if (!read.present) return stoppedAt(read.at,);
    return shown({
      pieces: read.value
        .pieces,
      references: read.value
        .references,
      end: read.value
        .end,
    },);
  }
  if (isDigit(character,)
    || ((character === '-') && isDigit(text.charAt(at + 1,),))) {
    /**
     Where the number ends.
     */
    const end = endOfNumber({
      text,
      at: at + (character === '-' ? 1 : 0),
    },);
    return shown({
      pieces: [text.slice(
        at,
        end,
      ),],
      references: [],
      end,
    },);
  }
  if (WORD_STARTS.includes(character,)) {
    /**
     Where this word ends.
     */
    const end = endOfRun({
      text,
      at,
      set: WORD_CHARACTERS,
    },);
    /**
     The word.
     */
    const word = text.slice(
      at,
      end,
    );
    if (RESERVED_WORDS.includes(word,)) return stoppedAt(at,);
    /**
     The variable it names, when it is one.
     */
    const variable = variables.get(word,);
    if (variable !== undefined) {
      /**
       The variable's text when it is one string.
       */
      const stringValue = variable.stringValue === undefined
        ? {}
        : { stringValue: variable.stringValue, };
      return shown({
        pieces: variable.pieces,
        references: variable.references,
        ...stringValue,
        end,
      },);
    }
    return shown({
      pieces: [word,],
      references: [],
      end,
    },);
  }
  return stoppedAt(at,);
}

/**
 One value expression, pieces joined by `+`.

 @param text - the text

 @param at - where the expression starts

 @param variables - the names already assigned

 @returns the value, or where its reading stopped

 @example
 ```ts
 expressionAt({ text: '["a"] + ["b"]', at: 0, variables: new Map() });
 ```
 */
function expressionAt({
  text,
  at,
  variables,
}: {
  readonly text: string;
  readonly at: number;
  readonly variables: ReadonlyMap<string, BuildVariable>;
},): ReadResult<Term> {
  /**
   The pieces of its text.
   */
  const pieces: string[] = [];
  /**
   The `:name` addresses its strings write.
   */
  const references: string[] = [];
  /**
   Its text when every piece is a string, and whether that text is available.
   */
  const held = {
    text: '',
    available: false,
    first: true,
  };
  /**
   How far the expression has been read.
   */
  const walk = { at: skipTrivia({
    text,
    at,
  },), };
  for (;;) {
    /**
     The next piece.
     */
    const term = termAt({
      text,
      at: walk.at,
      variables,
    },);
    if (!term.present) return stoppedAt(term.at,);
    pieces.push(...term.value
      .pieces,);
    references.push(...term.value
      .references,);
    /**
     The piece's text when it is one string.
     */
    const termStringValue = term.value
      .stringValue;
    if (held.first) {
      held.available = termStringValue !== undefined;
      if (termStringValue !== undefined) held.text = termStringValue;
      held.first = false;
    } else if ((!held.available) || (termStringValue === undefined)) {
      held.available = false;
      held.text = '';
    } else {
      held.text += termStringValue;
    }
    walk.at = term.value
      .end;
    /**
     Where the next piece or mark may stand.
     */
    const next = skipTrivia({
      text,
      at: walk.at,
    },);
    if (text.charAt(next,) !== '+') {
      /**
       The value's optional string text.
       */
      const stringValue = held.available ? { stringValue: held.text, } : {};
      return shown({
        pieces,
        references,
        ...stringValue,
        end: walk.at,
      },);
    }
    pieces.push('+',);
    walk.at = skipTrivia({
      text,
      at: next + '+'.length,
    },);
  }
}

//endregion Reading one value

//region Reading one assignment

/**
 The top-level assignment that starts at one place.

 @param text - the file's text

 @param at - where its name stands

 @param wordEnd - where its name ends

 @param variables - the names already assigned

 @returns the assignment, or where its reading stopped

 @example
 ```ts
 assignmentAt({ text: '_a = ["b"]', at: 0, wordEnd: 2, variables: new Map() });
 ```
 */
export function assignmentAt({
  text,
  at,
  wordEnd,
  variables,
}: {
  readonly text: string;
  readonly at: number;
  readonly wordEnd: number;
  readonly variables: ReadonlyMap<string, BuildVariable>;
},): ReadResult<ReadAssignment> {
  /**
   The name being assigned.
   */
  const name = text.slice(
    at,
    wordEnd,
  );
  if (RESERVED_WORDS.includes(name,)) return stoppedAt(at,);
  /**
   Where the assignment mark stands, when one follows.
   */
  const equalsAt = endOfRun({
    text,
    at: wordEnd,
    set: BLANKS,
  },);
  if ((text.charAt(equalsAt,) !== '=') || (text.charAt(equalsAt + '='.length,) === '=')) {
    return stoppedAt(at,);
  }
  /**
   The value after the mark.
   */
  const value = expressionAt({
    text,
    at: equalsAt + '='.length,
    variables,
  },);
  if (!value.present) return stoppedAt(value.at,);
  /**
   The value the expression read.
   */
  const readValue = value.value;
  /**
   The value's optional string text.
   */
  const stringValue = readValue.stringValue === undefined
    ? {}
    : { stringValue: readValue.stringValue, };
  return shown({
    variable: {
      pieces: readValue.pieces,
      references: readValue.references,
      ...stringValue,
    },
    end: readValue.end,
  },);
}

//endregion Reading one assignment
