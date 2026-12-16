/**
 Turns what a program printed into the one line a run's summary carries: its lines kept in order, its blank lines dropped, and its
 lines joined so no newline of the program can open a line of the summary of its own.

 @module
 */

import type { CommandOutput, } from './run-command.ts';

/**
 Flattens a program's output into one line, dropping its blank lines and separating its lines with `; `.

 @param text - what the program printed
 

 @returns the text on one line
 

 @example
 ```ts
 const line = oneLineOf({ text: 'fatal: one\nfatal: two\n', });
 ```
 */
export function oneLineOf({ text, }: { readonly text: string },): string {
  return text.split('\n',)
    .map(function withoutEnds(line,) {
      return line.trim();
    },)
    .filter(function isNotEmpty(line,) {
      return line !== '';
    },)
    .join('; ',);
}

/**
 Says why a command did not run to an answer, naming its own problem or what it printed.

 @param answered - what the command answered
 

 @returns the reason in one line
 

 @example
 ```ts
 const reason = failureOf({ answered: { status: -1, stdout: '', stderr: '', problem: 'spawn git ENOENT' }, });
 ```
 */
export function failureOf({ answered, }: { readonly answered: CommandOutput },): string {
  if (answered.problem !== undefined) {
    return oneLineOf({ text: answered.problem, },);
  }
  /**
   What the command printed to its standard error, which names the reason when it gave one.
   */
  const complained = oneLineOf({ text: answered.stderr, },);
  if (complained !== '') {
    return complained;
  }
  /**
   What the command printed to its standard output, which some commands use for their complaint.
   */
  const printed = oneLineOf({ text: answered.stdout, },);
  return (printed === '') ? 'it printed nothing' : printed;
}
