/**
 The claim holder type and the lines a pass prints about a claim on a held file.

 `a-claim-on-a-held-file.ts` re-exports these at the path callers knew.

 @module
 */

/**
 The process that holds a claim: its number, and the tick the kernel started it at, which tells it from a later process the kernel
 gave the same number.
 */
export type ClaimHolder = {
  /**
   The process number.
   */
  readonly pid: number;

  /**
   The tick the kernel started that process at.
   */
  readonly started: number;
};

//region The lines a pass prints

/**
 Reads the line a pass prints when it takes again a claim whose holder has gone.

 @param file - the held file's name

 @param holder - the process the claim named before this pass took it

 @returns the line

 @example
 ```ts
 const line = claimTakenOverLineOf({ file: '98-a-round', holder: { pid: 12, started: 4_473 } },);
 ```
 */
export function claimTakenOverLineOf({
  file,
  holder,
}: {
  readonly file: string;
  readonly holder: ClaimHolder;
},): string {
  return `the claim on the held file ${file} named the process ${String(holder.pid,)}, which is gone, so this pass took it again`;
}

/**
 Reads the line a pass prints for a held file another pass is starting now.

 @param file - the held file's name

 @param holder - the process the claim names

 @returns the line

 @example
 ```ts
 const line = claimStillHeldLineOf({ file: '98-a-round', holder: { pid: 12, started: 4_473 } },);
 ```
 */
export function claimStillHeldLineOf({
  file,
  holder,
}: {
  readonly file: string;
  readonly holder: ClaimHolder;
},): string {
  return `the held file ${file} is claimed by the process ${String(holder.pid,)}, which is still running, so nothing is started for it this pass`;
}

/**
 Reads the line a pass prints for a held file whose claim names a process this pass could not look at.

 @param file - the held file's name

 @param holder - the process the claim names

 @param why - what the reading of that process answered

 @returns the line

 @example
 ```ts
 const line = claimHolderUnreadableLineOf({ file: '98-a-round', holder: { pid: 12, started: 4_473 }, why: 'EACCES' },);
 ```
 */
export function claimHolderUnreadableLineOf({
  file,
  holder,
  why,
}: {
  readonly file: string;
  readonly holder: ClaimHolder;
  readonly why: string;
},): string {
  return `the held file ${file} is claimed by the process ${String(holder.pid,)}, whose record could not be read (${why}), so nothing is started for it this pass: a claim whose holder cannot be checked is not one this pass may take`;
}

/**
 Reads the line a pass prints for a claim it could not read.

 @param file - the held file's name

 @param path - the claim's file

 @param why - why the file is no claim

 @returns the line

 @example
 ```ts
 const line = claimUnreadableLineOf({ file: '98-a-round', path: '/w/.98-a-round.claim', why: 'its content names no process number and start tick' },);
 ```
 */
export function claimUnreadableLineOf({
  file,
  path,
  why,
}: {
  readonly file: string;
  readonly path: string;
  readonly why: string;
},): string {
  return `the claim on the held file ${file} (${path}) could not be read (${why}), so nothing is started for it: a claim this pass cannot read is not one it may take`;
}

//endregion The lines a pass prints
