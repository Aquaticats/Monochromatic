/**
 Reading import specifiers out of generated `.mjs` modules so the recorder can
 stage the relative chunks and installed packages a built CLI needs.
 */

/**
 Pattern matching an import specifier inside generated `.mjs` output.

 Fixed import syntax over the bundled file, scanned once per line; no
 backtracking beyond a quoted string.
 */
// oxlint-disable-next-line no-restricted-syntax/no-regex -- fixed import declaration shape over generated bundle text; linear scan.
const IMPORT_SPECIFIER_PATTERN = /(?:^|[;}\n])\s*(?:import|export)\s*(?:(?:[\w$*{},\s]+)\s*from\s*)?["'](?<specifier>[^"']+)["']/gmu;

/**
 Reads every import or re-export specifier found in one generated module.

 @param text - generated `.mjs` module text

 @returns specifiers in source order

 @example
 ```ts
 importSpecifiersOf('import "./chunk.mjs";'); // => ['./chunk.mjs']
 ```
 */
export function importSpecifiersOf(text: string,): readonly string[] {
  /**
   Specifiers found in one pass over the module text.
   */
  const specifiers: string[] = [];
  for (const match of text.matchAll(IMPORT_SPECIFIER_PATTERN,)) {
    /**
     Captured specifier text.
     */
    const { specifier, } = match.groups ?? {};
    if (specifier !== undefined)
      specifiers.push(specifier,);
  }
  return specifiers;
}

/**
 Whether a module specifier names a module beside the importing file.

 @param specifier - import specifier from built output

 @returns whether it is a relative module specifier

 @example
 ```ts
 isRelativeSpecifier('./chunk.mjs'); // => true
 ```
 */
export function isRelativeSpecifier(specifier: string,): boolean {
  return specifier.startsWith('./',) || specifier.startsWith('../',);
}

/**
 Whether a module specifier names an installed package rather than a
 relative file or a Node built-in.

 @param specifier - import specifier from built output

 @returns whether it is a bare package specifier

 @example
 ```ts
 isBareSpecifier('@scope/pkg/theme.css'); // => true
 ```
 */
export function isBareSpecifier(specifier: string,): boolean {
  return (specifier.length > 0)
    && (!specifier.startsWith('.',))
    && (!specifier.startsWith('/',))
    && (!specifier.startsWith('node:',))
    && (!specifier.startsWith('file:',))
    && (!specifier.startsWith('data:',));
}
