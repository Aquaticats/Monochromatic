// The frame-pattern analysis behind the IDE's cadence check (inspect-cadence.ts), in one place.
// What: the hash of one recorded BMP frame, the frame slots that an input stream covers, the count of frames that
// changed against the frame before them, the runs of identical frames, and the text the check prints.
// Why: a recorder photographs the window at a steady 60 Hz whether or not the application drew, so a frame identical
// to its predecessor during a drag or a scroll means the picture did not move for that tick. The check needs that
// count and those runs to tell a smooth pipeline from a stalling one, and they are pure functions of the hashes, so
// they are tested here (cadence.test.ts) and the compositor-driving script stays thin. The functions are linear passes
// over their input.

import { createHash } from 'node:crypto';

/**
 The ASCII_B value used by this script.
 */
const ASCII_B = 0x42;
/**
 The ASCII_M value used by this script.
 */
const ASCII_M = 0x4D;
/**
 The MILLISECONDS_PER_SECOND value used by this script.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 Frame rate of the recorder command (`record DIR 60 bmp`); the slot of a moment is its time times this rate.
 */
export const recordFps = 60;

/**
 Size in bytes of the BMP file header, which holds the offset of the pixel data at byte 10.
 */
export const bmpFileHeaderBytes = 14;

/**
 What a caller sees when a recorded file is not a BMP.
 */
export class FrameFormatError extends Error {
  /**
   The name property.
   */
  override name = 'FrameFormatError';
}

/**
 Hash of the pixels of one BMP frame, in hexadecimal.
 
 The header is left out so that the hash follows the picture alone; two frames with the same pixels hash alike.
 
 
 @returns the SHA-1 digest of the pixel data that follows the header
 
 @throws when the bytes do not start with the BMP signature or the pixel offset lies outside them
 
 @param bytes - the whole BMP file as the recorder wrote it
 
 @internal
 */
export function frameHash(bytes: Uint8Array): string {
  if ((bytes.length < bmpFileHeaderBytes) || (bytes[0] !== ASCII_B)
    || (bytes[1] !== ASCII_M)) {
    throw new FrameFormatError('A recorded frame must start with the BMP signature BM and hold a 14 byte file header');
  }
  /**
   The offset value.
   */
  const offset = new DataView(
    bytes.buffer,
    bytes.byteOffset,
    bytes.byteLength
  ).getUint32(
    10,
    true
  );
  if ((offset < bmpFileHeaderBytes) || (offset > bytes.length)) {
    throw new FrameFormatError(`The BMP pixel data offset ${  String(offset)
       } lies outside the ${
       String(bytes.length)
       } bytes of the frame`);
  }
  return createHash('sha1')
    .update(bytes.subarray(offset))
    .digest('hex');
}

/**
 The first and last frame slot of an input stream, counted from the first recorded frame.
 */
export type InputWindow = {
  readonly firstSlot: number;
  readonly lastSlot: number
};

/**
 Frame slots that an input stream covers.
 
 
 
 @returns the slot of the first and of the last moment, at the recorder rate
 
 @param offsetMs - milliseconds from the recording start to the moment the input command was sent
 
 @param inputMs - milliseconds the input command took to answer
 
 @internal
 */
export function inputWindow({
  offsetMs,
  inputMs
}: {
  readonly offsetMs: number;
  readonly inputMs: number
}): InputWindow {
  return {
    firstSlot: Math.round((offsetMs * recordFps) / MILLISECONDS_PER_SECOND),
    lastSlot: Math.round(((offsetMs + inputMs) * recordFps) / MILLISECONDS_PER_SECOND),
  };
}

/**
 Frames in a row that each equal the frame before them; `start` is the slot of the first of them.
 */
export type IdenticalRun = {
  readonly start: number;
  readonly length: number
};

/**
 What the frames of an input stream did against the frame before each.
 */
export type Cadence = {
  /**
   Every recorded frame, inside the window or not.
   */
  readonly total: number;
  readonly firstSlot: number;
  readonly lastSlot: number;
  /**
   Frames inside the window that differ from the frame before them.
   */
  readonly changed: number;
  /**
   Frames inside the window that equal the frame before them.
   */
  readonly identical: number;
  readonly longestIdenticalRun: number;
  /**
   Every run of identical frames inside the window, in order, with the slot of its first frame.
   */
  readonly identicalRuns: readonly IdenticalRun[];
  /**
   One character per recorded frame: X when it differs from the frame before it (the first always does), . when not.
   */
  readonly pattern: string;
};

/**
 Compare each frame of the window against the frame before it.
 
 
 
 @returns the counts, the runs of identical frames, and the pattern of the whole recording
 
 @param hashes - one hash per recorded frame in recording order
 
 @param window - the slots to judge; frames outside it (the quiet time around the input) are not counted
 
 @internal
 */
export function analyzeCadence({
  hashes,
  window
}: {
  readonly hashes: readonly string[];
  readonly window: InputWindow
}): Cadence {
  /**
   The measured values.
   */
  const measured = (function scanCadence(): Pick<Cadence, 'changed' | 'identical' | 'longestIdenticalRun' | 'identicalRuns'> {
  /**
   The changed value.
   */
    let changed = 0;
  /**
   The identical value.
   */
    let identical = 0;
  /**
   The run value.
   */
    let run = 0;
  /**
   The longest identical run value.
   */
    let longestIdenticalRun = 0;
  /**
   The identical runs value.
   */
    const identicalRuns: IdenticalRun[] = [];
  /**
   The first value.
   */
    const first = Math.max(
      window.firstSlot + 1,
      1
    );
  /**
   The last value.
   */
    const last = Math.min(
      window.lastSlot,
      hashes.length - 1
    );
    for (let slot = first; slot <= last; slot++) {
      if (hashes[slot] === hashes[slot - 1]) {
        identical++;
        run++;
        longestIdenticalRun = Math.max(
          longestIdenticalRun,
          run
        );
      } else {
        changed++;
        if (run > 0) identicalRuns.push({
          start: slot - run,
          length: run
        });
        run = 0;
      }
    }
    if (run > 0) identicalRuns.push({
      start: (last + 1) - run,
      length: run
    });
    return {
      changed,
      identical,
      longestIdenticalRun,
      identicalRuns
    };
  })();
  /**
   The pattern value.
   */
  const pattern = hashes.map(function mapHash(
    hash,
    slot
  ) { return ((slot === 0) || (hash !== hashes[slot - 1]) ? 'X' : '.'); })
    .join('');
  return {
    total: hashes.length,
    firstSlot: window.firstSlot,
    lastSlot: window.lastSlot,
    changed: measured.changed,
    identical: measured.identical,
    longestIdenticalRun: measured.longestIdenticalRun,
    identicalRuns: measured.identicalRuns,
    pattern
  };
}

/**
 The lines the check prints for one run.
 
 
 @returns the summary lines; the pattern marks the window by brackets so that the quiet frames around it stand apart
 
 @param cadence - the result of {@link analyzeCadence}
 
 @internal
 */
export function formatCadence(cadence: Cadence): readonly string[] {
  /**
   The marked value.
   */
  const marked = cadence.pattern
    .split('')
    .map(function mapMark(
      mark,
      slot
    ) { return (slot === cadence.firstSlot ? '[' : '') + mark
      + (slot === cadence.lastSlot ? ']' : ''); })
    .join('');
  return [
    `frames recorded: ${  String(cadence.total)  }, input window: slots ${  String(cadence.firstSlot)  } to ${  String(cadence.lastSlot)}`,
    `in window: ${  String(cadence.changed + cadence.identical)  } compared, ${  String(cadence.changed)  } changed, ${  String(cadence.identical)  } identical`,
    `longest identical run: ${  String(cadence.longestIdenticalRun)}`,
    `identical runs (length@first slot): [${  cadence.identicalRuns
      .map(function mapRun(run) { return `${String(run.length)  }@${  String(run.start)}`; })
      .join(', ')  }]`,
    `pattern (X changed, . identical): ${  marked}`,
  ];
}

/**
 The facts of one cadence run that the report lines carry beside the frame counts.
 */
export type CadenceReportRun = {
  readonly scenario: string;
  readonly profile: string;
  readonly size: string;
  readonly sourceFile: string;
  readonly command: string;
  readonly commandReply: string;
  readonly inputMs: number;
  readonly record: string;
  readonly recordStop: string;
  readonly artifact: string;
  readonly failureLog: string;
};

/**
 Every line one cadence check prints, after refusing an empty recording.
 
 The empty-recording guard runs before any line is produced, so a run whose recording holds no frame never
 prints a complete-looking report or a parsable CADENCE record before it fails.
 
 
 @returns the report lines in printing order: header, cadence lines, artifact path, and the CADENCE JSON record
 
 @throws when the recording holds no frame; the message names the log to read
 
 @param hashes - the frame hashes, the analyzed cadence, and the run's facts
 
 @param cadence - The cadence field of the options.
 
 @param run - The run field of the options.
 
 @internal
 */
export function formatCadenceReport({
  hashes,
  cadence,
  run
}: {
  readonly hashes: readonly string[];
  readonly cadence: Cadence;
  readonly run: CadenceReportRun
}): readonly string[] {
  if (hashes.length === 0) throw new Error(`The recording holds no frame; read ${  run.failureLog}`);
  return [
    `scenario ${  run.scenario
       }, ${
       run.profile
       } build, window ${
       run.size
       }, file ${
       run.sourceFile}`,
    `command: ${  run.command
       } -> ${
       run.commandReply
       } (${
       String(run.inputMs)
       } ms)`,
    `record: ${  run.record
       }; stop: ${
       run.recordStop}`,
    ...formatCadence(cadence),
    `artifact: ${  run.artifact}`,
    `CADENCE ${  JSON.stringify({
      scenario: run.scenario,
      profile: run.profile,
      ...cadence,
      pattern: undefined,
      command: run.command,
      inputMs: run.inputMs,
      recordStop: run.recordStop
    })}`,
  ];
}
