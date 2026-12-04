/**
 The bounded tail read the pi cost-dismissal seed makes of the shared shadow log.

 Kept apart from the extension so the window, its measurement and the read that
 honours it stand in one place,
 and so the writer module stays under the file's line limit.

 @module
 */

import { open, } from 'node:fs/promises';

/**
 Bytes of the shadow log's tail the seen set is seeded from.

 Holds the window the Claude Code handler of the same log keeps: that handler's
 `SEEN_LOG_LINES` is 512 records
 (`package/claude-code-plugin/source/src/handler/cost-dismissal/shadow-record.ts`),
 and the largest record measured in the log the incident of 2026-12-02 was
 measured against is 917 bytes, so its 512 records need 469,504 bytes. This
 bound is the next 512 KiB, which holds 512 records of up to 1,024 bytes each.

 Measured on 2026-12-04 by a line-by-line pass over that log's 1,597,436
 records, which found 199.6 bytes on average, 917 at the largest and 135 at the
 smallest
 (`~/.local/state/monochromatic/cost-dismissal/shadow.jsonl.set-aside-2026-12-02T22-00-because-its-whole-read-took-846-mib-per-hook`).

 The two packages share no import, so
 `package/pi-plugin/cost-dismissal/src/index.unit.test.ts` reads that
 declaration from the Claude Code handler's source and fails when this bound no
 longer holds the records that window keeps.
 */
const SEEN_LOG_BYTES = 524_288;

/**
 One window of shadow records at the log's tail.
 */
type ShadowLogTail = {
  /**
   Records inside the window, oldest first, without blank lines and with a
   partial leading record dropped.
   */
  readonly lines: readonly string[];

  /**
   Bytes the read touched, never more than {@link SEEN_LOG_BYTES}.
   */
  readonly bytesRead: number;
};

/**
 Reads the last {@link SEEN_LOG_BYTES} bytes of the shadow log.

 A partial leading record is dropped when the window does not start at the
 file's first byte, the same shape
 `package/claude-code-plugin/source/src/handler/cost-dismissal/transcript-read.ts`
 uses for a transcript tail.

 @param logPath - Shadow log to read

 @returns the window's records and the count of bytes read

 @example
 ```ts
 await readShadowLogTail({ logPath: '/state/shadow.jsonl' });
 ```
 */
async function readShadowLogTail(
  {
    logPath,
  }: {
    readonly logPath: string;
  },
): Promise<ShadowLogTail> {
  /**
   Open handle of the log, closed by scope exit even when reading throws.
   */
  await using handle = await open(
    logPath,
    'r',
  );
  /**
   Byte size of the log, used to read only its tail.
   */
  const { size, } = await handle.stat();
  /**
   Offset of the window's first byte, clamped so a short log reads whole.
   */
  const start = Math.max(
    0,
    size - SEEN_LOG_BYTES,
  );
  /**
   Buffer holding the window, never larger than the bound.
   */
  const buffer = Buffer.alloc(size - start,);
  /**
   Bytes this read touched.
   */
  const { bytesRead, } = await handle.read(
    buffer,
    0,
    buffer.length,
    start,
  );
  /**
   Window text, decoded through the bytes the read answered.
   */
  const text = buffer.toString(
    'utf8',
    0,
    bytesRead,
  );
  /**
   Window records before a partial leading one is dropped.
   */
  const splitLines = text.split('\n',);
  /**
   Window records, oldest first.
   */
  const lines = (start === 0)
    ? splitLines
    : splitLines.slice(1,);
  return {
    lines: lines.filter(function isNonEmpty(line,) {
      return line !== '';
    },),
    bytesRead,
  };
}

export type { ShadowLogTail, };

export {
  readShadowLogTail,
  SEEN_LOG_BYTES,
};
