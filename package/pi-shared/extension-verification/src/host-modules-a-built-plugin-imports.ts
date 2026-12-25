/**
 Reads the host modules a built Pi extension imports, from the installed Pi's own virtual-modules file.

 A plugin's import of a host module costs nothing of the plugin's time inside Pi, because the host has already loaded
 it; the speed test loads those modules itself and takes their time off the run, so it needs the names the built file
 imports.

 Node-only and internal to the extension speed test, so the package entry does not export it;
 `time-a-built-extension.ts` imports it by its sibling path.

 @module
 */

import { readFile, } from 'node:fs/promises';
import { fileURLToPath, } from 'node:url';

/**
 Characters that can stand in a JavaScript identifier.
 */
const IDENTIFIER_CHARACTERS = '0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz_$';

/**
 Characters that separate JavaScript tokens as whitespace.
 */
const WHITESPACE_CHARACTERS = ' \t\n\r';

/**
 Answer of `indexOf` and its kin when the searched text is absent.
 */
const INDEX_NOT_FOUND = -1;

/**
 Whether a character can continue a JavaScript identifier.

 @param character - character to read, empty at the start of the text

 @returns whether the character is an identifier character
 */
function isIdentifierCharacter(character: string,): boolean {
  return (character !== '') && IDENTIFIER_CHARACTERS.includes(character,);
}

/**
 Whether a character is whitespace between JavaScript tokens.

 @param character - character to read, empty at the end of the text

 @returns whether the character is whitespace
 */
function isWhitespace(character: string,): boolean {
  return (character !== '') && WHITESPACE_CHARACTERS.includes(character,);
}

/**
 Reads the module names Pi's installed virtual-modules file gives extensions from its own loaded copies.

 This is the set `dist/core/extensions/virtual-modules.js` of installed `@earendil-works/pi-coding-agent` exports,
 and the unbundled loader aliases the same names to Pi's own files.

 @returns module specifiers Pi provides to extensions

 @example
 ```ts
 const names = await hostModuleSpecifiers();
 ```
 */
async function hostModuleSpecifiers(): Promise<ReadonlySet<string>> {
  /**
   Entry file of installed Pi, from which its virtual-modules file sits.
   */
  const piEntryUrl = import.meta.resolve('@earendil-works/pi-coding-agent',);
  /**
   URL of installed Pi's virtual-modules file.
   */
  const virtualModulesUrl = new URL(
    'core/extensions/virtual-modules.js',
    piEntryUrl,
  );
  /**
   Source of the virtual-modules file.
   */
  const source = await readFile(
    virtualModulesUrl,
    'utf8',
  );
  /**
   Declaration the module map opens with.
   */
  const assignment = 'export const VIRTUAL_MODULES = {';
  /**
   Where the declaration starts.
   */
  const assignmentStart = source.indexOf(assignment,);
  if (assignmentStart === INDEX_NOT_FOUND)
    throw new Error(`no VIRTUAL_MODULES object in ${virtualModulesUrl.href}`,);
  /**
   Where the map's body starts.
   */
  const bodyStart = assignmentStart + assignment.length;
  /**
   Where the map's body ends.
   */
  const bodyEnd = source.indexOf(
    '\n};',
    bodyStart,
  );
  if (bodyEnd === INDEX_NOT_FOUND)
    throw new Error(`unterminated VIRTUAL_MODULES object in ${virtualModulesUrl.href}`,);
  /**
   Lines of the map's body.
   */
  const body = source.slice(
    bodyStart,
    bodyEnd,
  );
  /**
   Module names the map holds, quoted or bare keys.
   */
  const specifiers = new Set<string>();
  for (const line of body.split('\n',)) {
    /**
     The line without indentation.
     */
    const trimmed = line.trim();
    if ((trimmed === '') || trimmed.startsWith('//',))
      continue;
    /**
     Where the key ends.
     */
    const colon = trimmed.indexOf(':',);
    if (colon === INDEX_NOT_FOUND)
      continue;
    /**
     Key text before the colon.
     */
    const keyText = trimmed.slice(
      0,
      colon,
    );
    /**
     Key before the colon, with quotes removed.
     */
    let key = keyText.trim();
    if (
      (key.startsWith('"',) && key.endsWith('"',))
        || (key.startsWith("'",) && key.endsWith("'",))
    ) {
      /**
       Key text without its surrounding quotes.
       */
      const inner = key.slice(
        1,
        -1,
      );
      key = inner;
    }
    if (key !== '')
      specifiers.add(key,);
  }
  return specifiers;
}

/**
 Reads the text of an extension entry from a file URL or a data URL.

 @param builtExtensionUrl - URL of the built file or the source module Pi loads

 @returns source text of the entry
 */
async function extensionSourceOf(builtExtensionUrl: string,): Promise<string> {
  if (builtExtensionUrl.startsWith('data:',)) {
    /**
     Where the data URL's payload starts.
     */
    const comma = builtExtensionUrl.indexOf(',',);
    if (comma === INDEX_NOT_FOUND)
      throw new Error(`the extension data URL has no payload: ${builtExtensionUrl}`,);
    return decodeURIComponent(builtExtensionUrl.slice(comma + 1,),);
  }
  return await readFile(
    fileURLToPath(builtExtensionUrl,),
    'utf8',
  );
}

/**
 Reads the quoted specifiers of a module's import and re-export clauses.

 It scans the text once, so a module that imports no host module costs the same work.

 @param source - text of the module

 @returns quoted specifiers the module imports or re-exports
 */
function importSpecifiersIn(source: string,): string[] {
  /**
   Specifiers found so far.
   */
  const specifiers = new Set<string>();
  for (let index = 0; index < source.length; index += 1) {
    /**
     Whether the `from` keyword starts here.
     */
    const fromHere = source.startsWith(
      'from',
      index,
    );
    /**
     Whether the `import` keyword starts here.
     */
    const importHere = source.startsWith(
      'import',
      index,
    );
    if ((!fromHere) && (!importHere))
      continue;
    /**
     Clause keyword that starts at this index.
     */
    const keyword = fromHere ? 'from' : 'import';
    /**
     Character before the keyword.
     */
    const beforeCharacter = source.charAt(index - 1,);
    if (isIdentifierCharacter(beforeCharacter,) || (beforeCharacter === '.'))
      continue;
    /**
     Index to read the specifier from.
     */
    let cursor = index + keyword.length;
    while (isWhitespace(source.charAt(cursor,),))
      cursor += 1;
    if (keyword === 'import') {
      if (source.charAt(cursor,) === '(') {
        cursor += 1;
        while (isWhitespace(source.charAt(cursor,),))
          cursor += 1;
      }
      else if ((source.charAt(cursor,) !== '"') && (source.charAt(cursor,) !== "'"))
        continue;
    }
    /**
     Quote that opens the specifier.
     */
    const quote = source.charAt(cursor,);
    if ((quote !== '"') && (quote !== "'"))
      continue;
    /**
     Where the specifier ends.
     */
    const end = source.indexOf(
      quote,
      cursor + 1,
    );
    if (end === INDEX_NOT_FOUND)
      continue;
    /**
     Specifier the clause names.
     */
    const specifier = source.slice(
      cursor + 1,
      end,
    );
    specifiers.add(specifier,);
    index = end;
  }
  return [...specifiers,];
}

/**
 Reads the host modules a built extension imports.

 The built file is read rather than a list the plugin states, so a plugin that starts or stops importing a host module
 keeps its control in step without an edit. Imports are found by their `from` and `import` clauses; a module name of
 the host list is kept once, sorted, and every other import is ignored.

 @param builtExtensionUrl - URL of the built file Pi loads

 @returns host module specifiers the file imports

 @example
 ```ts
 const modules = await hostModulesImportedBy(builtExtensionUrl);
 ```
 */
export async function hostModulesImportedBy(builtExtensionUrl: string,): Promise<string[]> {
  /**
   Text of the built file.
   */
  const source = await extensionSourceOf(builtExtensionUrl,);
  /**
   Names Pi provides to extensions from its loaded copies.
   */
  const hostModuleNames = await hostModuleSpecifiers();
  /**
   Host modules the file imports, each once.
   */
  const modules = new Set<string>();
  for (const specifier of importSpecifiersIn(source,)) {
    if (hostModuleNames.has(specifier,))
      modules.add(specifier,);
  }
  return [...modules,].toSorted();
}
