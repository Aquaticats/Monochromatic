/**
 Passes a program's output on as it arrives, without the lines so long that they hold a job's log up.

 Imports nothing, because the jobs run it with the runner's own Node.

 @module
 */

/**
 What marks a line cut at the limit its writer was given.
 */
const CUT_MARK = ' [the rest of this line is not printed]';

/**
 A writer that passes text on as it arrives and cuts every line longer than the limit, whichever pieces the line comes in.

 @param limit - the characters of one line that are passed on

 @param write - where the text goes

 @returns the writer of one stream's pieces

 @example
 ```ts
 const print = boundedLinesWriter({ limit: 10, write: process.stdout.write.bind(process.stdout) });
 ```
 */
export function boundedLinesWriter({
  limit,
  write,
}: {
  readonly limit: number;
  readonly write: (text: string,) => void;
},): (piece: string,) => void {
  /**
   How many characters of the line being printed have arrived.
   */
  const line = { length: 0, };
  return function writeBounded(piece: string,): void {
    write(piece.split('\n',)
      .map(function bounded(
        segment: string,
        at: number,
      ): string {
        // Every segment after the first begins a line.
        if (at > 0) line.length = 0;
        /**
         How much of this segment the line still has room for.
         */
        const room = Math.max(
          0,
          limit - line.length,
        );
        /**
         Whether this segment is the one that takes the line past the limit.
         */
        const crosses = (line.length <= limit) && ((line.length + segment.length) > limit);
        line.length += segment.length;
        return `${segment.slice(
          0,
          room,
        )}${crosses ? CUT_MARK : ''}`;
      },)
      .join('\n',),);
  };
}
