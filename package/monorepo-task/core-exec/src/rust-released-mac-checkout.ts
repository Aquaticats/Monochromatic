/**
 Each path crate the released Mac programs reach in one checkout, from its release registry and one `cargo metadata`
 call a program, for the Rust lint job and its toolchain step.

 Imports only `node:` builtins and sibling modules that do, because the job runs it with the runner's own Node.

 @module
 */

import { join, } from 'node:path';

import {
  readTextIfPresent,
  runProgram,
} from './github-actions-step-support.ts';
import { OTHER_SYSTEMS, } from './rust-code-for-other-systems.ts';
import {
  RELEASE_REGISTRY_PATH,
  releasedMacReachOf,
  releasedProgramFoldersOf,
  type ReleasedMacReach,
} from './rust-released-mac-programs.ts';

//region Constants

/**
 How an offline `cargo metadata` call reads the checkout's manifest.
 */
const METADATA_FLAGS: readonly string[] = [
  'metadata',
  '--format-version',
  '1',
  '--locked',
  '--offline',
];

//endregion Constants

//region Reading a checkout's reach

/**
 One released program's `cargo metadata` answer.
 */
type MetadataAnswer = {
  /**
   The program's folder.
   */
  readonly program: string;
  /**
   The parsed metadata document.
   */
  readonly metadata: unknown;
};

/**
 Each path crate the released Mac programs reach, read from the checkout's registry and one `cargo metadata` call a
 program.

 @param cwd - the checkout root

 @returns each reached crate's folder, with its first program and way

 @throws Error when the registry is not JSON, a released program has no lock, or Cargo cannot read one program

 @example
 ```ts
 await readReleasedMacReachOfCheckout({ cwd: process.cwd() });
 ```
 */
export async function readReleasedMacReachOfCheckout({ cwd, }: { readonly cwd: string; },): Promise<ReleasedMacReach> {
  /**
   The release registry's text, empty when the checkout holds none.
   */
  const registryText = await readTextIfPresent(join(
    cwd,
    RELEASE_REGISTRY_PATH,
  ),);
  /**
   The programs the registry lists for the Mac.
   */
  const programs = releasedProgramFoldersOf({ text: registryText, },);
  if (programs.length === 0) return new Map();
  /**
   The macOS compiler target the metadata is filtered to.
   */
  const macos = OTHER_SYSTEMS.find(function isMac(system,): boolean {
    return system.id === 'macos';
  },);
  if (macos === undefined) return new Map();
  /**
   Each program's metadata answer.
   */
  const answers = await Promise.all(programs.map(async function metadataOfProgram(program: string,): Promise<MetadataAnswer> {
    /**
     What Cargo printed.
     */
    const answer = await runProgram({
      file: 'cargo',
      args: [
        ...METADATA_FLAGS,
        '--filter-platform',
        macos.triple,
        '--manifest-path',
        join(
          program,
          'Cargo.toml',
        ),
      ],
      cwd,
      captureStdout: true,
      captureStderr: true,
    },);
    if (answer.status !== 0) {
      /**
       What Cargo said on standard error.
       */
      const standardError = answer.stderr;
      /**
       That message, trimmed.
       */
      const said = standardError.trim();
      throw new Error(`cargo metadata for ${program} ended with exit status ${String(answer.status,)}: ${said}`,);
    }
    return {
      program,
      metadata: JSON.parse(answer.stdout,) as unknown,
    };
  },),);
  /**
   Each program's metadata by its folder.
   */
  const metadataByProgram = new Map<string, unknown>();
  for (const answer of answers) metadataByProgram.set(
    answer.program,
    answer.metadata,
  );
  return releasedMacReachOf({
    registryText,
    metadataByProgram,
    repoRoot: cwd,
  },);
}

//endregion Reading a checkout's reach
