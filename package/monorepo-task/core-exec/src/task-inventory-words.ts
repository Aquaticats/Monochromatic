/**
 Splits a simple command line into argv words when no shell is needed.

 @module
 */

/**
 Marks a line that cannot be split into argv words without a shell.
 */
export const NEEDS_SHELL: unique symbol = Symbol('command line needs a shell to split words');

/**
 Characters that force a shell when they appear in a command.
 */
const SHELL_SYNTAX = '\n\r|&;<>$`(){}*?[]~\u0000';

/**
 Splits a simple command line into argv words, or answers {@link NEEDS_SHELL}.

 @param command - one shell body line

 @returns argv words or the sentinel for a line that needs a shell

 @example
 ```ts
 simpleWords({ command: 'node src/index.ts' }); // ['node', 'src/index.ts']
 ```
 */
export function simpleWords({ command, }: { readonly command: string; },): readonly string[] | typeof NEEDS_SHELL {
  for (const character of command) {
    if (SHELL_SYNTAX.includes(character,))
      return NEEDS_SHELL;
  }
  /**
   The state value.
   */
  const state = {
    words: [] as string[],
    current: '',
    quote: '',
    started: false,
  };
  for (let index = 0; index < command.length; index += 1) {
    /**
     The character value.
     */
    const character = command.charAt(index,);
    if (state.quote !== '') {
      if (character === state.quote) {
        state.quote = '';
        continue;
      }
      if ((character === '\\') && (state.quote === '"')
        && ((index + 1) < command.length)) {
        index += 1;
        state.current += command.charAt(index,);
        continue;
      }
      state.current += character;
      continue;
    }
    if ((character === '"') || (character === "'")) {
      state.quote = character;
      state.started = true;
      continue;
    }
    if ((character === '\\') && ((index + 1) < command.length)) {
      index += 1;
      state.current += command.charAt(index,);
      state.started = true;
      continue;
    }
    if ((character === ' ') || (character === '\t')) {
      if (state.started || (state.current !== '')) {
        state.words
          .push(state.current,);
        state.current = '';
        state.started = false;
      }
      continue;
    }
    state.current += character;
    state.started = true;
  }
  if (state.quote !== '')
    return NEEDS_SHELL;
  if (state.started || (state.current !== ''))
    state.words
      .push(state.current,);
  /**
   The anonymous value.
   */
  const [first] = state.words;
  if (first === undefined)
    return NEEDS_SHELL;
  if (first.includes('=',))
    return NEEDS_SHELL;
  return state.words;
}
