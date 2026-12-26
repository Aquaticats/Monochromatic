/**
 Reads the measured-time lines of a job log and the text inside a GitHub workflow-run log archive.

 @module
 */

import { promisify, } from 'node:util';
import { inflateRaw, } from 'node:zlib';

import RENEWAL from './ci-push-checks-measured-times-config.data.json' with { type: 'json', };

/**
 Inflates one deflated zip entry.
 */
const runInflate = promisify(inflateRaw,);

/**
 Reads every measured time one job log holds, by list name and item.

 @param text - the job log

 @returns the times by list name and item

 @internal
 */
export function measurementsOfLog({ text, }: { readonly text: string; },): ReadonlyMap<string, ReadonlyMap<string, number>> {
  /**
   The tables and parsed pieces the loop works on.
   */
  const state: {
    readonly tables: Map<string, Map<string, number>>;
    words: string[];
    milliseconds: number;
  } = {
    tables: new Map(),
    words: [],
    milliseconds: -1,
  };
  for (const rawLine of text.split('\n',)) {
    if (!rawLine.includes(RENEWAL.measuredToken,)) continue;
    state.words = rawLine.slice(rawLine.indexOf(RENEWAL.measuredToken,)
      + RENEWAL.measuredToken
        .length,)
      .trim()
      .split(' ',);
    state.milliseconds = Number(state.words[2] ?? '',);
    if ((state.words[0] === undefined)
      || (state.words[1] === undefined)
      || ((state.words[2] ?? '') === '')
      || (!Number.isSafeInteger(state.milliseconds,))
      || (!Object.values(RENEWAL.lists,)
        .includes(state.words[0],))) continue;
    state.tables
      .set(
      state.words[0],
      (state.tables
        .get(state.words[0],)
        ?? new Map<string, number>()).set(
        state.words[1],
        state.milliseconds,
        ),
      );
  }
  return state.tables;
}

/**
 Turns a GitHub workflow-run log archive into the text of its top-level job logs.

 @param archive - the downloaded log archive bytes

 @returns the combined log text

 @internal
 */
export async function logTextOfZip({ archive, }: { readonly archive: Uint8Array; },): Promise<string> {
  /**
   The archive's bytes and the reader's loop state.
   */
  const state: {
    readonly bytes: Buffer;
    readonly parts: string[];
    end: number;
    central: number;
    nameLength: number;
    extraLength: number;
    commentLength: number;
    compressedSize: number;
    localOffset: number;
    method: number;
    name: string;
    start: number;
    text: string;
  } = {
    bytes: Buffer.from(
      archive.buffer,
      archive.byteOffset,
      archive.byteLength,
    ),
    parts: [],
    end: -1,
    central: 0,
    nameLength: 0,
    extraLength: 0,
    commentLength: 0,
    compressedSize: 0,
    localOffset: 0,
    method: 0,
    name: '',
    start: 0,
    text: '',
  };
  for (let offset = state.bytes
    .length
    - RENEWAL.zip
      .endSize; offset >= 0; offset -= 1) {
    if (state.bytes
      .readUInt32LE(offset,)
      === RENEWAL.zip
        .endSignature) {
      state.end = offset;
      break;
    }
  }
  if (state.end < 0) throw new Error('the log archive holds no zip central directory',);
  state.central = state.bytes
    .readUInt32LE(state.end
      + RENEWAL.zip
        .endCentralOffsetOffset,);
  /* oxlint-disable eslint/no-await-in-loop -- one zip entry is inflated at a time to keep memory bounded. */
  for (let entry = 0; entry
    < state.bytes
      .readUInt16LE(state.end
        + RENEWAL.zip
          .endEntryCountOffset,); entry += 1) {
    if (state.bytes
      .readUInt32LE(state.central,)
      !== RENEWAL.zip
        .centralSignature) throw new Error(`the log archive entry ${String(entry,)} has no central header`,);
    state.nameLength = state.bytes
      .readUInt16LE(state.central
        + RENEWAL.zip
          .nameLengthOffset,);
    state.extraLength = state.bytes
      .readUInt16LE(state.central
        + RENEWAL.zip
          .extraLengthOffset,);
    state.commentLength = state.bytes
      .readUInt16LE(state.central
        + RENEWAL.zip
          .commentLengthOffset,);
    state.compressedSize = state.bytes
      .readUInt32LE(state.central
        + RENEWAL.zip
          .compressedSizeOffset,);
    state.localOffset = state.bytes
      .readUInt32LE(state.central
        + RENEWAL.zip
          .localOffset,);
    state.method = state.bytes
      .readUInt16LE(state.central
        + RENEWAL.zip
          .methodOffset,);
    state.name = state.bytes
      .subarray(
      state.central
        + RENEWAL.zip
          .headerSize,
      state.central
        + RENEWAL.zip
          .headerSize
        + state.nameLength,
      )
      .toString('utf8',);
    state.central += RENEWAL.zip
      .headerSize
      + state.nameLength
      + state.extraLength
      + state.commentLength;
    if (state.name
      .includes('/',)
      || (!state.name
        .endsWith('.txt',))) continue;
    state.start = state.localOffset
      + RENEWAL.zip
        .localHeaderSize
      + state.bytes
        .readUInt16LE(state.localOffset
          + RENEWAL.zip
            .localNameLengthOffset,)
      + state.bytes
        .readUInt16LE(state.localOffset
          + RENEWAL.zip
            .localExtraLengthOffset,);
    if (state.method
      === RENEWAL.zip
        .stored) {
      state.text = state.bytes
        .subarray(
        state.start,
        state.start + state.compressedSize,
        )
        .toString('utf8',);
    }
    else if (state.method
      === RENEWAL.zip
        .deflated) {
      /**
       The entry's inflated bytes.
       */
      const inflated = await runInflate(state.bytes
        .subarray(
        state.start,
        state.start + state.compressedSize,
        ),);
      state.text = inflated.toString('utf8',);
    }
    else throw new Error(`the log archive uses unknown zip compression method ${String(state.method,)}`,);
    state.parts
      .push(state.text
        .startsWith('\uFEFF',) ? state.text
          .slice(1,) : state.text,);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return state.parts
    .join('\n',);
}
