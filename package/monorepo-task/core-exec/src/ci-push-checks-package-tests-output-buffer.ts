/**
 One package's buffered output of the package tests check, printed as one `::group::` when its run ends.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

import type { OutputWriter, } from './ci-push-checks-package-tests-task.ts';

//region The buffer

/**
 What one package's output buffer gives its run and the step.
 */
export type PackageTestOutputBuffer = {
  /**
   Appends raw output text to this package's buffer.
   */
  readonly write: OutputWriter;
  /**
   Appends one line and its break to this package's buffer.
   */
  readonly print: (line: string,) => void;
  /**
   Prints this package's one group, with the lines its output left.
   */
  readonly flush: () => void;
};

/**
 Makes the buffer of one package's output, keeping its complete lines apart from every other package's.

 @param title - the title of this package's group

 @param print - where the group's lines go

 @returns the buffer's writers and flush

 @example
 ```ts
 const buffer = packageTestOutputBufferOf({ title: 'package/a/core (1 of 2)', print: say });
 buffer.write('a line\n');
 buffer.flush();
 ```
 */
export function packageTestOutputBufferOf({
  title,
  print,
}: {
  readonly title: string;
  readonly print: (line: string,) => void;
},): PackageTestOutputBuffer {
  /**
   The complete lines of this package's output.
   */
  const buffered: string[] = [];
  /**
   The line that has not ended yet.
   */
  const pending = { text: '', };
  /**
   Appends raw text to this package's output.

   @param text - the raw output text
   */
  function write(text: string,): void {
    pending.text += text;
    /**
     The lines between this package's line breaks.
     */
    const lines = pending.text
      .split('\n',);
    pending.text = lines.pop() ?? '';
    for (const line of lines) buffered.push(line,);
  }
  /**
   Appends one line and its break to this package's output.

   @param line - the line's text
   */
  function printLine(line: string,): void {
    write(`${line}\n`,);
  }
  /**
   Prints this package's one group, after its run ended.
   */
  function flush(): void {
    if (pending.text !== '') {
      buffered.push(pending.text,);
      pending.text = '';
    }
    print(`::group::${title}`,);
    for (const line of buffered) print(line,);
    print('::endgroup::',);
  }
  return {
    write,
    print: printLine,
    flush,
  };
}

//endregion The buffer
