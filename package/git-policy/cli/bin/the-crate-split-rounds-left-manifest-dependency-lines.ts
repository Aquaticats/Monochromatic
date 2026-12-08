/**
 Whether one line of a manifest names one of the libraries the plan lifts as a dependency, which is the question round 13
 asks of the program's manifest and rounds 10 and 11 ask of it beside their own reading.

 One definition, so a round that reads a library's lift and the round that reads the program's leftovers can never disagree
 about what a dependency line is. The line is a table entry: the crate's name at the start of the line, and an `=` after
 it, with the spaces and tabs between them taken off, which is how `Cargo.toml` writes an entry whether its value is a
 version pin or a table.
 */
import { PACKAGE_NAME_PREFIX, } from './the-crate-split-rounds-left-reading.ts';

/**
 Whether one line of a manifest names one of the libraries as a dependency.

 @param line - the line to read

 @param libraries - the library job names the plan gives

 @returns the library the line depends on, which is absent when it depends on none of them

 @example
 ```ts
 const depended = dependencyOn({ line: 'monochromatic-safe-file-saving = "=0.1.0"', libraries: ['safe-file-saving'] });
 ```
 */
export function dependencyOn({
  line,
  libraries,
}: {
  readonly line: string;
  readonly libraries: readonly string[];
},): { readonly library?: string } {
  /**
   The line without its leading indentation.
   */
  const trimmed = line.trim();
  for (const library of libraries) {
    /**
     The name this library's package would be depended on by.
     */
    const name = `${PACKAGE_NAME_PREFIX}${library}`;
    if (!trimmed.startsWith(name,))
      continue;
    /**
     What follows the name, with the spaces and tabs before it taken off.
     */
    const after = trimmed.slice(name.length,)
      .trimStart();
    if (after.startsWith('=',))
      return { library, };
  }
  return {};
}
