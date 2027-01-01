/**
 The note lines a passed quick check puts under its result, and the prefix its command prints them with.

 @module
 */

//region Reading the note lines

/**
 The start of a line a passed check prints to put a note under its result.
 */
export const QUICK_CHECK_NOTE_PREFIX = 'NOTE: ';

/**
 One command output the notes are read from.
 */
export type QuickCheckNoteSource = {
  /**
   What the command wrote to standard output.
   */
  readonly stdout: string;
  /**
   What the command wrote to standard error.
   */
  readonly stderr: string;
};

/**
 The note lines in the outputs of one passed check, without their prefix.

 @param sources - the command outputs of the check

 @returns the notes in the order the commands printed them

 @example
 ```ts
 noteLinesOf([{ stdout: 'NOTE: the age was not checked\n', stderr: '', }]);
 ```
 */
export function noteLinesOf(sources: readonly QuickCheckNoteSource[],): readonly string[] {
  const notes: string[] = [];
  for (const source of sources) {
    for (const line of `${source.stdout}${source.stderr}`.split('\n',)) {
      if (line.startsWith(QUICK_CHECK_NOTE_PREFIX,)) {
        notes.push(line.slice(QUICK_CHECK_NOTE_PREFIX.length,),);
      }
    }
  }
  return notes;
}

//endregion Reading the note lines
