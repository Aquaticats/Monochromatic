/**
 Refusal for rule maintenance run with root's home instead of the sudo caller's.

 @module
 */

import { CliUsageError, } from './errors.ts';

/**
 Refuses to derive the covered directories from a home that is not the sudo caller's.

 A direct `sudo wg-quicker opensnitch-rules ...` carries no caller context,
 so `HOME` is root's and the rules would silently cover `/root/.local/share/...` instead of the user's directories.
 Running `wg-quicker opensnitch-rules ...` as the user avoids that,
 because the self-elevation carries the caller's home across `sudo`.

 @param home - Home directory the defaults come from.

 @param homeOwnerUid - Owner of that directory.

 @param effectiveUid - Effective UID of this process.

 @param sudoUid - `SUDO_UID` when sudo started this process.

 @param explicitHomes - Whether the data, Cargo and rustup homes were all given on the command line.

 @throws {@link CliUsageError} when root runs on behalf of a sudo caller whose home this is not.

 @example
 ```ts
 assertHomeBelongsToCaller({ home: '/root', homeOwnerUid: 0, effectiveUid: 0, sudoUid: '1000', explicitHomes: false });
 ```
 */
export function assertHomeBelongsToCaller(
  {
    home,
    homeOwnerUid,
    effectiveUid,
    sudoUid,
    explicitHomes,
  }: {
    readonly home: string;
    readonly homeOwnerUid: number;
    readonly effectiveUid: number;
    readonly sudoUid?: string;
    readonly explicitHomes: boolean;
  },
): void {
  if ((effectiveUid !== 0) || explicitHomes
    || (sudoUid === undefined))
    return;
  if (Number(sudoUid,) === homeOwnerUid)
    return;
  throw new CliUsageError(
    `HOME is ${home}, owned by uid ${String(homeOwnerUid,)}, but sudo was started by uid ${sudoUid}. `
      + 'Run `wg-quicker opensnitch-rules ...` as that user so it carries the caller home across sudo, '
      + 'or pass --data-home, --cargo-home and --rustup-home.',
  );
}
