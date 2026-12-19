/**
 What a command that did not answer 0 said, taken from both ends of what it printed, so the one line a start prints about a failed
 command carries what a person needs to mend it.

 A bundler announces a failure on its standard error and names the file and the line last, and a program that ended before it printed
 anything says nothing at all: keeping the first and the last thing it printed is enough for both, and neither a window of one stream
 nor its tail is.

 @module
 */

//region Constants

/**
 How many bytes of a complaint a line keeps, which is enough for the first thing the program said and where it said it.
 */
const COMPLAINT_BYTES = 240;

//endregion Constants

//region What a command said

/**
 What a command answered, as the two streams it printed on and the status it exited with.
 */
export type AnswerOfACommand = {
  /**
   The status the command exited with, which a command a signal ended never gives.
   */
  readonly status: number;

  /**
   What the command printed on its standard output.
   */
  readonly stdout: string;

  /**
   What the command printed on its standard error, where a compiler, a bundler and a script's own throw all put the reason.
   */
  readonly stderr: string;
};

/**
 The lines of a stream that hold anything, trimmed and in the order the program printed them.

 @param stream - what the program printed on one of its streams

 @returns every line that holds something, or none when the stream held nothing

 @example
 ```ts
 const said = linesThatHoldSomething({ stream: answered.stderr, });
 ```
 */
function linesThatHoldSomething({ stream, }: { readonly stream: string },): readonly string[] {
  return stream
    .split('\n',)
    .map(function trimmed(line: string,): string {
      return line.trim();
    },)
    .filter(function holdsSomething(line: string,): boolean {
      return line.length > 0;
    },);
}

/**
 What a failed command said, in one line.

 The standard error is read first, because that is where a bundler, a compiler and a task's own throw put the reason; a program that
 said nothing there is read on its standard output, because a script that prints its reason with `console.log` and then exits non-zero
 is one a reader still has to be told about.

 @param answered - the two streams and the status the command answered with

 @returns the first and the last line it printed, cut to the bytes a line keeps, or nothing when it printed nothing

 @example
 ```ts
 const complaint = complaintOf({ answered: await run({ command: 'pants', words: ['--no-pantsd', 'export-codegen', '//package/x:generate'], },), });
 ```
 */
export function complaintOf({ answered, }: { readonly answered: AnswerOfACommand },): string {
  /**
   The lines the program printed, on its standard error when it printed anything there and on its standard output otherwise.
   */
  const said = [
    ...linesThatHoldSomething({ stream: answered.stderr, }),
  ];
  /**
   The lines a reader is given, which are the standard error's when it held anything and the standard output's otherwise.
   */
  const printed = said.length > 0 ? said : linesThatHoldSomething({ stream: answered.stdout, },);
  /**
   The first line and the last, which are one line when the program printed one.
   */
  const first = printed.at(0,);
  /**
   The last line that holds anything, which names the file and the line for a bundler that printed several.
   */
  const last = printed.at(-1,);
  if ((first === undefined) || (last === undefined)) {
    return '';
  }
  /**
   What a reader is given, which names one line once when the last is the first.
   */
  const told = first === last ? first : `${first} ... ${last}`;
  return told.slice(
    0,
    COMPLAINT_BYTES,
  );
}

/**
 What a command that exited non-zero said, as a reason a line carries: the status, and what the command printed when it printed
 anything.

 @param answered - the two streams and the status the command answered with

 @returns the status, and the complaint after it when the command made one

 @example
 ```ts
 const reason = complaintAndStatusOf({ answered, });
 ```
 */
export function complaintAndStatusOf({ answered, }: { readonly answered: AnswerOfACommand },): string {
  /**
   What the command printed, which a line keeps when it printed anything.
   */
  const complaint = complaintOf({ answered, },);
  return `${String(answered.status,)}${complaint.length === 0 ? '' : `: ${complaint}`}`;
}

//endregion What a command said
