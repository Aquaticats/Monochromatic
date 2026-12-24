/**
 Reading single targets out of the generated layout of a `BUILD` file, line by line.

 The push checks read what a package declares from the commit itself, inside a job that has no dependency installed, so
 no Starlark parser is at hand. This reader understands the one layout the repository's `BUILD` files are written in.

 Imports nothing, because a push-check step runs on the runner's own Node before any dependency is installed.

 @module
 */

/**
 The line by which a target of a generated `BUILD` file names itself.

 @param name - the target name

 @returns the whole line

 @example
 ```ts
 targetNameLineOf({ name: 'test.unit' }); // '    name="test.unit",'
 ```
 */
export function targetNameLineOf({ name, }: { readonly name: string; },): string {
  return `    name="${name}",`;
}

/**
 The text between each pair of double quotes of one line.

 @param line - one line

 @returns the quoted texts, in order

 @example
 ```ts
 quotedTextsOf('["a", "b"]'); // ['a', 'b']
 ```
 */
export function quotedTextsOf(line: string,): readonly string[] {
  /**
   Splitting at quotes leaves the quoted texts at the odd places.
   */
  const parts = line.split('"',);
  return parts.filter(function isQuoted(
    _part: string,
    at: number,
  ): boolean {
    return (at % 2) === 1;
  },);
}

/**
 The lines of one target of a `BUILD` file, from its name to its closing line.

 @param lines - the file's lines

 @param nameAt - where the target names itself

 @returns the target's lines after its name

 @example
 ```ts
 targetLinesOf({ lines: ['adhoc_tool(', '    name="test.unit",', ')'], nameAt: 1 }); // []
 ```
 */
export function targetLinesOf({
  lines,
  nameAt,
}: {
  readonly lines: readonly string[];
  readonly nameAt: number;
},): readonly string[] {
  /**
   Where the target closes.
   */
  const endAt = lines.indexOf(
    ')',
    nameAt,
  );
  return lines.slice(
    nameAt + 1,
    endAt === (-1) ? lines.length : endAt,
  );
}

/**
 The quoted texts one list of a target holds.

 @param lines - the target's lines

 @param prefix - the start of the line that opens the list, as `    execution_dependencies=[`

 @returns each quoted text of the list, which one line or many may hold

 @example
 ```ts
 listOf({ lines: ['    execution_dependencies=[":sources"],'], prefix: '    execution_dependencies=[' }); // [':sources']
 ```
 */
export function listOf({
  lines,
  prefix,
}: {
  readonly lines: readonly string[];
  readonly prefix: string;
},): readonly string[] {
  /**
   Where the list begins.
   */
  const startAt = lines.findIndex(function opensList(line: string,): boolean {
    return line.startsWith(prefix,);
  },);
  if (startAt === (-1)) return [];
  /**
   The list's lines and everything after them.
   */
  const rest = lines.slice(startAt,);
  /**
   Where the list closes.
   */
  const closesAt = rest.findIndex(function closesList(line: string,): boolean {
    return line.includes(']',);
  },);
  return rest.slice(
    0,
    closesAt === (-1) ? rest.length : closesAt + 1,
  )
    .flatMap(quotedTextsOf,);
}
