/**
 What a read answers when nothing is at the path: absence is a value of its own, so no caller mistakes an empty file for
 a file that is not there, and no nullish union stands for either.

 The daily update reads the machine-global lock so a failed group can put it back. On a machine that never had one the
 file is not there, and that is a state the run records and restores, never a failure (`doc/planning/toolchain-always-latest.md`,
 "A machine with no machine-global toolchain").

 @module
 */

/**
 The one answer a read gives when nothing is at the path.
 */
export const FILE_NOT_THERE: unique symbol = Symbol('nothing is at this path',);

/**
 What reading a file answers: the text it holds, or that nothing is at the path.
 */
export type FileText = string | typeof FILE_NOT_THERE;
