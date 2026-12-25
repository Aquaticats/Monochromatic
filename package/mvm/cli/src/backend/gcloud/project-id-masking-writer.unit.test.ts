/**
 Controls for the writer that masks the project id in a running guest command's
 output: what it writes at once, what it holds, and that no way of cutting the
 output into chunks lets a whole project id through.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  projectIdMaskingWriter,
  shortProjectForm,
} from '../../../dist/final/node/index.mjs';

//region Helpers

/**
 Project id of the made-up project.
 */
const PROJECT_ID = 'blue-example-project';

/**
 A place that keeps each text written to it.

 @returns the texts written so far and the sink that adds to them
 */
function keepingSink(): {
  readonly texts: string[];
  readonly sink: { readonly write: (text: string,) => void; };
} {
  /**
   Texts in the order they were written.
   */
  const texts: string[] = [];
  return {
    sink: {
      write(text,): void {
        texts.push(text,);
      },
    },
    texts,
  };
}

/**
 Writes chunks through one masking writer and ends it.

 @param chunks - chunks in the order they arrive

 @param projectId - project id to mask

 @returns everything the writer wrote, joined
 */
function maskedOf({
  chunks,
  projectId,
}: {
  readonly chunks: readonly Buffer[];
  readonly projectId: string;
},): string {
  /**
   Writer under test.
   */
  const writer = projectIdMaskingWriter(projectId,);
  /**
   What it wrote.
   */
  const { sink, texts, } = keepingSink();
  for (const chunk of chunks) {
    writer.write(
      chunk,
      sink,
    );
  }
  writer.end(sink,);
  return texts.join('',);
}

//endregion Helpers

await describe({
  name: projectIdMaskingWriter.name,
  children: [
    it({
      name: 'writes a line whole as soon as it is printed, also one without a line break',
      fn: async () => {
        for (const line of [
          'Password: ',
          'one line\n',
          'a longer line that goes on well past the length of a project id',
        ]) {
          /**
           What the writer wrote before the stream ended.
           */
          const { sink, texts, } = keepingSink();
          /**
           Writer under test.
           */
          const writer = projectIdMaskingWriter(PROJECT_ID,);
          writer.write(
            Buffer.from(line,),
            sink,
          );
          expect(texts.join('',),).toBe(line,);
        }
      },
    },),
    it({
      name: 'holds only the end that begins the project id, and writes it when other text follows or the stream ends',
      fn: async () => {
        /**
         Start of the project id at the end of a chunk.
         */
        const started = PROJECT_ID.slice(
          0,
          PROJECT_ID.indexOf('-',) + 1,
        );
        /**
         Writer under test.
         */
        const writer = projectIdMaskingWriter(PROJECT_ID,);
        /**
         What it wrote.
         */
        const { sink, texts, } = keepingSink();
        writer.write(
          Buffer.from(`the sky is ${started}`,),
          sink,
        );
        expect(texts.join('',),).toBe('the sky is ',);
        writer.write(
          Buffer.from(`green, and ${started}`,),
          sink,
        );
        expect(texts.join('',),).toBe(`the sky is ${started}green, and `,);
        writer.end(sink,);
        expect(texts.join('',),).toBe(`the sky is ${started}green, and ${started}`,);
      },
    },),
    it({
      name: 'masks the project id wherever two chunks cut the output, also an id that repeats its own start',
      fn: async () => {
        for (const projectId of [
          PROJECT_ID,
          'abcabc',
        ]) {
          /**
           Output with the id at its start, twice in a row, and at its end.
           */
          const output = Buffer.from(`${projectId} é in ${projectId}${projectId}, then ${projectId}`,);
          /**
           The same output with every id masked.
           */
          const expected = output.toString('utf8',)
            .split(projectId,)
            .join(shortProjectForm(projectId,),);
          for (let cut = 0; cut <= output.length; cut += 1) {
            expect(maskedOf({
              chunks: [
                output.subarray(
                  0,
                  cut,
                ),
                output.subarray(cut,),
              ],
              projectId,
            },),).toBe(expected,);
          }
          expect(maskedOf({
            chunks: [...output,].map(function chunkOf(byte,) {
              return Buffer.from([byte,],);
            },),
            projectId,
          },),).toBe(expected,);
        }
      },
    },),
    it({
      name: 'writes everything at once when no project id is known',
      fn: async () => {
        /**
         What the writer wrote before the stream ended.
         */
        const { sink, texts, } = keepingSink();
        /**
         Writer that knows no project.
         */
        const writer = projectIdMaskingWriter('',);
        writer.write(
          Buffer.from(PROJECT_ID,),
          sink,
        );
        expect(texts.join('',),).toBe(PROJECT_ID,);
      },
    },),
  ],
},);
