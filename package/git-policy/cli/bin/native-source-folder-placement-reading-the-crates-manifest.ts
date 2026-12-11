/**
 The crate's `Cargo.toml`, read for the root of each test target the crate builds.

 A test target's root ends in `_tests.rs` like a sidecar and follows no subject: the manifest is the one place that names
 it, so this reading is what keeps such a file from being refused for want of one. A crate that holds no manifest is a
 fixture with no target of its own and answers an empty text rather than a refusal.

 @module
 */

import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import { linesOf, } from './the-crate-split-rounds-left-lines.ts';

/**
 A text one line of a manifest assigns to a key, read the way `Cargo.toml` writes it.

 @param line - one line of the manifest, without its indentation

 @param key - the key the line assigns

 @returns the text between the line's quotes, and an object with no `text` when the line assigns no such key

 @example
 ```ts
 pathValueIn({ line: 'path = "src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_tests.rs"', key: 'path' }); // { text: 'src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_tests.rs' }
 ```
 */
function pathValueIn({
  line,
  key,
}: {
  readonly line: string;
  readonly key: string;
},): { readonly text?: string } {
  if (!(line.startsWith(`${key} `,) || line.startsWith(`${key}=`,))) return {};
  /**
   What follows the key, with the spaces before its `=` taken off.
   */
  const after: string = line.slice(key.length,)
    .trimStart();
  if (!after.startsWith('=',)) return {};
  /**
   The value's text, which begins at the quote the `=` is followed by.
   */
  const written: string = after.slice(1,)
    .trimStart();
  if (!written.startsWith('"',)) return {};
  /**
   Where the value's closing quote stands.
   */
  const close: number = written.indexOf(
    '"',
    1,
  );
  if (close === (-1)) return {};
  return { text: written.slice(
    1,
    close,
  ), };
}

/**
 The crate's manifest, which names the root of each test target the crate builds.

 @param crateRoot - the crate's root, whose `Cargo.toml` is read

 @returns the manifest's whole text, and the empty text when the crate holds no manifest, which is a fixture with no target of its own

 @throws Error when the crate's manifest cannot be read and the file is there

 @example
 ```ts
 const text = await theCratesManifest({ crateRoot: '/repo/package/git-policy/cli' });
 ```
 */
async function theCratesManifest({ crateRoot, }: {
  readonly crateRoot: string;
},): Promise<string> {
  try {
    return await readFile(
      join(
        crateRoot,
        'Cargo.toml',
      ),
      'utf8',
    );
  }
  catch (error) {
    if (!Error.isError(error,)) throw error;
    if (!('code' in error)) throw error;
    if (error.code !== 'ENOENT') throw error;
    return '';
  }
}

/**
 The test target roots the crate's manifest names, as their paths under the crate's `src` folder.

 A `[[test]]` section names the file its target's tests stand in with a `path`, written from the crate's root, so the
 `src/` that path begins with comes off and the rest is the path the file has here. The manifest is the one place a test
 target's root is named, and no `#[path]` line and no `mod` line declares one, so this reading is what keeps such a file
 from being refused for want of a subject.

 @param crateRoot - the crate's root, whose `Cargo.toml` is read

 @returns the path under `src/` of each test target's root

 @example
 ```ts
 const targets = await testTargetRootsOf({ crateRoot: '/repo/package/git-policy/cli' });
 ```
 */
export async function testTargetRootsOf({ crateRoot, }: {
  readonly crateRoot: string;
},): Promise<ReadonlySet<string>> {
  /**
   The manifest's whole text, which holds no test target when the crate holds no manifest.
   */
  const text: string = await theCratesManifest({ crateRoot, },);
  /**
   The test target paths found so far, each a path under `src/`.
   */
  const targets = new Set<string>();
  /**
   Whether the lines being read stand in a `[[test]]` section, which is where a target's root is named.
   */
  let inATestSection = false;
  for (const line of linesOf({ text, },)) {
    /**
     The line without its indentation, which is how a section header and a key are read here.
     */
    const trimmed: string = line.trim();
    if (trimmed.startsWith('[',)) {
      inATestSection = trimmed === '[[test]]';
      continue;
    }
    if (!inATestSection) continue;
    /**
     The path this line assigns, and none when the line assigns no path.
     */
    const { text: named, } = pathValueIn({
      line: trimmed,
      key: 'path',
    },);
    if (named === undefined) continue;
    if (!named.startsWith('src/',)) continue;
    targets.add(named.slice('src/'.length,),);
  }
  return targets;
}
