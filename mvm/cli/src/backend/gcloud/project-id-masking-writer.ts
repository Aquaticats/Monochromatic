/**
 A stream writer that masks the project id in what a running guest command
 prints, and writes everything else at once.

 @module
 */

import { StringDecoder, } from 'node:string_decoder';

import { shortProjectForm, } from './masking.ts';

//region Writer

/**
 Where masked text goes, such as `process.stdout`.
 */
export type MaskedTextSink = {
  readonly write: (text: string,) => unknown;
};

/**
 Writer of one stream, with the text it holds between two chunks.
 */
export type ProjectIdMaskingWriter = {
  readonly write: (
    chunk: Buffer,
    sink: MaskedTextSink,
  ) => void;
  readonly end: (sink: MaskedTextSink,) => void;
};

/**
 Counts the characters at the end of a text that could be the start of a
 project id whose rest comes with the next chunk.

 @param projectId - project id to mask, or empty when none is known

 @param text - text that holds no whole project id

 @returns length of the longest end of the text that begins the project id, or zero

 @example
 ```ts
 startedProjectIdLength({ projectId: 'blue-example', text: 'in blue-ex' }); // 7
 ```
 */
function startedProjectIdLength({
  projectId,
  text,
}: {
  readonly projectId: string;
  readonly text: string;
},): number {
  /**
   Longest end worth comparing: one character less than the whole id.
   */
  const longest = Math.min(
    projectId.length - 1,
    text.length,
  );
  for (let length = longest; length > 0; length -= 1) {
    if (projectId.startsWith(text.slice(-length,),))
      return length;
  }
  return 0;
}

/**
 Makes a writer that replaces the project id wherever it appears, also when two
 chunks split it. It holds back only an end of the text that begins the project
 id, so the last line of a command that goes on running is seen when it is
 printed.

 @param projectId - project id to mask, or empty when none is known

 @returns write and end functions taking the destination

 @example
 ```ts
 const writer = projectIdMaskingWriter('blue-example-project');
 child.stdout.on('data', (chunk) => writer.write(chunk, process.stdout));
 child.once('close', () => writer.end(process.stdout));
 ```
 */
export function projectIdMaskingWriter(projectId: string,): ProjectIdMaskingWriter {
  /**
   Masked form printed in the project id's place.
   */
  const short = shortProjectForm(projectId,);
  /**
   Decoder keeping multi-byte characters whole across chunks.
   */
  const decoder = new StringDecoder('utf8',);
  /**
   Start of a project id held for the next chunk.
   */
  const pending = { start: '', };
  return {
    end(sink,): void {
      // The held text is only the start of an id, so nothing in it needs a mask.
      /**
       Text still held when the stream ended.
       */
      const rest = `${pending.start}${decoder.end()}`;
      pending.start = '';
      if (rest !== '')
        sink.write(rest,);
    },
    write(
      chunk,
      sink,
    ): void {
      /**
       Decoded text, the held start first.
       */
      const text = `${pending.start}${decoder.write(chunk,)}`;
      /**
       Text after the last whole project id, counted from the left as the replacement does.
       */
      const [afterLastId = '',] = (projectId === '') ? [text,] : text.split(projectId,)
        .slice(-1,);
      /**
       Length of the end that may be the start of a split project id.
       */
      const held = startedProjectIdLength({
        projectId,
        text: afterLastId,
      },);
      /**
       Text that can be written now.
       */
      const ready = text.slice(
        0,
        text.length - held,
      );
      pending.start = text.slice(text.length - held,);
      if (ready !== '') {
        sink.write((projectId === '') ? ready : ready.replaceAll(
          projectId,
          short,
        ),);
      }
    },
  };
}

//endregion Writer
