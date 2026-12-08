/**
 The two facts of a crate's manifest the loops command reads: the files its targets start from, and the name of its
 library.

 A target's `path` under the crate's `src` folder is a file the compiler starts from, and a `[[test]]`, `[[bench]]` or
 `[[example]]` target is built only when testing. The library's own name is what a use in the executable target writes the
 library crate by, so a reading of the sources needs it beside the roots.

 @module
 */

/**
 The prefix a manifest writes before a path under the crate's `src` folder.
 */
const SOURCE_PREFIX = 'src/';

/**
 The section of a manifest that starts the library target.
 */
const LIBRARY_SECTION = '[lib]';

/**
 The section of a manifest that starts one executable target.
 */
const BINARY_SECTION = '[[bin]]';

/**
 The section of a manifest that starts one test target, which is built only when testing.
 */
const TEST_SECTION = '[[test]]';

/**
 The section of a manifest that starts one benchmark target, which is built only when testing.
 */
const BENCH_SECTION = '[[bench]]';

/**
 The section of a manifest that starts one example target, which is built only when testing.
 */
const EXAMPLE_SECTION = '[[example]]';

/**
 One file the compiler starts a target from, relative to the crate's source folder, with the gate the target carries.
 */
export type CrateRoot = {
  /**
   The root file, relative to the crate's source folder.
   */
  readonly path: string;
  /**
   Whether the target this root belongs to is built only when testing.
   */
  readonly testOnly: boolean;
};

/**
 The text one `name = "value"` line of a manifest writes.

 @param line - the trimmed line to read

 @param name - the member's name

 @returns the text between the quotes, and nothing when the line writes no such member

 @example
 ```ts
 const written = valueOf({ line: 'path = "src/native/lib.rs"', name: 'path' });
 ```
 */
function valueOf({
  line,
  name,
}: {
  readonly line: string;
  readonly name: string;
},): { readonly value?: string } {
  /**
   What stands after the member's name and its `=`, when the line writes that member.
   */
  const after = line.startsWith(`${name} = `,) ? line.slice(name.length + ' = '.length,) : undefined;
  if (after === undefined)
    return {};
  if (!(after.startsWith('"',) && after.endsWith('"',)))
    return {};
  return { value: after.slice(
    1,
    -1,
  ), };
}

/**
 Read the crate roots a manifest names: the library and executable targets are release roots, and test, bench and example
 targets are test-only roots.

 Only a `path` under the crate's `src` folder is a root of this crate; a target shipped from elsewhere is no root here.

 @param manifestText - the crate's `Cargo.toml` as text

 @returns every root, in the order the manifest writes them

 @example
 ```ts
 const roots = crateRootsOf({ manifestText: '[lib]\npath = "src/native/lib.rs"\n' });
 ```
 */
export function crateRootsOf({ manifestText, }: {
  readonly manifestText: string;
},): readonly CrateRoot[] {
  return (function readRoots(): readonly CrateRoot[] {
    /**
     Every root found so far.
     */
    const roots: CrateRoot[] = [];
    /**
     The section the reader stands in, which decides what a `path` line is.
     */
    const section = { named: '', };
    for (const line of manifestText.split('\n',)) {
      /**
       This line without the indentation a manifest writes.
       */
      const trimmed = line.trim();
      if (trimmed.startsWith('[',)) {
        section.named = trimmed;
        continue;
      }
      if (!trimmed.startsWith('path',))
        continue;
      /**
       The path this line writes, when it writes one.
       */
      const written = valueOf({
        line: trimmed,
        name: 'path',
      },);
      if ((written.value === undefined) || (!written.value
        .startsWith(SOURCE_PREFIX,)))
        continue;
      /**
       Whether the target this line belongs to is built only when testing.
       */
      const testOnly = (section.named === TEST_SECTION) || (section.named === BENCH_SECTION)
        || (section.named === EXAMPLE_SECTION);
      if ((!testOnly) && (section.named !== LIBRARY_SECTION)
        && (section.named !== BINARY_SECTION))
        continue;
      roots.push({
        path: written.value
          .slice(SOURCE_PREFIX.length,),
        testOnly,
      },);
    }
    return roots;
  })();
}

/**
 The name the crate's library target is written with, which a use in an executable target reaches the library by.

 @param manifestText - the crate's `Cargo.toml` as text

 @returns the library's own name, and nothing when the manifest names none

 @example
 ```ts
 const name = libraryNameOf({ manifestText: '[lib]\nname = "git_policy_cli"\n' });
 ```
 */
export function libraryNameOf({ manifestText, }: {
  readonly manifestText: string;
},): { readonly name?: string } {
  return (function readName(): { readonly name?: string } {
    /**
     The section the reader stands in.
     */
    const section = { named: '', };
    for (const line of manifestText.split('\n',)) {
      /**
       This line without the indentation a manifest writes.
       */
      const trimmed = line.trim();
      if (trimmed.startsWith('[',)) {
        section.named = trimmed;
        continue;
      }
      if (section.named !== LIBRARY_SECTION)
        continue;
      /**
       The name this line writes, when it writes one.
       */
      const written = valueOf({
        line: trimmed,
        name: 'name',
      },);
      if (written.value !== undefined)
        return { name: written.value, };
    }
    return {};
  })();
}
