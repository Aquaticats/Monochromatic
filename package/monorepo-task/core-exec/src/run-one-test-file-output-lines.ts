/**
 Passes one test file's output on a whole line at a time, so files running together do not cut into each other's lines.

 @module
 */

/**
 The byte that ends a line.
 */
const LINE_FEED = 10;

/**
 Passes one stream on a whole line at a time.

 @param write - where the lines go

 @returns `take` for each piece that arrives and `finish` for a last line that has no end

 @example
 ```ts
 wholeLines({ write });
 ```
 */
export function wholeLines(write: (piece: Buffer,) => void,): {
  readonly take: (piece: Buffer,) => void;
  readonly finish: () => void;
} {
  /**
   Pieces of the line that has not ended yet.
   */
  const unended: Buffer[] = [];
  return {
    take(piece: Buffer,): void {
      /**
       Where the last whole line of this piece ends.
       */
      const end = piece.lastIndexOf(LINE_FEED,) + 1;
      if (end === 0) {
        unended.push(piece,);
        return;
      }
      write(Buffer.concat([
        ...unended,
        piece.subarray(
          0,
          end,
        ),
      ],),);
      unended.length = 0;
      if (end < piece.length) unended.push(piece.subarray(end,),);
    },
    finish(): void {
      if (unended.length === 0) return;
      write(Buffer.concat([
        ...unended,
        Buffer.from([LINE_FEED,],),
      ],),);
      unended.length = 0;
    },
  };
}
