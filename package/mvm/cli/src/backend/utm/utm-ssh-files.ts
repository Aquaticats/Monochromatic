/**
 File transfer to and from a Linux guest on the Mac: bytes cross SSH as base64
 text, so binary content arrives unchanged in both directions.

 @module
 */

import {
  shellQuote,
} from '@monochromatic-dev/shell-argument-core/ts/shell-quote.ts';
import {
  guestSshArgs,
} from './utm-ssh-keys.ts';
import { runGuestSsh, } from './utm-ssh.ts';

//region Files

/**
 Pushes bytes into a guest file through SSH, base64 encoded so the stream stays
 text and binary content arrives unchanged.

 @param alias - SSH alias of the Mac

 @param address - guest address

 @param keyPath - machine's private key

 @param guestPath - file to write in the guest

 @param content - bytes to write

 @returns the guest path

 @throws Error when the guest's command ended nonzero

 @example
 ```ts
 await utmPushFile({ alias: 'm1', address, content: Buffer.from('x'), guestPath: '/tmp/x', keyPath });
 ```
 */
export async function utmPushFile({
  address,
  alias,
  content,
  guestPath,
  keyPath,
}: {
  readonly alias: string;
  readonly address: string;
  readonly content: Buffer;
  readonly guestPath: string;
  readonly keyPath: string;
},): Promise<string> {
  /**
   Base64 text of the content.
   */
  const encoded = content.toString('base64',);
  /**
   Answer of the guest command.
   */
  const result = await runGuestSsh({
    args: guestSshArgs({
      address,
      alias,
      command: `sh -c ${shellQuote(`base64 -d > ${shellQuote(guestPath,)}`,)}`,
      keyPath,
    },),
    input: encoded,
  },);
  if (result.exitCode !== 0) {
    throw new Error(`pushing ${guestPath} into the guest failed with status ${String(result.exitCode,)}: ${result.stderr
      .trim()}`,);
  }
  return guestPath;
}

/**
 Pulls a guest file out through SSH, base64 decoded so binary content arrives
 unchanged.

 @param alias - SSH alias of the Mac

 @param address - guest address

 @param keyPath - machine's private key

 @param guestPath - file to read in the guest

 @param asRoot - whether the guest reads the file through sudo, for a file only root can read

 @returns its bytes

 @throws Error when the guest's command ended nonzero

 @example
 ```ts
 const bytes = await utmPullFile({ alias: 'm1', address, guestPath: '/tmp/x', keyPath });
 ```
 */
export async function utmPullFile({
  address,
  alias,
  asRoot = false,
  guestPath,
  keyPath,
}: {
  readonly alias: string;
  readonly address: string;
  readonly asRoot?: boolean;
  readonly guestPath: string;
  readonly keyPath: string;
},): Promise<Buffer> {
  /**
   Answer of the guest command.
   */
  const result = await runGuestSsh({
    args: guestSshArgs({
      address,
      alias,
      command: asRoot
        ? `sudo --non-interactive -- base64 ${shellQuote(guestPath,)}`
        : `sh -c ${shellQuote(`base64 < ${shellQuote(guestPath,)}`,)}`,
      keyPath,
    },),
  },);
  if (result.exitCode !== 0) {
    throw new Error(`pulling ${guestPath} out of the guest failed with status ${String(result.exitCode,)}: ${result.stderr
      .trim()}`,);
  }
  /**
   Base64 text with the line breaks `base64` wraps its output at removed.
   */
  const base64Text = result.stdout
    .split('\n',)
    .map(function trimLine(line,) {
      return line.trim();
    },)
    .join('');
  return Buffer.from(
    base64Text,
    'base64',
  );
}

//endregion Files
