// What: the `--build-arg` options of the IDE's two container images.
// Why: every task that needs an image builds it on demand, and each used to carry its own copy of these options.
// The development image starts from CachyOS, so it also needs the variant this host's CPU runs; the release image names
// its Ubuntu base itself. The values come from the repository's tool lock, which the build context does not hold.

import { execFileSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

/**
 Folder of the commands that print build arguments.
 */
const COMMAND_FOLDER = new URL('../../../test-harness/core-matrix/src/bin/', import.meta.url);

/**
 Runs one command of that folder and gives what it printed.
 */
export type PrintBuildArguments = (request: {
  readonly command: string;
  readonly args: readonly string[];
}) => string;

/**
 Runs the command with this process's own Node.

 @param command - file name in the command folder

 @param args - its arguments

 @returns its standard output

 @example
 ```ts
 printBuildArguments({ command: 'locked-rust-toolchain.ts', args: ['--build-argument'] });
 ```
 */
function printBuildArguments({
  command,
  args,
}: {
  readonly command: string;
  readonly args: readonly string[];
}): string {
  return execFileSync(process.execPath, [
    fileURLToPath(new URL(command, COMMAND_FOLDER)),
    ...args,
  ], {
    encoding: 'utf8',
    stdio: ['ignore', 'pipe', 'inherit'],
  });
}

/**
 The `--build-arg` options an IDE image is built with.

 @param release - whether the image is the one shipped executables are compiled in

 @param print - runs a command that prints `NAME=value` lines

 @returns the options, ready for the image build

 @example
 ```ts
 ideImageBuildArguments({ release: false }); // ['--build-arg', 'CACHYOS_IMAGE=…', '--build-arg', 'RUST_TOOLCHAIN=…', …]
 ```
 */
export function ideImageBuildArguments({
  release,
  print = printBuildArguments,
}: {
  readonly release: boolean;
  readonly print?: PrintBuildArguments;
}): readonly string[] {
  return [
    ...(release
      ? []
      : [{ command: 'cachyos-image.ts', args: ['--image-name', 'ide', '--build-argument'] }]),
    { command: 'locked-rust-toolchain.ts', args: ['--build-argument'] },
    { command: 'locked-tool-build-arguments.ts', args: ['cargo-about'] },
  ]
    .flatMap(request => print(request).trim().split('\n'))
    .flatMap(line => ['--build-arg', line]);
}
