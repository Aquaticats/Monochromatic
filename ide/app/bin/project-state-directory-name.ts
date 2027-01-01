// The directory name the application derives from a project path, read with a code-unit walk.
// What: the shortened name of one project's basename, as the application puts it below its private state root.
// Why: a confined language server writes its private scratch directory inside that path, so the confinement check
// recomputes the name to find the directory a session left behind; a name derived differently makes the check read
// another project's state or none at all.
// The application's own derivation is `component` and `take(40)` in src/language/confine.rs, which replaces one
// Unicode scalar value at a time; the check below replaces one code unit at a time, exactly as the pattern it replaced
// did, so a project whose name holds a character outside the basic plane is named with two underscores here and one
// there. This reader answers the check's expression, not the application's.

import { basename } from 'node:path';

/**
 The ASCII_UPPERCASE_A value used by this script.
 */
const ASCII_UPPERCASE_A = 0x41;
/**
 The ASCII_UPPERCASE_Z value used by this script.
 */
const ASCII_UPPERCASE_Z = 0x5A;
/**
 The ASCII_LOWERCASE_A value used by this script.
 */
const ASCII_LOWERCASE_A = 0x61;
/**
 The ASCII_LOWERCASE_Z value used by this script.
 */
const ASCII_LOWERCASE_Z = 0x7A;
/**
 The ASCII_ZERO value used by this script.
 */
const ASCII_ZERO = 0x30;
/**
 The ASCII_NINE value used by this script.
 */
const ASCII_NINE = 0x39;
/**
 The ASCII_FULL_STOP value used by this script.
 */
const ASCII_FULL_STOP = 0x2E;
/**
 The ASCII_LOW_LINE value used by this script.
 */
const ASCII_LOW_LINE = 0x5F;
/**
 The ASCII_HYPHEN_MINUS value used by this script.
 */
const ASCII_HYPHEN_MINUS = 0x2D;

/**
 The longest name the application keeps, from `take(40)` in src/language/confine.rs.
 */
const NAME_LENGTH_LIMIT = 40;

/**
 The character a name holds for one the directory cannot carry.
 */
const REPLACEMENT = '_';

/**
 Whether one UTF-16 code unit stays in a state directory name.
 
 What: the ASCII letters, the ten ASCII digits, the dot, the underscore and the hyphen, the set `A-Za-z0-9._-`.
 
 Why: the name goes below the private state root beside a hash, so a character outside that set is replaced rather than
 kept, and no other character of the pattern's negated class survives.
 
 @param codeUnit - one code unit of the name, from `String#charCodeAt`
 
 @returns whether the character stands in the name unchanged
 */
function isKeptInStateName(codeUnit: number): boolean {
  return ((codeUnit >= ASCII_UPPERCASE_A) && (codeUnit <= ASCII_UPPERCASE_Z))
    || ((codeUnit >= ASCII_LOWERCASE_A) && (codeUnit <= ASCII_LOWERCASE_Z))
    || ((codeUnit >= ASCII_ZERO) && (codeUnit <= ASCII_NINE))
    || (codeUnit === ASCII_FULL_STOP)
    || (codeUnit === ASCII_LOW_LINE)
    || (codeUnit === ASCII_HYPHEN_MINUS);
}

/**
 The name the application derives for one project's state directory.
 
 What: the project path's last component with every character outside `A-Za-z0-9._-` replaced by one underscore, then
 shortened to the length the application keeps; the answer `basename(project).replace(/[^A-Za-z0-9._-]/g, '_')` and a
 `slice(0, 40)` gave for the same path.
 
 Why: one replaced character is one underscore rather than one per run, so the scan keeps the span between replaced
 characters and adds the underscores between the spans; the shortened result holds ASCII only, so the length is
 counted in characters.
 
 
 @returns the shortened name of the project
 
 @param projectPath - the project directory a confined server analyzes
 
 @internal
 */
export function projectStateDirectoryName(projectPath: string): string {
  /**
   The name value.
   */
  const name = basename(projectPath);
  /**
   The kept value.
   */
  const kept: string[] = [];
  /**
   The kept from value.
   */
  const scan = { keptFrom: 0 };
  for (let index = 0; index < name.length; index += 1) {
    if (isKeptInStateName(name.codePointAt(index) ?? Number.NaN)) continue;
    kept.push(
      name.slice(
        scan.keptFrom,
        index
      ),
      REPLACEMENT
    );
    scan.keptFrom = index + 1;
  }
  kept.push(name.slice(scan.keptFrom));
  return kept.join('')
    .slice(
    0,
    NAME_LENGTH_LIMIT
    );
}
