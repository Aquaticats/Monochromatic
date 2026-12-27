/**
 The one-place address rule: no page, link, request or bundle address in either
 Done package is written from the root by hand. Every root path and route
 pattern lives in each package's `src/lib/base-path.ts`, and every emitted
 address is built from the prefix there.

 @module
 */

import {
  glob,
  readFile,
} from 'node:fs/promises';
import {
  join,
  relative,
} from 'node:path';
import {
  fileURLToPath,
} from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

/**
 Done package roots under the repository that the scan covers.
 */
const REPOSITORY_ROOT = fileURLToPath(new URL('../../../../', import.meta.url),);

/**
 Done package roots under the repository that the scan covers.
 */
const PACKAGE_ROOTS = [
  join(REPOSITORY_ROOT, 'package', 'done', 'app',),
  join(REPOSITORY_ROOT, 'package', 'done', 'variant-postcss',),
] as const;

/**
 The one module of each package allowed to hold root path and route patterns.
 */
const ALLOWED_MODULE = 'src/lib/base-path.ts';

/**
 One found root-leading string literal in a production source file.
 */
type RootLiteralMatch = {
  readonly file: string;
  readonly line: number;
  readonly literal: string;
};

/**
 Blanks block and whole-line comments while keeping code lines in place.

 @param text - Source file text

 @returns Text with comment lines removed

 @example
 ```ts
 const code = withoutComments(source);
 ```
 */
function withoutComments(text: string,): string {
  return text.split('\n',)
    .reduce<{ readonly inBlock: boolean; readonly kept: readonly string[]; }>(
    function step(state, line,) {
        /**
         Line with leading whitespace removed for comment detection.
         */
      const trimmed = line.trimStart();
      if (state.inBlock) {
        return {
          inBlock: !trimmed.includes('*/',),
          kept: state.kept,
        };
      }
      if (trimmed.startsWith('/*',)) {
        return {
          inBlock: !trimmed.includes('*/',),
          kept: state.kept,
        };
      }
      return {
        inBlock: false,
        kept: trimmed.startsWith('//',) ? state.kept : [...state.kept, line,],
      };
    },
    { inBlock: false, kept: [], },
    )
    .kept.join('\n',);
}

/**
 Collects every string or template literal in one source text that starts with
 a bare leading slash.

 @param options - File label and comment-blanked source text

 @returns One match per root-leading literal

 @example
 ```ts
 const matches = rootLiteralsIn({ file: 'example.ts', text: "const href = '/search';", });
 ```
 */
function rootLiteralsIn({
  file,
  text,
}: {
  readonly file: string;
  readonly text: string;
},): RootLiteralMatch[] {
  /**
   Matches collected across the file.
   */
  const matches: RootLiteralMatch[] = [];
  /**
   Scan position, line number and the currently open quote.
   */
  const state: { index: number; line: number; quote: string; } = {
    index: 0,
    line: 1,
    quote: '',
  };
  while (state.index < text.length) {
    /**
     Current character.
     */
    const character = text[state.index];
    if (state.quote.length > 0) {
      if (character === '\\') {
        state.index += 2;
        continue;
      }
      if (character === state.quote) {
        state.quote = '';
        state.index += 1;
        continue;
      }
      if (character === '\n')
        state.line += 1;
      state.index += 1;
      continue;
    }
    if (character === '\n') {
      state.line += 1;
      state.index += 1;
      continue;
    }
    if (((character !== '\'') && (character !== '"')) && (character !== '`')) {
      state.index += 1;
      continue;
    }
    if (text[state.index + 1] === '/') {
      /**
       Literal text up to its closing quote, for the failure message.
       */
      const end = text.indexOf(character, state.index + 1,);
      matches.push({
        file,
        line: state.line,
        literal: text.slice(
          state.index,
          (end === (-1)) ? state.index + 2 : end + 1,
        ),
      },);
    }
    state.quote = character;
    state.index += 1;
  }
  return matches;
}

/**
 Collects production TypeScript files under one package source folder.

 @param directory - Folder to walk

 @returns Absolute paths of non-test source files

 @example
 ```ts
 const files = await productionSourceFiles(packageRoot);
 ```
 */
async function productionSourceFiles(directory: string,): Promise<string[]> {
  /**
   Relative paths of every TypeScript file under the package source folder.
   */
  const entries = await Array.fromAsync(glob('**/*.ts', { cwd: directory, },),);
  return entries
    .filter(function isProduction(name,) {
      return !name.endsWith('.test.ts',);
    },)
    .map(function toAbsolute(name,) {
      return join(
        directory,
        name,
      );
    },);
}

await describe({
  name: 'one-place address rule',
  concurrency: 1,
  children: [
    it({
      name: 'finds root-leading literals in a synthetic fixture',
      fn: async () => {
        expect(
          rootLiteralsIn({
            file: 'fixture.ts',
            text: "const href = '/search';\nconst src = `/dist/client/x.js`;",
          },),
        ).toEqual([
          { file: 'fixture.ts', line: 1, literal: "'/search'", },
          { file: 'fixture.ts', line: 2, literal: '`/dist/client/x.js`', },
        ],);
        expect(
          rootLiteralsIn({
            file: 'fixture.ts',
            text: withoutComments("const href = appPath('search');\n// const old = '/search';",),
          },),
        ).toEqual([],);
      },
    },),
    it({
      name: 'finds no production source of either Done package writing a root address by hand',
      fn: async () => {
        /**
         Per-package scan results with the file label and findings.
         */
        const perPackage = await Promise.all(
          PACKAGE_ROOTS.map(async function scanPackage(packageRoot,) {
            /**
             Production source files under this package.
             */
            const files = await productionSourceFiles(
              join(packageRoot, 'src',),
            );
            return await Promise.all(
              files.map(async function scanFile(file,) {
                /**
                 Package-relative path of this source file.
                 */
                const packageRelative = relative(packageRoot, file,)
                  .split('\\',)
                  .join('/',);
                if (packageRelative === ALLOWED_MODULE)
                  return { scanned: '', matches: [], };
                /**
                 Comment-blanked source text.
                 */
                const text = withoutComments(await readFile(file, 'utf8',),);
                /**
                 Repository-relative label used in failure messages.
                 */
                const label = relative(REPOSITORY_ROOT, file,);
                return {
                  scanned: label,
                  matches: rootLiteralsIn({ file: label, text, },),
                };
              },),
            );
          },),
        );
        /**
         Flat list of scanned files and root-leading literal findings.
         */
        const flat = perPackage.flat();
        /**
         Every production source file scanned, used to prove both packages ran.
         */
        const scanned = flat
          .map(function pathOf(entry,) {
            return entry.scanned;
          },)
          .filter(function nonEmpty(path,) {
            return path.length > 0;
          },);
        /**
         Root-leading literals found outside the address module.
         */
        const matches = flat.flatMap(function matchesOf(entry,) {
          return entry.matches;
        },);
        expect(scanned.length,).toBeGreaterThan(0,);
        expect(scanned.some(function fromApp(path,) {
          return path.startsWith('package/done/app/src/',);
        },),).toBe(true,);
        expect(scanned.some(function fromVariant(path,) {
          return path.startsWith('package/done/variant-postcss/src/',);
        },),).toBe(true,);
        expect(matches,).toEqual([],);
      },
    },),
  ],
},);
