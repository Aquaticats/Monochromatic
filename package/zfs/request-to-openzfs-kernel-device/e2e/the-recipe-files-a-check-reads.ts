// The recipe's own source files, read as text by the checks that hold what the recipe does not write itself.
//
// What:  reads run-fixture.ts and every sibling module it reaches through its relative imports, so a claim on the
//        recipe's own text holds whether a step stands in run-fixture.ts or in a module of its own.

import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';

//region The recipe's own source

/**
 One source file of the recipe and its whole text.
 */
export type RecipeSourceFile = {
  readonly name: string;
  readonly text: string;
};

/**
 The relative modules one source file imports, in the order its lines name them.

 @param text - the source file's own text

 @returns each relative import's path, as its line names it

 @example
 ```ts
 relativeImportsOf("import { x, } from './x.ts';"); // ['./x.ts']
 ```
 */
function relativeImportsOf(text: string,): readonly string[] {
  /**
   Every relative import specifier the text names.
   */
  const names: string[] = [];
  for (const line of text.split('\n',)) {
    /**
     The order of the two markers a relative import path follows: the dynamic import first, then the static one.
     */
    for (const marker of [
      "import('./",
      "from './",
    ]) {
      /**
       Where that marker starts in the line, or no index.
       */
      const start = line.indexOf(marker,);
      if (start === (-1))
        continue;
      /**
       What follows the marker, which begins with the import path.
       */
      const rest = line.slice(start + marker.length,);
      /**
       Where the import path ends.
       */
      const end = rest.indexOf("'",);
      if (end === (-1))
        continue;
      names.push(rest.slice(
        0,
        end,
      ),);
    }
  }
  return names;
}

/**
 Read one recipe source file and every relative module it reaches into the map, each file once.

 @param name - the module name in this folder

 @param read - the files already read, keyed by name, which this call fills

 @throws Error when a module the recipe imports is not beside it
 */
async function readOneRecipeSourceFile({
  name,
  read,
}: {
  readonly name: string;
  readonly read: Map<string, string>;
},): Promise<void> {
  if (read.has(name,))
    return;
  /**
   That module's whole text.
   */
  const text = await readFile(
    join(
      import.meta.dirname,
      name,
    ),
    'utf8',
  );
  read.set(
    name,
    text,
  );
  await Promise.all(
    relativeImportsOf(text,)
      .filter(function notReadYet(imported: string,): boolean {
        return !read.has(imported,);
      },)
      .map(async function readImported(imported: string,): Promise<void> {
        await readOneRecipeSourceFile({
          name: imported,
          read,
        },);
      },),
  );
}

/**
 Read the recipe's own source files: run-fixture.ts and every relative module it reaches.

 @returns each file's name and whole text, in the order the walk found them

 @throws Error when a module the recipe imports is not beside it

 @example
 ```ts
 const files = await readTheRecipesOwnSourceFiles();
 files.some((file) => file.name === 'run-fixture.ts');
 ```
 */
export async function readTheRecipesOwnSourceFiles(): Promise<readonly RecipeSourceFile[]> {
  /**
   The files already read, keyed by their name in this folder.
   */
  const read = new Map<string, string>();
  await readOneRecipeSourceFile({
    name: 'run-fixture.ts',
    read,
  },);
  return [...read.entries(),]
    .map(function sourceFile(entry: readonly [
      string,
      string,
    ],): RecipeSourceFile {
      return {
        name: entry[0],
        text: entry[1],
      };
    },);
}

/**
 The whole text of the recipe's own source files whose names the caller keeps.

 @param keeps - says whether one source file's text is part of the text the caller reads

 @returns those files' texts, joined in the walk's order

 @example
 ```ts
 await theRecipesOwnText({ keeps: (name) => name !== 'guest-backend.ts' });
 ```
 */
export async function theRecipesOwnText({
  keeps,
}: {
  readonly keeps: (name: string) => boolean;
},): Promise<string> {
  /**
   The recipe's own source files, read together.
   */
  const files = await readTheRecipesOwnSourceFiles();
  return files
    .filter(function kept(file: RecipeSourceFile,): boolean {
      return keeps(file.name,);
    },)
    .map(function textOf(file: RecipeSourceFile,): string {
      return file.text;
    },)
    .join('\n',);
}

//endregion The recipe's own source

//region Comparing a claim against a source text

/**
 A text with every whitespace character taken out, so a claim about code holds however the formatter wraps its lines.

 @param text - the text to take whitespace out of

 @returns the same text with no spaces, tabs or line breaks

 @example
 ```ts
 withoutWhitespace('options.backend\n  .mvmArgumentWords'); // 'options.backend.mvmArgumentWords'
 ```
 */
export function withoutWhitespace(text: string,): string {
  return text
    .split(' ',)
    .join('',)
    .split('\t',)
    .join('',)
    .split('\r',)
    .join('',)
    .split('\n',)
    .join('',);
}

/**
 Whether a source text holds a piece of code with the whitespace taken out of both sides.

 @param text - the source text a claim reads, such as the recipe's own text

 @param fragment - the code the claim says the text holds

 @returns true when the whitespace-free text holds the whitespace-free fragment

 @example
 ```ts
textHoldsCode({ text: 'options.backend\n  .mvmArgumentWords', fragment: 'options.backend.mvmArgumentWords' }); // true
```
 */
export function textHoldsCode({
  text,
  fragment,
}: {
  readonly text: string;
  readonly fragment: string;
},): boolean {
  return withoutWhitespace(text,)
    .includes(withoutWhitespace(fragment,),);
}

//endregion Comparing a claim against a source text
