/**
 What the app logged and asked of the clicked folder between a click and its sound, so that a slow click can be
 told apart from a fast one after the guest is gone.

 This file imports only Node's own modules: the guest of the imitated storage run gets this folder alone.

 @packageDocumentation
 */

import { readFile, } from 'node:fs/promises';

/**
 Folder of the made library that holds the tracks a click plays.
 */
const CLICKED_FOLDER = '00 first';

/**
 Time kept before the click and after the sound.
 */
const MARGIN_MS = 300;

/**
 Most lines kept of each log: the first and the last half of them when there are more.
 */
const LINES_KEPT = 120;

/**
 Words of the lines the background measuring writes once for every track, which would push everything else out.
 */
const EVERY_TRACK: readonly string[] = [
  'measured; upsert queued',
  'skip:',
  '"reason":"position"',
];

/**
 Characters of the time at the start of a line of the app's log, as in `2026-12-24T06:00:00.000000Z`.
 */
const STAMP_LENGTH = 27;

/**
 Characters of the time of day at the start of an `strace -tt` line after the thread's id.
 */
const DAY_LENGTH = 'YYYY-MM-DD'.length;

/**
 Keeps the first and the last lines of a long list.

 @param lines - everything found

 @returns at most the kept number of lines, with a line that says how many are left out
 */
function ends(lines: readonly string[],): string[] {
  if (lines.length <= LINES_KEPT)
    return [...lines,];
  return [
    ...lines.slice(
      0,
      LINES_KEPT / 2,
    ),
    `${String(lines.length - LINES_KEPT,)} lines left out`,
    ...lines.slice(-(LINES_KEPT / 2),),
  ];
}

/**
 Gives the lines of the app's log and of its trace that fall between a click and its sound.

 @param log - the app's log without color codes

 @param trace - the whole `strace -tt` log of the start

 @param from - when the click was given

 @param heardMs - time until sound, or -1

 @param path - words a kept trace line holds

 @returns the lines of both, each with the milliseconds since the click in front

 @example
 ```ts
 clickTimeline({ log: [], trace: '', from: Date.now(), heardMs: 100, path: '00 first', },);
 ```
 */
function clickTimeline(
  {
    log,
    trace,
    from,
    heardMs,
    path,
  }: {
    readonly log: readonly string[];
    readonly trace: string;
    readonly from: number;
    readonly heardMs: number;
    readonly path: string;
  },
): {
  readonly app: string[];
  readonly calls: string[];
} {
  /**
   End of the stretch looked at.
   */
  const to = from + Math.max(
    heardMs,
    0,
  )
    + MARGIN_MS;
  /**
   Start of the stretch looked at.
   */
  const since = from - MARGIN_MS;
  /**
   The day the trace's times belong to.
   */
  const day = new Date(from,).toISOString()
    .slice(
    0,
    DAY_LENGTH,
    );
  return {
    app: ends(log.flatMap(function inside(line,): string[] {
      /**
       When the app wrote the line.
       */
      const at = Date.parse(line.slice(
        0,
        STAMP_LENGTH,
      ),);
      if (!((at >= since) && (at <= to)))
        return [];
      if (EVERY_TRACK.some(function holds(words,): boolean {
        return line.includes(words,);
      },))
        return [];
      return [`+${String(at - from,)} ${line.slice(STAMP_LENGTH,)}`,];
    },),),
    calls: ends(trace.split('\n',)
      .flatMap(function inside(line,): string[] {
        if (!line.includes(path,))
          return [];
        /**
         The line's words: the thread, the time of day, and the call.
         */
        const [
          thread = '',
          time = '',
          ...call
        ] = line.split(' ',)
          .filter(function word(part,): boolean {
            return part !== '';
          },);
        /**
         When the call began.
         */
        const at = Date.parse(`${day}T${time}Z`,);
        if (!((at >= since) && (at <= to)))
          return [];
        return [`+${String(at - from,)} ${thread} ${call.join(' ',)}`,];
      },),),
  };
}

/**
 Reads a start's trace and gives the timeline of one click in it.

 @param app - the app of that start

 @param tracePath - where its trace lies

 @param click - when the click was given and when sound came

 @returns the timeline of the clicked folder

 @example
 ```ts
 await timelineOfClick({ app: first.app, tracePath: first.trace, click, },);
 ```
 */
export async function timelineOfClick(
  {
    app,
    tracePath,
    click,
  }: {
    readonly app: { readonly log: () => string[] };
    readonly tracePath: string;
    readonly click: {
      readonly from: number;
      readonly heardMs: number;
    };
  },
): Promise<ReturnType<typeof clickTimeline>> {
  return clickTimeline({
    log: app.log(),
    trace: await readFile(
      tracePath,
      'utf8',
    ),
    from: click.from,
    heardMs: click.heardMs,
    path: CLICKED_FOLDER,
  },);
}
