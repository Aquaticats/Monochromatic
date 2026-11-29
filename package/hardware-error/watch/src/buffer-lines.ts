// One line of the kernel's ring buffer, as the command the unit names prints it: the kernel's own stamp, and
// the text after it.
//
// The stamp is what makes a buffer line and a journal record of the same kernel record one line: journald
// copies the same number off the record's `/dev/kmsg` header into `_SOURCE_MONOTONIC_TIMESTAMP`, and the
// kernel prints it as the `[ seconds.microseconds ]` prefix of the text it hands the buffer's readers. So a
// line is the same line when its text after that stamp is equal and the two stamps name one instant, which
// `findingKey` decides; two lines of one text at two instants stay two lines.

import { KERNEL_BUFFER_STAMP, } from './classify-patterns.ts';
import {
  DECIMAL_RADIX,
  MICROSECONDS_PER_SECOND,
} from './constants.ts';
import {
  found,
  NOT_FOUND,
  type Found,
} from './found.ts';

/**
 One line of the ring buffer, split into the kernel's stamp and the text it stamped.
 */
export type BufferLine = {
  /**
   The kernel's own stamp of the record, in microseconds since boot.
   */
  readonly sinceBootUsec: number;
  /**
   The line's text without the stamp, which is what the journal's record of the same line holds as its message.
   */
  readonly text: string;
};

/**
 Reads the kernel's own stamp off one line of the ring buffer.
 
 @param line - one line as the command the unit names printed it
 
 @returns the stamp and the text after it, or the absence when the line carries no stamp

 @example
 ```ts
 readBufferLine('[ 2550.381148] clocksource: x',).value.sinceBootUsec; // 2550381148
 ```
 */
export function readBufferLine(line: string,): Found<BufferLine> {
  /**
   The stamp at the line's start, and the text after it.
   */
  const match = KERNEL_BUFFER_STAMP.exec(line,);
  if (match === null) return NOT_FOUND;
  /**
   The stamp's whole text, its seconds, and its microseconds.
   */
  const [stamp, seconds, microsecondsField,] = match;
  if (stamp === undefined) return NOT_FOUND;
  if (seconds === undefined) return NOT_FOUND;
  if (microsecondsField === undefined) return NOT_FOUND;
  /**
   The seconds the stamp's whole part holds.
   */
  const whole = Number.parseInt(
    seconds,
    DECIMAL_RADIX,
  );
  /**
   The microseconds the stamp's fractional part holds.
   */
  const part = Number.parseInt(
    microsecondsField,
    DECIMAL_RADIX,
  );
  /**
   Whether both halves are whole counts, which a stamp of digits always is.
   */
  const isCount = Number.isSafeInteger(whole,) && Number.isSafeInteger(part,);
  if (!isCount) return NOT_FOUND;
  return found({
    sinceBootUsec: (whole * MICROSECONDS_PER_SECOND) + part,
    text: line.slice(
      stamp.length,
    ),
  },);
}
