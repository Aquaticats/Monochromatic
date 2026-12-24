/**
 Reads the target kind a committed BUILD file declares, so a caller can tell whether a Pants goal can run a target.

 A target is declared as a top-level block (`adhoc_tool(\n    name="task",`) or inline (`files(name="task", ...)`).
 The kind is the word before the opening parenthesis of the declaration that carries the target's name.

 @module
 */

/* oxlint-disable no-restricted-syntax/no-sync -- the Pants launcher and push checks read one committed BUILD file synchronously before work starts. */

import {
  existsSync,
  readFileSync,
} from 'node:fs';
import {
  join,
} from 'node:path';

//region Sentinels

/**
 Answer of {@link targetKindInBuildText} and {@link pantsTargetKindOfAddress} when no declaration names the target.
 */
export const NO_TARGET_KIND: unique symbol = Symbol('no committed BUILD declaration names the target',);

//endregion Sentinels

//region Repositories and addresses

/**
 Finds the repository root above a starting directory.

 @param start - directory to search from

 @returns the directory holding `pants.toml`, or the start when none is found

 @example
 ```ts
 repositoryRootOf('/repo/package/a/b');
 // '/repo'
 ```
 */
export function repositoryRootOf(start: string,): string {
  if (
    existsSync(
      join(
        start,
        'pants.toml',
      ),
    )
  ) return start;
  /**
   Parent directory of the start.
   */
  const parent = join(
    start,
    '..',
  );
  return parent === start ? start : repositoryRootOf(parent,);
}

/**
 Splits a Pants target address into its package path and target name.

 @param address - Pants address such as `//package/a/b:task` or `//:task`

 @returns the package path, empty for a root target, and the target name, or {@link NO_TARGET_KIND} when the address is
 not concrete
 */
function targetAddressPartsOf(address: string,): {
  readonly packagePath: string;
  readonly targetName: string
} | typeof NO_TARGET_KIND {
  if (!address.startsWith('//',)) return NO_TARGET_KIND;
  /**
   Address without its leading double slash.
   */
  const withoutSlashes = address.slice(2,);
  /**
   Position of the colon that separates the package path and target name.
   */
  const colonAt = withoutSlashes.indexOf(':',);
  if (colonAt === (-1)) return NO_TARGET_KIND;
  /**
   Target name after the colon.
   */
  const targetName = withoutSlashes.slice(colonAt + 1,);
  if (targetName === '') return NO_TARGET_KIND;
  return {
    packagePath: withoutSlashes.slice(
      0,
      colonAt,
    ),
    targetName,
  };
}

//endregion Repositories and addresses

//region Reading BUILD text

/**
 Whether one character separates a field from the surrounding declaration text.

 @param character - character just before a field name

 @returns true when the field starts a declaration, argument list or comma-separated field
 */
function isFieldBoundary(character: string,): boolean {
  return (character === '') || (character === '(')
    || (character === ',')
    || (character === ' ')
    || (character === '\t')
    || (character === '\n');
}

/**
 Whether one inline declaration line carries the named target's `name` field.

 @param line - one top-level BUILD line

 @param targetName - name field value to find

 @returns true when the line declares that target name
 */
function lineDeclaresTargetName({
  line,
  targetName,
}: {
  readonly line: string;
  readonly targetName: string;
},): boolean {
  for (
    const quote of [
      '"',
      '\'',
    ]
  ) {
    /**
     Exact field text whose value is the target name.
     */
    const needle = `name=${quote}${targetName}${quote}`;
    /**
     Position of the next occurrence of the field text.
     */
    let at = line.indexOf(needle,);
    while (at !== (-1)) {
      /**
       Character immediately before the field name.
       */
      const before = at === 0 ? '(' : line.charAt(at - 1,);
      /**
       Character immediately after the closing quote.
       */
      const after = line.charAt(at + needle.length,);
      if (
        isFieldBoundary(before,)
          && ((after === ',') || (after === ')')
            || (after === ' ')
            || (after === '\t'))
      ) return true;
      at = line.indexOf(
        needle,
        at + 1,
      );
    }
  }
  return false;
}

/**
 Whether a line is a block field carrying the named target's `name` field.

 @param line - one BUILD line

 @param targetName - name field value to find

 @returns true when the trimmed line is the matching name field
 */
function lineIsBlockTargetName({
  line,
  targetName,
}: {
  readonly line: string;
  readonly targetName: string;
},): boolean {
  /**
   Line without its indentation.
   */
  const trimmed = line.trim();
  return (trimmed === `name="${targetName}",`) || (trimmed === `name='${targetName}',`)
    || (trimmed === `name="${targetName}"`)
    || (trimmed === `name='${targetName}'`);
}

/**
 The target kind one BUILD file's text declares for a target name.

 @param text - BUILD file text

 @param targetName - name field value to find

 @returns the kind word before the declaration's opening parenthesis, or {@link NO_TARGET_KIND} when no declaration
 names it

 @example
 ```ts
 targetKindInBuildText({ text: 'files(name="sources", sources=[])\n', targetName: 'sources' });
 // 'files'
 ```
 */
export function targetKindInBuildText({
  text,
  targetName,
}: {
  readonly text: string;
  readonly targetName: string;
},): string | typeof NO_TARGET_KIND {
  /**
   Lines of the BUILD file.
   */
  const lines = text.split('\n',);
  for (const line of lines) {
    if ((line === '') || line.startsWith(' ',)
      || line.startsWith('\t',)) continue;
    /**
     Position of the declaration's opening parenthesis.
     */
    const open = line.indexOf('(',);
    if (open === (-1)) continue;
    /**
     Declaration kind before the parenthesis.
     */
    const kind = line.slice(
      0,
      open,
    )
      .trim();
    if ((kind !== '') && lineDeclaresTargetName({
      line,
      targetName,
    },)) return kind;
  }
  /**
   Line index of the block's name field.
   */
  const nameIndex = lines.findIndex(function isNameLine(line: string,): boolean {
    return lineIsBlockTargetName({
      line,
      targetName,
    },);
  },);
  if (nameIndex === (-1)) return NO_TARGET_KIND;
  for (let index = nameIndex; index >= 0; index -= 1) {
    /**
     Line at the current position.
     */
    const line = lines[index] ?? '';
    if ((line === '') || line.startsWith(' ',)
      || line.startsWith('\t',)) continue;
    /**
     Position of the declaration's opening parenthesis.
     */
    const open = line.indexOf('(',);
    if (open === (-1)) continue;
    /**
     Declaration kind before the parenthesis.
     */
    const kind = line.slice(
      0,
      open,
    )
      .trim();
    if (kind !== '') return kind;
  }
  return NO_TARGET_KIND;
}

/**
 The target kind a committed BUILD file declares for one concrete Pants address.

 @param address - Pants address such as `//package/a/b:task`

 @param repositoryRoot - repository root holding `pants.toml`

 @returns the kind word, or {@link NO_TARGET_KIND} when the address is not concrete or its BUILD file declares no such
 target

 @example
 ```ts
 pantsTargetKindOfAddress({ address: '//package/mvm/cli:run', repositoryRoot: '/repo' });
 // 'run_shell_command'
 ```
 */
export function pantsTargetKindOfAddress({
  address,
  repositoryRoot,
}: {
  readonly address: string;
  readonly repositoryRoot: string;
},): string | typeof NO_TARGET_KIND {
  /**
   Package path and target name of the address.
   */
  const parts = targetAddressPartsOf(address,);
  if ((typeof parts) === 'symbol') return NO_TARGET_KIND;
  /**
   Committed BUILD file that would declare the target.
   */
  const buildFile = parts.packagePath === ''
    ? join(
      repositoryRoot,
      'BUILD',
    )
    : join(
      repositoryRoot,
      parts.packagePath,
      'BUILD',
    );
  if (!existsSync(buildFile,)) return NO_TARGET_KIND;
  return targetKindInBuildText({
    text: readFileSync(
      buildFile,
      'utf8',
    ),
    targetName: parts.targetName,
  },);
}

//endregion Reading BUILD text
