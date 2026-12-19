/**
 Builds the JavaScript guard a built command runs at start to name the stale copy it is.

 The guard reads the package source files beside the built file and compares their digest with the
 one the build recorded. It is silent when the package was installed without its source.

 @module
 */

//region Constants

/**
 Comment the build writes into every guarded chunk, which a control reads to know a built command names a stale copy.
 */
export const STALE_BUILT_COPY_MARKER = 'monochromatic:the-command-names-a-stale-built-copy';

//endregion Constants

/**
 The guard code written at the top of one built command chunk.

 @param specifiers - source file paths relative to the built file

 @param digest - digest the build computed over those files' paths and bytes

 @param rebuildCommand - command a person types to build the package again

 @returns JavaScript imports and block that warns on standard error when source and build differ

 @example
 ```ts
 const guard = guardCodeFor({ specifiers: ['../../../src/cli.ts'], digest, rebuildCommand: 'pants --no-pantsd export-codegen //package/x/cli:build' });
 ```
 */
export function guardCodeFor({
  specifiers,
  digest,
  rebuildCommand,
}: {
  readonly specifiers: readonly string[];
  readonly digest: string;
  readonly rebuildCommand: string;
},): string {
  return [
    `/* ${STALE_BUILT_COPY_MARKER} */`,
    "import { readFileSync as __monochromaticStaleCopyReadFileSync } from 'node:fs';",
    "import { createHash as __monochromaticStaleCopyCreateHash } from 'node:crypto';",
    "import { fileURLToPath as __monochromaticStaleCopyFileURLToPath } from 'node:url';",
    '{',
    '  const __monochromaticStaleCopyBuilt = __monochromaticStaleCopyFileURLToPath(import.meta.url);',
    `  const __monochromaticStaleCopyInputs = ${JSON.stringify(specifiers,)};`,
    `  const __monochromaticStaleCopyExpected = ${JSON.stringify(digest,)};`,
    `  const __monochromaticStaleCopyRebuild = ${JSON.stringify(rebuildCommand,)};`,
    "  const __monochromaticStaleCopyHash = __monochromaticStaleCopyCreateHash('sha256');",
    '  let __monochromaticStaleCopyPresent = 0;',
    '  let __monochromaticStaleCopyMissing = false;',
    '  for (const __monochromaticStaleCopyInput of __monochromaticStaleCopyInputs) {',
    '    let __monochromaticStaleCopyBytes;',
    '    try {',
    '      __monochromaticStaleCopyBytes = __monochromaticStaleCopyReadFileSync(__monochromaticStaleCopyFileURLToPath(new URL(__monochromaticStaleCopyInput, import.meta.url)));',
    '    }',
    '    catch {',
    '      __monochromaticStaleCopyMissing = true;',
    '      continue;',
    '    }',
    '    __monochromaticStaleCopyPresent += 1;',
    '    __monochromaticStaleCopyHash.update(__monochromaticStaleCopyInput);',
    String.raw`    __monochromaticStaleCopyHash.update('\0');`,
    '    __monochromaticStaleCopyHash.update(__monochromaticStaleCopyBytes);',
    String.raw`    __monochromaticStaleCopyHash.update('\0');`,
    '  }',
    '  if (__monochromaticStaleCopyPresent > 0 && (__monochromaticStaleCopyMissing || __monochromaticStaleCopyHash.digest(\'hex\') !== __monochromaticStaleCopyExpected)) {',
    '    process.stderr.write(\'warning: \' + __monochromaticStaleCopyBuilt + \' is a built copy whose source has changed since it was built, so this command runs code older than the source beside it. Run `\' + __monochromaticStaleCopyRebuild + \'` to rebuild it.\\n\');',
    '  }',
    '}',
    '',
  ].join('\n',);
}

/**
 Puts the guard after a chunk's shebang line, or at its start when it has none.

 @param code - chunk code the bundler emitted

 @param guard - guard code to place before the chunk's program

 @returns chunk code beginning with the guard after any shebang

 @example
 ```ts
 const guarded = codeWithGuard({ code: 'console.log(1);', guard });
 ```
 */
export function codeWithGuard({
  code,
  guard,
}: {
  readonly code: string;
  readonly guard: string;
},): string {
  if (!code.startsWith('#!',))
    return `${guard}${code}`;
  /**
   Position of the shebang line's newline.
   */
  const newline = code.indexOf('\n',);
  if (newline === (-1))
    return `${code}\n${guard}`;
  return `${code.slice(
    0,
    newline + 1,
  )}${guard}${code.slice(newline + 1,)}`;
}
