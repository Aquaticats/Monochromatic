/**
 Refuses a `run-commit` whose command line has a word before `--` that is no
 option. The parser would take it for the first word of the command, so
 `--needs rust npm -- cargo test` rented a machine and ran a program `npm`.

 @module
 */

/**
 Throws when a word that belongs to no option stands before `--`.

 @param rawArgs - words as typed, where the first `--` begins the command

 @param words - words the parser took for the command

 @throws Error naming the word, before anything is rented

 @example
 ```ts
 refuseAWordBeforeTheDoubleDash({ rawArgs: ['run-commit', '--', 'true'], words: ['true'] });
 ```
 */
export function refuseAWordBeforeTheDoubleDash({
  rawArgs,
  words,
}: {
  readonly rawArgs: readonly string[];
  readonly words: readonly string[];
},): void {
  /**
   Where the command begins, or -1 when the line has no `--`.
   */
  const at = rawArgs.indexOf('--',);
  /**
   First word the parser took for the command.
   */
  const [first,] = words;
  if (
    (at === (-1))
    || (first === undefined)
    || (first === rawArgs[at + 1])
  )
    return;
  throw new Error(
    `nothing was rented: the word ${first} stands before -- and belongs to no option, so it would have become the command; write the command after --, and give --needs once for each need, such as --needs rust --needs npm`,
  );
}
