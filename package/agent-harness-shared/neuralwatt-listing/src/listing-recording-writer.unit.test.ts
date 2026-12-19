/**
 Tests for the generator of the Neuralwatt listing recording.

 The emission tests drive the pure writers with a stand-in listing, and the
 failure test drives the read with a stand-in transport; no suite reaches the
 endpoint, and no suite writes into `src/generated/`.

 @module
 */

import {
  mkdtempDisposable,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  scratchRoot,
} from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  ListingRecordingError,
  recordingFolderUrl,
  recordingRefusalLine,
  writeListingRecording,
} from '../dist/final/node/listing-recording-writer.mjs';

//region Fixtures

/**
 Listing entry the stand-in transport answers with.

 @param id - model id the entry carries

 @returns a serviceable listing entry carrying a window and a cap
 */
function listingEntry(id: string,) {
  return {
    id,
    max_model_len: 262_128,
    metadata: {
      display_name: `Display ${id}`,
      capabilities: { vision: false, reasoning: false, },
      limits: { max_context_length: 262_128, max_output_tokens: 131_072, },
    },
  };
}

/**
 Transport answering with the entries a case hands it.

 @param data - members the listing's `data` array carries

 @returns a fetcher the writer is handed
 */
function listingTransport(data: readonly unknown[],) {
  return async function fetcher() {
    return {
      ok: true,
      status: 200,
      json: async () => ({ data, }),
    };
  };
}

/**
 Time a case pins the recording's fetch instant to.
 */
const PINNED_CLOCK_ISO = '2026-01-02T03:04:05.000Z';

/**
 Clock a case hands the writer, so the recorded instant is the test's.

 @returns the pinned clock
 */
function pinnedClock(): Date {
  return new Date(PINNED_CLOCK_ISO,);
}

//endregion Fixtures

await describe({
  name: '',
  children: [
    //region Written modules

    describe({
      name: writeListingRecording.name,
      children: [
        it({
          name: 'writes one chunk per four entries and an index that joins them',
          fn: async () => {
            await using scratchDirectory = await mkdtempDisposable(join(await scratchRoot(), 'neuralwatt-recording-writer-',),);
            /**
             Entries the stand-in listing carries: one more than a single chunk
             holds, so the case proves the split.
             */
            const entries = [
              listingEntry('first',),
              listingEntry('second',),
              listingEntry('third',),
              listingEntry('fourth',),
              listingEntry('fifth',),
            ];
            const result = await writeListingRecording({
              targetFolder: scratchDirectory.path,
              fetcher: listingTransport(entries,),
              now: pinnedClock,
            },);
            expect(result.entries,).toBe(entries.length,);
            expect(result.chunks,).toBe(2,);
            expect(result.fetchedAt,).toBe(PINNED_CLOCK_ISO,);
            /**
             Written module names, sorted so the case names each one.
             */
            const { readdir, } = await import('node:fs/promises',);
            expect((await readdir(scratchDirectory.path,)).toSorted(),).toEqual([
              'neuralwatt-listing-recording-chunk-1.ts',
              'neuralwatt-listing-recording-chunk-2.ts',
              'neuralwatt-listing-recording.ts',
            ],);
          },
        }),
        it({
          name: 'carries every id the listing answered with, in order, and the pinned instant',
          fn: async () => {
            await using scratchDirectory = await mkdtempDisposable(join(await scratchRoot(), 'neuralwatt-recording-writer-',),);
            await writeListingRecording({
              targetFolder: scratchDirectory.path,
              fetcher: listingTransport([listingEntry('alpha',), listingEntry('beta',),],),
              now: pinnedClock,
            },);
            /**
             The written index and chunks, read back as the text they are.
             */
            const { readFile, } = await import('node:fs/promises',);
            const index = await readFile(join(scratchDirectory.path, 'neuralwatt-listing-recording.ts',), 'utf8',);
            expect(index,).toContain('NEURALWATT_LISTING_RECORDING_FETCHED_AT',);
            expect(index,).toContain(PINNED_CLOCK_ISO,);
            expect(index,).toContain('...neuralWattListingRecordingChunk1',);
            const chunk = await readFile(join(scratchDirectory.path, 'neuralwatt-listing-recording-chunk-1.ts',), 'utf8',);
            expect(chunk,).toContain('\'alpha\'',);
            expect(chunk,).toContain('\'beta\'',);
            expect(chunk.indexOf('\'alpha\'',),).toBeLessThan(chunk.indexOf('\'beta\'',),);
            // The fixture's window is 262128, which the repository's style spells
            // with one separator; a regrouping bug turns it into `128_262`.
            expect(chunk,).toContain('262_128',);
          },
        }),
        it({
          name: 'names the generating task in every module it writes',
          fn: async () => {
            await using scratchDirectory = await mkdtempDisposable(join(await scratchRoot(), 'neuralwatt-recording-writer-',),);
            await writeListingRecording({
              targetFolder: scratchDirectory.path,
              fetcher: listingTransport([listingEntry('only',),],),
              now: pinnedClock,
            },);
            const { readFile, } = await import('node:fs/promises',);
            /**
             The index and its one chunk, read together.
             */
            const moduleNames = ['neuralwatt-listing-recording.ts', 'neuralwatt-listing-recording-chunk-1.ts',];
            /**
             Their sources, read in one pass.
             */
            const sources = await Promise.all(moduleNames.map(function readModule(name: string,) {
              return readFile(join(scratchDirectory.path, name,), 'utf8',);
            },),);
            for (const source of sources)
              expect(source,).toContain(
                'pants --no-pantsd export-codegen //package/agent-harness-shared/neuralwatt-listing:generate.listing-recording',
              );
          },
        }),
        it({
          name: 'removes the chunks a longer earlier run wrote',
          fn: async () => {
            await using scratchDirectory = await mkdtempDisposable(join(await scratchRoot(), 'neuralwatt-recording-writer-',),);
            const { writeFile, readdir, } = await import('node:fs/promises',);
            await writeFile(join(scratchDirectory.path, 'neuralwatt-listing-recording-chunk-9.ts',), '// stale\n', 'utf8',);
            await writeFile(join(scratchDirectory.path, 'unrelated-note.txt',), 'kept\n', 'utf8',);
            await writeListingRecording({
              targetFolder: scratchDirectory.path,
              fetcher: listingTransport([listingEntry('only',),],),
              now: pinnedClock,
            },);
            /**
             Module folder contents after the shorter run.
             */
            const names = (await readdir(scratchDirectory.path,)).toSorted();
            expect(names,).not.toContain('neuralwatt-listing-recording-chunk-9.ts',);
            expect(names,).toContain('unrelated-note.txt',);
          },
        }),
      ],
    }),

    //endregion Written modules

    //region Refusals

    describe({
      name: recordingRefusalLine.name,
      children: [
        it({
          name: 'names the task to run and keeps one line',
          fn: async () => {
            /**
             Line one failed build prints.
             */
            const line = recordingRefusalLine(new Error('the live listing read did not answer',),);
            expect(line,).toContain('could not be generated',);
            expect(line,).toContain(
              'pants --no-pantsd export-codegen //package/agent-harness-shared/neuralwatt-listing:generate.listing-recording',
            );
            expect(line,).not.toContain('\n',);
          },
        }),
        it({
          name: 'reads a thrown non-error the same way',
          fn: async () => {
            expect(recordingRefusalLine('something else',),).toContain('something else',);
          },
        }),
      ],
    }),

    describe({
      name: 'a live read that does not answer',
      children: [
        it({
          name: 'throws before any module is written',
          fn: async () => {
            await using scratchDirectory = await mkdtempDisposable(join(await scratchRoot(), 'neuralwatt-recording-writer-',),);
            let caught: unknown;
            try {
              await writeListingRecording({
                targetFolder: scratchDirectory.path,
                fetcher: async () => {
                  throw new Error('connection refused',);
                },
                now: pinnedClock,
              },);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(ListingRecordingError,);
            /**
             Folder contents after the refused read: nothing written.
             */
            const { readdir, } = await import('node:fs/promises',);
            expect(await readdir(scratchDirectory.path,),).toEqual([],);
          },
        }),
        it({
          name: 'throws when the listing maps to no serviceable model',
          fn: async () => {
            await using scratchDirectory = await mkdtempDisposable(join(await scratchRoot(), 'neuralwatt-recording-writer-',),);
            let caught: unknown;
            try {
              await writeListingRecording({
                targetFolder: scratchDirectory.path,
                fetcher: listingTransport([{ metadata: {}, },],),
                now: pinnedClock,
              },);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(ListingRecordingError,);
            expect((caught as Error).message,).toContain('no serviceable model',);
          },
        }),
      ],
    }),

    describe({
      name: recordingFolderUrl.name,
      children: [
        it({
          name: 'names the ignored generated folder beside the modules that read it',
          fn: async () => {
            expect((await recordingFolderUrl()).pathname.endsWith('/src/generated/'),).toBe(true,);
          },
        }),
      ],
    }),

    //endregion Refusals
  ],
},);
