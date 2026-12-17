/**
 Shell-text word splitting for the Pants BUILD-file generator.

 The generator emits one `args` entry per word and never wraps a body in a shell. A shell text therefore becomes an
 argv list only when the text names words and quoting alone, with no shell syntax, expansion or command separator.
 Anything else is refused with its reason instead of being guessed at.

 @module
 */

/**
 Result of splitting one shell text.
 */
export type WordSplit =
  | {
    readonly ok: true;
    readonly words: readonly string[]
  }
    | {
      readonly ok: false;
      readonly reason: string
    };

//region Character classes

/**
 Whether one character starts a shell variable or command expansion after `$`.

 @param character - character after the dollar sign

 @returns true for a character that makes `$` expand in a POSIX shell

 @example
 ```ts
 startsShellExpansion('H'); // true
 ```
 */
function startsShellExpansion(character: string,): boolean {
  return ((character >= 'a') && (character <= 'z'))
    || ((character >= 'A') && (character <= 'Z'))
    || ((character >= '0') && (character <= '9'))
    || (character === '_')
    || (character === '{')
    || (character === '(')
    || (character === '*')
    || (character === '@')
    || (character === '#')
    || (character === '?')
    || (character === '$')
    || (character === '!')
    || (character === '-');
}

/**
 Read the name of an unbraced variable expansion for a refusal message.

 @param text - shell text

 @param dollarPosition - position of the dollar sign

 @returns `$NAME` for a plain name, otherwise an empty string

 @example
 ```ts
 variableNameAt({ text: '$HOME/x', dollarPosition: 0 }); // '$HOME'
 ```
 */
function variableNameAt({
  text,
  dollarPosition,
}: {
  readonly text: string;
  readonly dollarPosition: number;
},): string {
  /**
   The first character after the dollar sign.
   */
  const first = text.charAt(dollarPosition + 1,);
  if (!(((first >= 'a') && (first <= 'z'))
    || ((first >= 'A') && (first <= 'Z'))
    || (first === '_'))) {
    return '';
  }
  /**
   The exclusive end of the variable name.
   */
  const state = { end: dollarPosition + 2, };
  while (state.end < text.length) {
    /**
     The next character to test.
     */
    const character = text.charAt(state.end,);
    /**
     Whether the character continues a variable name.
     */
    const continues = ((character >= 'a') && (character <= 'z'))
      || ((character >= 'A') && (character <= 'Z'))
      || ((character >= '0') && (character <= '9'))
      || (character === '_');
    if (!continues) {
      break;
    }
    state.end += 1;
  }
  return text.slice(
    dollarPosition,
    state.end,
  );
}

/**
 Whether a character is a shell operator that separates or redirects commands.

 @param character - character to inspect

 @returns true for `| & ; < > ( )`

 @example
 ```ts
 isShellOperator('|'); // true
 ```
 */
function isShellOperator(character: string,): boolean {
  return (character === '|')
    || (character === '&')
    || (character === ';')
    || (character === '<')
    || (character === '>')
    || (character === '(')
    || (character === ')');
}

/**
 Whether a character performs shell globbing, brace or tilde expansion when unquoted.

 @param character - character to inspect

 @returns true for `* ? [ ] { } ~`

 @example
 ```ts
 isShellExpansion('*'); // true
 ```
 */
function isShellExpansion(character: string,): boolean {
  return (character === '*')
    || (character === '?')
    || (character === '[')
    || (character === ']')
    || (character === '{')
    || (character === '}')
    || (character === '~');
}

//endregion Character classes

//region Splitting

/**
 Describe a dollar expansion refusal.

 @param text - shell text

 @param position - dollar-sign position

 @returns the refusal reason

 @example
 ```ts
 dollarRefusal({ text: '$HOME', position: 0 }); // 'shell variable expansion "$HOME" cannot be expressed as argv'
 ```
 */
function dollarRefusal({
  text,
  position,
}: {
  readonly text: string;
  readonly position: number;
},): string {
  /**
   The variable name in the text, when it is a plain name.
   */
  const name = variableNameAt({
    text,
    dollarPosition: position,
  },);
  /**
   What the refusal calls the expansion.
   */
  const described = name === ''
    ? 'shell variable or command expansion'
    : `shell variable expansion "${name}"`;
  return `${described} cannot be expressed as argv`;
}

/**
 Split one shell text into argv words without interpreting shell syntax.

 @param command - shell text from a mise task

 @returns argv words or the reason the text needs a shell

 @example
 ```ts
 parseShellWords('node script.ts "a b" \'c d\''); // { ok: true, words: ['node', 'script.ts', 'a b', 'c d'] }
 ```
 */
export function parseShellWords(command: string,): WordSplit {
  /**
   The words collected so far and the word being built.
   */
  const state: {
    readonly words: string[];
    current: string;
    haveCurrent: boolean;
    quote: '"' | "'" | '';
    position: number;
  } = {
    words: [],
    current: '',
    haveCurrent: false,
    quote: '',
    position: 0,
  };

  /**
   Finish the word being built, when there is one.
   */
  function finishWord(): void {
    if (state.haveCurrent) {
      state.words
        .push(state.current,);
      state.current = '';
      state.haveCurrent = false;
    }
  }

  while (state.position < command.length) {
    /**
     The character at the current position.
     */
    const character = command.charAt(state.position,);

    if (state.quote === "'") {
      if (character === "'") {
        state.quote = '';
      }
      else {
        state.current += character;
      }
      state.position += 1;
      continue;
    }

    if (state.quote === '"') {
      if (character === '"') {
        state.quote = '';
        state.position += 1;
        continue;
      }
      if (character === '\\') {
        /**
         The character after the backslash.
         */
        const next = command.charAt(state.position + 1,);
        if (next === '\n') {
          state.position += 2;
          continue;
        }
        if ((next === '$') || (next === '`')
          || (next === '"')
          || (next === '\\')) {
          state.current += next;
          state.position += 2;
          continue;
        }
        state.current += `\\${next}`;
        state.position += 2;
        continue;
      }
      if (character === '`') {
        return {
          ok: false,
          reason: 'shell command substitution cannot be expressed as argv',
        };
      }
      if (character === '$') {
        /**
         The character after the dollar sign.
         */
        const next = command.charAt(state.position + 1,);
        if (next === '(') {
          return {
            ok: false,
            reason: 'shell command substitution cannot be expressed as argv',
          };
        }
        if (startsShellExpansion(next,)) {
          return {
            ok: false,
            reason: dollarRefusal({
              text: command,
              position: state.position,
            },),
          };
        }
        state.current += '$';
        state.position += 1;
        continue;
      }
      state.current += character;
      state.position += 1;
      continue;
    }

    if ((character === ' ') || (character === '\t')) {
      finishWord();
      state.position += 1;
      continue;
    }
    if ((character === '\n') || (character === '\r')) {
      return {
        ok: false,
        reason: 'unquoted newline is a shell command separator and cannot be expressed as argv',
      };
    }
    if (character === '\\') {
      /**
       The character after the backslash.
       */
      const next = command.charAt(state.position + 1,);
      if (next === '') {
        return {
          ok: false,
          reason: 'trailing backslash cannot be expressed as argv',
        };
      }
      if (next === '\n') {
        state.position += 2;
        continue;
      }
      state.current += next;
      state.haveCurrent = true;
      state.position += 2;
      continue;
    }
    if ((character === "'") || (character === '"')) {
      state.quote = character;
      state.haveCurrent = true;
      state.position += 1;
      continue;
    }
    if (character === '`') {
      return {
        ok: false,
        reason: 'shell command substitution cannot be expressed as argv',
      };
    }
    if (character === '$') {
      /**
       The character after the dollar sign.
       */
      const next = command.charAt(state.position + 1,);
      if (next === '(') {
        return {
          ok: false,
          reason: 'shell command substitution cannot be expressed as argv',
        };
      }
      if (startsShellExpansion(next,)) {
        return {
          ok: false,
          reason: dollarRefusal({
            text: command,
            position: state.position,
          },),
        };
      }
      state.current += '$';
      state.haveCurrent = true;
      state.position += 1;
      continue;
    }
    if (isShellOperator(character,)) {
      return {
        ok: false,
        reason: `shell operator "${character}" cannot be expressed as argv`,
      };
    }
    if (isShellExpansion(character,)) {
      return {
        ok: false,
        reason: `unquoted shell expansion "${character}" cannot be expressed as argv`,
      };
    }
    if ((character === '#') && (!state.haveCurrent)) {
      return {
        ok: false,
        reason: 'shell comment cannot be expressed as argv',
      };
    }
    state.current += character;
    state.haveCurrent = true;
    state.position += 1;
  }

  if (state.quote !== '') {
    return {
      ok: false,
      reason: `unterminated ${state.quote === '"' ? 'double' : 'single'} quote`,
    };
  }
  finishWord();
  if (state.words
    .length
    === 0) {
    return {
      ok: false,
      reason: 'empty command',
    };
  }
  return {
    ok: true,
    words: state.words,
  };
}

//endregion Splitting
