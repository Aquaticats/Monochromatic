/**
 Identity of the file standing at the shadow log's path, compared before a trim renames over it.

 @module
 */

import { stat, } from 'node:fs/promises';

/**
 One window of the log's tail, with the offsets it was cut from and the file it
 was read from.
 */
export type KeptWindow = {
  /**
   Window text, oldest record first.
   */
  readonly text: string;

  /**
   Byte size of the log the window was cut from.
   */
  readonly size: number;

  /**
   Offset of the window's first byte, zero only when it began at the file's first byte.
   */
  readonly start: number;

  /**
   Device of the file the window was read from.
   */
  readonly device: number;

  /**
   Inode of the file the window was read from.
   */
  readonly inode: number;
};

/**
 What the path of the log holds, as a trim takes it just before its rename.
 */
export type ShadowLogIdentity = {
  /**
   Byte size of the file standing at the path.
   */
  readonly size: number;

  /**
   Device the file lives on.
   */
  readonly device: number;

  /**
   Inode number of the file.
   */
  readonly inode: number;
};

/**
 Reads the file standing at the log's path.

 The trim asks through this function so a caller can answer for the path itself,
 and so a test can report what it left there.
 */
export type ShadowLogIdentityReader = (
  options: { readonly logPath: string },
) => Promise<ShadowLogIdentity>;

/**
 Answers the size and identity of the file standing at the log's path.

 @param logPath - Path whose file to inspect

 @returns size and identity of the file at the path

 @example
 ```ts
 await readLogIdentity({ logPath: '/state/shadow.jsonl' });
 ```
 */
export async function readLogIdentity(
  {
    logPath,
  }: {
    readonly logPath: string;
  },
): Promise<ShadowLogIdentity> {
  /**
   Metadata of the file standing at the path now.
   */
  const fileStat = await stat(logPath,);
  return {
    size: fileStat.size,
    device: fileStat.dev,
    inode: fileStat.ino,
  };
}

/**
 Returns whether the path holds the file the window was read from, at the size it was read.

 Size alone is not enough: another trim of the same log replaces the file without
 appending to it, and its kept records can add up to the same byte count.

 @param window - Window a trim read, with the file it came from

 @param identityNow - What the path held just before the rename

 @returns whether the log is the one the window was read from

 @example
 ```ts
 isTheSameLog({ window, identityNow: await readLogIdentity({ logPath }), });
 ```
 */
export function isTheSameLog(
  {
    window,
    identityNow,
  }: {
    readonly window: KeptWindow;
    readonly identityNow: ShadowLogIdentity;
  },
): boolean {
  return (identityNow.size === window.size)
    && (identityNow.device === window.device)
    && (identityNow.inode === window.inode);
}
