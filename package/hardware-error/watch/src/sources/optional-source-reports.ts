// What the inventory says about a source whose reader is a command the unit may name, unset by default
// because each is root-only or beyond the watcher's own fixed reads: the answer when nothing was named, and the answer a command that answered, one
// that failed, and one the unit never gave take.
//
// The three states here are the whole point of the split: "not given" is a source nothing was given for, a
// command that answered makes its source read whatever an account's own privileges would allow, and a command
// that failed is named with what it said.

import {
  NOT_FOUND,
  type Found,
} from '../found.ts';
import type {
  OptionalRead,
  OptionalReads,
  SourceReport,
} from '../types.ts';

/**
 Nothing was named: what a reader that runs none of the optional commands (the since-boot answer, on a boot
 the watcher left no state for) has to say about them.
 */
export const NO_OPTIONAL_READS: OptionalReads = {
  'kernel-buffer': NOT_FOUND,
  'drive-error-log': NOT_FOUND,
  'zfs-pool-errors': NOT_FOUND,
};

/**
 Says what one optional source's report is, from what the start's run of its command gave.
 
 @param read - what the command gave, or the absence when the unit named none
 
 @param whenNotGiven - what to say when the unit named no command for this source
 
 @param whenAnswered - what to say when the command answered
 
 @returns the state the source is in, and the sentence the inventory holds

 @example
 ```ts
 optionalReport({ read: undefined, whenNotGiven: 'set the variable', whenAnswered: 'read', },);
 ```
 */
export function optionalReport({
  read,
  whenNotGiven,
  whenAnswered,
}: Readonly<{
  read: Found<OptionalRead>;
  whenNotGiven: string;
  whenAnswered: string;
}>): Readonly<{
  state: SourceReport['state'];
  detail: string;
}> {
  if (!read.found) {
    return {
      state: 'not-given',
      detail: whenNotGiven,
    };
  }
  /**
   What the command gave.
   */
  const gave = read.value;
  if (!gave.answered) {
    return {
      state: 'failed',
      detail: `the command the unit named did not answer: ${gave.why}`,
    };
  }
  return {
    state: 'read',
    detail: whenAnswered,
  };
}

/**
 Says what a start that was given no command for the kernel's buffer can say about it.
 
 @param restrict - the value of `dmesg_restrict`, or the absence when it could not be read
 
 @returns the sentence the inventory holds

 @example
 ```ts
 bufferNotGiven({ found: true, value: 1 },);
 ```
 */
export function bufferNotGiven(restrict: Found<number>,): string {
  if (restrict.found && (restrict.value === 0)) {
    return 'dmesg_restrict is 0, so a dmesg this account ran would read the buffer, and the watcher reads it only through a command the unit names: set HARDWARE_ERROR_WATCH_KERNEL_BUFFER_COMMAND to one';
  }
  if (restrict.found) {
    return `dmesg_restrict is ${String(restrict.value,)} on this machine, so an account gets "read kernel buffer failed: Operation not permitted"; set HARDWARE_ERROR_WATCH_KERNEL_BUFFER_COMMAND in the unit to a command that can read the buffer`;
  }
  return 'dmesg_restrict could not be read, so this start cannot say whether a dmesg this account ran would work; set HARDWARE_ERROR_WATCH_KERNEL_BUFFER_COMMAND in the unit to a command that can read the buffer';
}
