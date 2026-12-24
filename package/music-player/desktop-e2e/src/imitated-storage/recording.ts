/**
 The recording of what the sound output received during one start of the app, and what it says.

 @packageDocumentation
 */

import { spawn, } from 'node:child_process';

/**
 Samples the recording takes in one second.
 */
const FRAMES_PER_SECOND = 48_000;

/**
 Bytes of one two-channel 16-bit frame.
 */
const FRAME_BYTES = 4;

/**
 Stretch of sound judged as one: sounding or silent.
 */
const BLOCK_MS = 10;

/**
 Loudest sample that still counts as silence.
 */
const SILENCE_PEAK = 50;

/**
 Milliseconds in a second.
 */
const MS_PER_SECOND = 1_000;

/**
 Bytes of one sample of one channel.
 */
const SAMPLE_BYTES = 2;

/**
 One recorded block: when it was recorded and whether it sounded.
 */
type Block = {
  readonly at: number;
  readonly sounds: boolean;
};

/**
 A silence: when it began and how long it lasted, both in milliseconds.
 */
export type Silence = readonly [
  start: number,
  length: number
];

/**
 A running recording.
 */
export type Recording = {
  /**
   When sound was first recorded after a moment, or 0.
   */
  readonly soundSince: (moment: number,) => number;
  /**
   Silences between sounding blocks after a moment, as [start, length] in milliseconds of the wall clock.
   */
  readonly gaps: (
    from: number,
    to: number,
  ) => Silence[];
  /**
   How many blocks were recorded between two moments, and how many of them sounded: tells a silent output from a
   recording that received nothing.
   */
  readonly recorded: (
    from: number,
    to: number,
  ) => {
    blocks: number;
    sounding: number
  };
  readonly stop: () => void;
};

/**
 Finds the silences that follow sound in a stretch.

 @param blocks - recorded blocks, oldest first

 @param from - start of the stretch

 @param to - end of the stretch

 @returns the silences, oldest first
 */
function silencesIn(
  {
    blocks,
    from,
    to,
  }: {
    readonly blocks: readonly Block[];
    readonly from: number;
    readonly to: number
  },
): Silence[] {
  /**
   Silences found.
   */
  const found: Silence[] = [];
  /**
   Blocks of the running silence, and whether sound was heard yet.
   */
  const silence = {
    silent: 0,
    start: 0,
    heard: false,
  };
  for (const block of blocks) {
    if ((block.at < from) || (block.at > to))
      continue;
    if (block.sounds) {
      if (silence.silent > 0)
        found.push([
          silence.start,
          silence.silent * BLOCK_MS,
        ],);
      silence.silent = 0;
      silence.heard = true;
    }
    else if (silence.heard) {
      if (silence.silent === 0)
        silence.start = block.at;
      silence.silent += 1;
    }
  }
  if (silence.silent > 0)
    found.push([
      silence.start,
      silence.silent * BLOCK_MS,
    ],);
  return found;
}

/**
 Starts recording the null sink's monitor.

 @returns the running recording

 @example
 ```ts
 const recording = startRecording();
 ```
 */
export function startRecording(): Recording {
  /**
   Each recorded block.
   */
  const blocks: Block[] = [];
  /**
   Bytes not yet judged.
   */
  const pending = { held: Buffer.alloc(0,), };
  /**
   Recorder of the null sink's monitor.
   */
  const recorder = spawn(
    'parec',
    [
      '-d',
      'mpsink.monitor',
      '--raw',
      '--format=s16le',
      `--rate=${String(FRAMES_PER_SECOND,)}`,
      '--channels=2',
      '--latency-msec=20',
    ],
    { stdio: [
      'ignore',
      'pipe',
      'inherit',
    ], },
  );
  /**
   Bytes of one judged block.
   */
  const blockBytes = (FRAMES_PER_SECOND * FRAME_BYTES
    * BLOCK_MS) / MS_PER_SECOND;
  recorder.stdout
    .on(
    'data',
    function judge(chunk: Buffer,): void {
    /**
     When this chunk arrived, from which each of its blocks is dated backwards.
     */
      const arrived = Date.now();
      pending.held = Buffer.concat([
        pending.held,
        chunk,
      ],);
      while (pending.held
        .length
        >= blockBytes) {
      /**
       The block's samples.
       */
        const block = pending.held
          .subarray(
          0,
          blockBytes,
          );
      /**
       Whether any sample of the block is loud.
       */
        const sounds = block.some(function loud(
          _byte,
          at,
        ): boolean {
          return ((at % SAMPLE_BYTES) === 0) && (Math.abs(block.readInt16LE(at,),) > SILENCE_PEAK);
        },);
        pending.held = pending.held
          .subarray(blockBytes,);
        blocks.push({
          at: arrived - ((pending.held
            .length
            / blockBytes) * BLOCK_MS),
          sounds,
        },);
      }
    },
    );
  return {
    recorded: function recorded(
      from,
      to,
    ): {
      blocks: number;
      sounding: number
    } {
      /**
       Blocks of the stretch.
       */
      const within = blocks.filter(function inside(block,): boolean {
        return (block.at >= from) && (block.at <= to);
      },);
      return {
        blocks: within.length,
        sounding: within.filter(function loud(block,): boolean {
          return block.sounds;
        },)
          .length,
      };
    },
    soundSince: function soundSince(moment,): number {
      return blocks.find(function sounding(block,): boolean {
        return block.sounds && (block.at >= moment);
      },)
        ?.at
        ?? 0;
    },
    gaps: function gaps(
      from,
      to,
    ): Silence[] {
      return silencesIn({
        blocks,
        from,
        to,
      },);
    },
    stop: function stop(): void {
      recorder.kill('SIGKILL',);
    },
  };
}
