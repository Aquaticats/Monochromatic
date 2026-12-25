/**
 Sends the reconstructed WireGuard configuration to `wg addconf` over a real anonymous
 pipe on standard input, with no temporary file and no private key on any command line.

 The pipe is created by the shell pipeline `cat | wg addconf "$1" /dev/stdin`, the
 same shape `wg-quick` uses. It is a real pipe, not the socket pair Node creates for a
 child's `stdio: 'pipe'`, so `wg` can open `/dev/stdin` by path. On Ubuntu 26.04 the
 `wg` AppArmor profile allows opening a root-owned anonymous pipe and refuses paths
 outside `/etc/wireguard`.
 */

import type { WireguardConfig, } from './config.ts';
import {
  CommandError,
  CommandSpawnError,
  PeerConfigReadError,
} from './errors.ts';
import { run, } from './runner.ts';

/**
 Exit code a POSIX shell uses for a command it could not find.
 */
const COMMAND_NOT_FOUND_EXIT_CODE = 127;

/**
 Shell command that copies standard input to a pipe and gives that pipe to `wg addconf`.
 The interface name arrives as `$1`, never inside the command text.

 It looks for `cat` first: a pipeline ends as its last command does, so without `cat` the
 shell would report success after `wg` read an empty configuration, and the tunnel would
 have no peers. That look prints nothing, which tells a missing `cat` from a missing `wg`.
 */
const PEER_CONFIG_SHELL_COMMAND = `command -v cat > /dev/null || exit ${
  String(COMMAND_NOT_FOUND_EXIT_CODE,)
}; cat | wg addconf "$1" /dev/stdin`;

/**
 Reports whether `wg` refused to open the pipe at `/dev/stdin`.

 @param stderr - Standard error of the shell, which carries what `wg` wrote.

 @returns Whether the refusal is the `fopen` permission error.

 @example
 ```ts
 saysPipeRefused({ stderr: 'fopen: Permission denied' }); // true
 ```
 */
function saysPipeRefused({ stderr, }: { readonly stderr: string; },): boolean {
  return stderr.includes('fopen',) && stderr.includes('Permission denied',);
}

/**
 Pushes the reconstructed config into the interface via `wg addconf`.

 The `AllowedIPs` line travels here verbatim; the `wg` binary parses it in
 constant time regardless of size. The configuration reaches `wg` through a
 real anonymous pipe, so no file carrying the private key is written and the
 system's AppArmor profile for `wg` is not asked to read a path outside
 `/etc/wireguard`.

 @param config - Parsed config carrying the reconstructed config text.

 @throws {@link PeerConfigReadError} when `wg` refuses to read the pipe.

 @throws {@link CommandSpawnError} when the shell cannot find `cat` or `wg`.

 @example
 ```ts
 await applyPeerConfig({ config });
 ```
 */
export async function applyPeerConfig({ config, }: { readonly config: WireguardConfig; },): Promise<void> {
  try {
    await run({
      command: 'sh',
      args: [
        '-c',
        PEER_CONFIG_SHELL_COMMAND,
        'wg-quicker-addconf',
        config.interfaceName,
      ],
      input: config.wgConfig,
    },);
  }
  catch (error: unknown) {
    if (!(error instanceof CommandError))
      throw error;
    /**
     How the shell ended, and what it and `wg` wrote.
     */
    const {
      exitCode,
      stderr,
    } = error;
    /**
     That text without the line break at its end.
     */
    const reason = stderr.trim();
    if ((exitCode === COMMAND_NOT_FOUND_EXIT_CODE) && (reason === '')) {
      throw new CommandSpawnError({
        command: 'cat',
        args: [],
        reason: 'sh finds no cat on the search path',
      },);
    }
    if (exitCode === COMMAND_NOT_FOUND_EXIT_CODE) {
      throw new CommandSpawnError({
        command: 'wg',
        args: [
          'addconf',
          config.interfaceName,
          '/dev/stdin',
        ],
        reason,
      },);
    }
    if (saysPipeRefused({ stderr, },)) {
      throw new PeerConfigReadError({
        interfaceName: config.interfaceName,
        stderr: reason,
      },);
    }
    throw error;
  }
}
