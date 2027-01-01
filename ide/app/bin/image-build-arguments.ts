// What: the `--build-arg` options of the IDE's two container images.
// Why: every task that needs an image builds it on demand, and each used to carry its own copy of these options.
// The development image starts from CachyOS, so it also needs the variant this host's CPU runs; the release image names
// its Ubuntu base itself. The values come from the repository's tool lock, which the build context does not hold.

import { fileURLToPath } from 'node:url';

import { execFileProcess } from './async-child-process.ts';

/**
 One command that prints `NAME=value` lines, by its file name in `package/test-harness/core-matrix/src/bin`.
 */
export type BuildArgumentCommand = {
  readonly command: string;
  readonly args: readonly string[];
};

/**
 Runs one of those commands and gives its standard output.
 */
export type PrintBuildArguments = (request: BuildArgumentCommand) => Promise<string>;

/**
 Runs the command with this process's own Node.

 @param command - file name in the command folder

 @param args - its arguments

 @returns its standard output

 @example
 ```ts
 await printBuildArguments({ command: 'locked-rust-toolchain.ts', args: ['--build-argument'] });
 ```
 */
async function printBuildArguments({
  command,
  args,
}: BuildArgumentCommand): Promise<string> {
  /**
   The command's file.
   */
  const file = fileURLToPath(new URL(
    `../../../test-harness/core-matrix/src/bin/${command}`,
    import.meta.url,
  ));
  return await execFileProcess({
    program: process.execPath,
    args: [
      file,
      ...args,
    ],
    options: {
      encoding: 'utf8',
      stdio: [
        'ignore',
        'pipe',
        'inherit',
      ],
    },
  });
}

/**
 The `--build-arg` options an IDE image is built with.

 @param release - whether the image is the one shipped executables are compiled in

 @param print - runs a command that prints `NAME=value` lines

 @returns the options, ready for the image build

 @example
 ```ts
 await ideImageBuildArguments({ release: false }); // ['--build-arg', 'CACHYOS_IMAGE=…', '--build-arg', 'RUST_TOOLCHAIN=…', …]
 ```
 */
export async function ideImageBuildArguments({
  release,
  print = printBuildArguments,
}: {
  readonly release: boolean;
  readonly print?: PrintBuildArguments;
}): Promise<readonly string[]> {
  /**
   The commands whose values the image's Containerfile declares.
   */
  const commands: readonly BuildArgumentCommand[] = [
    ...(release ? [] : [{
      command: 'cachyos-image.ts',
      args: [
        '--image-name',
        'ide',
        '--build-argument',
      ],
    }]),
    {
      command: 'locked-rust-toolchain.ts',
      args: ['--build-argument'],
    },
    {
      command: 'locked-tool-build-arguments.ts',
      args: ['cargo-about'],
    },
  ];
  /**
   What each command printed, in that order.
   */
  const printed = await Promise.all(commands.map(async function printOne(command) {
    return await print(command);
  }));
  return printed.flatMap(function optionsOf(text) {
    return text
      .trim()
      .split('\n')
      .flatMap(function optionOf(line) {
        return [
          '--build-arg',
          line,
        ];
      });
  });
}
