/**
 The stand-in image dev-tools marker and toolchain files the Ubuntu guest preparation check writes under one scenario.

 The marker names the image's releases and the toolchain folder holds one executable per tool, so the check's workspace
 scripts can be run against an image tree rather than the host's own tools.
 */

import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { RUST_TOOLCHAIN, } from './fixture.rust-tools-for-guest-builds.ts';

/**
 Write a valid dev-tools marker with the given release lines.

 @param trees - the scenario's trees

 @param releases - each tool key and release value

 @example
 ```ts
 await writeDevToolsManifest({ trees, releases: { node: '26.15.1' } });
 ```
 */
export async function writeDevToolsManifest({
  trees,
  releases,
}: {
  readonly trees: { readonly devToolsRoot: string };
  readonly releases: Readonly<Record<string, string>>;
},): Promise<void> {
  await writeFile(
    join(
      trees.devToolsRoot,
      'manifest',
    ),
    `${[
      `digest=${'a'.repeat(32,)}`,
      ...Object.entries(releases,)
        .map(function line(entry: readonly [
          string,
          string
        ],): string {
          return `${entry[0]}=${entry[1]}`;
        },),
      'packages=acl bc',
    ].join('\n',)  }\n`,
  );
}

/**
 Write stand-in image toolchain and nextest files under the scenario's dev-tools root.

 @param trees - the scenario's trees

 @returns the image toolchain bin folder

 @example
 ```ts
 const toolchainBin = await writeDevToolsImageFiles(trees);
 ```
 */
export async function writeDevToolsImageFiles(trees: {
  readonly devToolsRoot: string;
  readonly calls: string;
},): Promise<string> {
  /**
   Folder holding the stand-in image toolchain executables.
   */
  const toolchainBin = join(
    trees.devToolsRoot,
    'rustup',
    'toolchains',
    `${RUST_TOOLCHAIN}-x86_64-unknown-linux-gnu`,
    'bin',
  );
  await mkdir(
    toolchainBin,
    { recursive: true, },
  );
  await Promise.all([
    'cargo',
    'rustc',
    'rustdoc',
    'rustfmt',
    'cargo-clippy',
    'cargo-fmt',
    'clippy-driver',
  ]
    .map(async function writeTool(tool: string,): Promise<void> {
      await writeFile(
        join(
          toolchainBin,
          tool,
        ),
        `#!/bin/sh\nprintf '%s\\n' "$*" >> '${trees.calls}'\nif test -n "$CARGO_HOME"; then : > "$CARGO_HOME/build-touch"; fi\n`,
        { mode: 0o755, },
      );
    },),);
  await mkdir(
    join(
      trees.devToolsRoot,
      'cargo-nextest',
    ),
    { recursive: true, },
  );
  await writeFile(
    join(
      trees.devToolsRoot,
      'cargo-nextest',
      'cargo-nextest',
    ),
    '#!/bin/sh\nprintf \'cargo-nextest %s\\n\' "$*"\nexit 0\n',
    { mode: 0o755, },
  );
  await mkdir(
    join(
      trees.devToolsRoot,
      'rustup-cargo',
      'bin',
    ),
    { recursive: true, },
  );
  await writeFile(
    join(
      trees.devToolsRoot,
      'rustup-cargo',
      'bin',
      'rustup',
    ),
    '#!/bin/sh\nprintf \'rustup %s\\n\' "$*"\nexit 0\n',
    { mode: 0o755, },
  );
  return toolchainBin;
}
