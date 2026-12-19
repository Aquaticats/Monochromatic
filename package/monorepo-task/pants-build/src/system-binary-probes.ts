/**
 Version probes for host programs declared as Pants system binary targets.

 @module
 */

/**
 Version arguments for host programs whose version flag differs from `--version`.
 */
const SYSTEM_BINARY_FINGERPRINT_ARGS: Readonly<Record<string, readonly string[]>> = {
  ffmpeg: ['-version',],
  ffplay: ['-version',],
  ip: ['-Version',],
  sh: [
    '-c',
    'true',
  ],
};

/**
 Version argument Pants passes to probe one system binary, for tools whose
 flag is shorter than the common `--version`.

 @param binary - executable name

 @returns version argument words for the binary target

 @example
 ```ts
 fingerprintArgsOf('ip');
 ```
 */
export function fingerprintArgsOf(binary: string,): readonly string[] {
  return SYSTEM_BINARY_FINGERPRINT_ARGS[binary] ?? ['--version',];
}
