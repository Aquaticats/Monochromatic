/**
 Which kinds of tests a package needs, read from its manifests, its files and its own statement.

 - A package with code needs tests of its own (`PKG`).
 - A command (`bin`, `[[bin]]`, `src/main.rs`) needs a test that starts it (`VB1`).
 - A plugin or a server needs a test that uses the built file users get (`VB1`, `VUB`).
 - A web page needs a test in a browser (`VB5`).
 - Code that reads text of any length needs a test with large or hostile input (`RG2`, `STB`).

 The last cannot be read from a manifest. A package whose folder name says it reads text is taken to, and any other says
 so in its `package-kind.json`; one that does neither is not seen.

 @module
 */

import { posix, } from 'node:path';

import type { PackageFolder, } from './package-test-kinds-repository.ts';
import {
  isScript,
  isTestData,
  testLanguageByName,
} from './package-test-kinds-test-files.ts';

//region Shapes

/**
 The kinds of tests a package may need.
 */
export const TEST_KINDS = [
  'own-tests',
  'starts-the-command',
  'uses-the-built-file',
  'runs-in-a-browser',
  'large-or-hostile-input',
  'speed-test',
] as const;

/**
 One kind of test.
 */
export type TestKind = typeof TEST_KINDS[number];

/**
 One command a package ships, with the files a test starting it would name.
 */
export type PackageCommand = {
  /**
   The command's name.
   */
  readonly name: string;
  /**
   Paths of its entry, from the package folder: what the manifest names and, for a built file, its source.
   */
  readonly entries: readonly string[];
};

/**
 Extensions of the files that are code, besides TypeScript and JavaScript.
 */
const OTHER_CODE_EXTENSIONS: ReadonlySet<string> = new Set([
  '.rs',
  '.kt',
  '.java',
  '.py',
  '.sh',
  '.bash',
  '.fish',
  '.ps1',
  '.qml',
  '.c',
  '.cpp',
  '.go',
  '.swift',
  '.lua',
  '.slint',
],);

/**
 Folders inside a package whose files are not its code.
 */
const NOT_CODE_FOLDERS: ReadonlySet<string> = new Set([
  'LICENSES',
  'design',
  'doc',
  'dist',
],);

/**
 Words of a package's folder name that say it reads text of any length.
 */
const TEXT_READING_WORDS: ReadonlySet<string> = new Set([
  'css',
  'edit',
  'jsonc',
  'lint',
  'linter',
  'markdown',
  'parse',
  'parser',
  'regex',
  'scan',
  'scanner',
  'strings',
  'toml',
  'xml',
],);

/**
 Categories whose folder names speak of configuring or plugging into a tool that reads the text itself.
 */
const NOT_TEXT_READING_CATEGORIES: ReadonlySet<string> = new Set([
  'config',
  'oxlint-plugin',
],);

/**
 Dependencies that make a package serve requests.
 */
const SERVER_DEPENDENCIES: ReadonlySet<string> = new Set([
  '@modelcontextprotocol/sdk',
  '@monochromatic-dev/mcp-stdio',
  'actix-web',
  'axum',
  'express',
  'fastify',
  'h3',
  'hono',
  'koa',
  'rocket',
  'tiny_http',
  'warp',
],);

/**
 Files whose presence in a package with code makes it a plugin some program loads.
 */
const PLUGIN_MANIFESTS: readonly string[] = [
  '.claude-plugin/plugin.json',
  'META-INF/plugin.xml',
  'cordis.patch.yml',
  'kwin-script/metadata.json',
  'plasmoid/metadata.json',
  'wrangler.jsonc',
  'wrangler.toml',
];

/**
 How many path segments name a binary cargo finds as one file, `src/bin/<name>.rs`.
 */
const BINARY_FILE_SEGMENTS = 3;

/**
 How many path segments name a binary cargo finds as a folder, `src/bin/<name>/main.rs`.
 */
const BINARY_FOLDER_SEGMENTS = 4;

//endregion Shapes

//region Reading a package

/**
 A package's files as paths from its folder.

 @param entry - the package

 @returns each path

 @example
 ```ts
 ownPathsOf(entry); // ['BUILD', 'src/index.ts']
 ```
 */
export function ownPathsOf(entry: PackageFolder,): readonly string[] {
  return entry.files
    .map(function insideFolder(path,): string {
      return path.slice(entry.folder
        .length
        + 1,);
    },);
}

/**
 Whether a package holds code: a source that is not a test, a build configuration or a design or document page.

 @param entry - the package

 @returns true when it does

 @example
 ```ts
 hasCode(entry);
 ```
 */
export function hasCode(entry: PackageFolder,): boolean {
  return entry.files
    .some(function isCode(path,): boolean {
      /**
       The path inside the package.
       */
      const segments = path.slice(entry.folder
        .length
        + 1,)
        .split('/',);
      /**
       The file's own name.
       */
      const name = segments.at(-1,) ?? '';
      return (isScript(path,) || OTHER_CODE_EXTENSIONS.has(posix.extname(path,),))
        && (testLanguageByName(path,) === 'none')
        && (!isTestData(path,))
        && (!((segments.length === 1) && name.includes('.config.',)))
        && (!segments.slice(
          0,
          -1,
        )
          .some(function isNotCode(segment,): boolean {
            return NOT_CODE_FOLDERS.has(segment,);
          },));
    },);
}

/**
 The commands a package ships, each with the files a test starting it would name.

 @param entry - the package

 @returns one command per `bin` name or Rust binary

 @example
 ```ts
 commandsOf(entry); // [{ name: 'a', entries: ['src/cli.ts', 'dist/final/node/cli.mjs'] }]
 ```
 */
export function commandsOf(entry: PackageFolder,): readonly PackageCommand[] {
  /**
   The commands of `package.json`: the path it names, and the source of a built one or the build of a source one.
   */
  const fromNode = Object.entries(entry.node
    ?.bins
    ?? {},)
    .map(function scriptCommand([name, path,]: readonly [
      string,
      string,
    ],): {
      name: string;
      entries: readonly string[];
    } {
      /**
       The file name without its extension.
       */
      const stem = posix.basename(
        path,
        posix.extname(path,),
      );
      /**
       The path the published package names, when it names another.
       */
      const published = entry.node
        ?.publishedBins[name];
      return {
        name,
        entries: [
          path,
          ...(path.startsWith('dist/',) || path.startsWith('bundle/',)
            ? [
              `src/${stem}.ts`,
              `bin/${stem}.ts`,
            ]
            : [`dist/final/node/${stem}.mjs`,]),
          // The build writes the unpublished twin of a `.published.mjs` launcher beside it.
          ...(published === undefined
            ? []
            : [
              published,
              published.replace(
                '.published.',
                '.',
              ),
            ]),
        ],
      };
    },);
  /**
   The crate's manifest.
   */
  const { cargo, } = entry;
  if (cargo === undefined) return fromNode;
  /**
   The binaries declared, and those cargo finds.
   */
  const names = new Set([
    ...cargo.binaries
      .map(function nameOf(target,): string {
        return target.name;
      },),
    ...ownPathsOf(entry,)
      .flatMap(function foundBinary(path,): string[] {
        // A declared target already names this file.
        if ((!cargo.findsBinaries)
          || cargo.binaries
            .some(function declares(target,): boolean {
              return target.path === path;
            },)) return [];
        if ((path === 'src/main.rs') && (!cargo.binaries
          .some(function declaresMain(target,): boolean {
            return (target.path === '') || (target.path === path);
          },))) return [cargo.name,];
        /**
         The path's segments.
         */
        const segments = path.split('/',);
        return ((segments[0] === 'src') && (segments[1] === 'bin')
          && path.endsWith('.rs',)
          && ((segments.length === BINARY_FILE_SEGMENTS)
            || ((segments.length === BINARY_FOLDER_SEGMENTS) && (segments.at(-1,) === 'main.rs'))))
          ? [posix.basename(
            segments[2] ?? '',
            '.rs',
          ),]
          : [];
      },),
  ],);
  return [
    ...fromNode,
    ...[...names,].map(function crateCommand(name,): {
      name: string;
      entries: readonly string[];
    } {
      return {
        name,
        // A test that does not use `CARGO_BIN_EXE_` names the built binary by its path.
        entries: [
          `target/release/${name}`,
          `target/debug/${name}`,
        ],
      };
    },),
  ];
}

/**
 Whether a package with code is a plugin some program loads, or a server.

 @param entry - the package

 @returns true when a manifest, a dependency, its folder or its statement says so

 @example
 ```ts
 isPluginOrServer(entry);
 ```
 */
export function isPluginOrServer(entry: PackageFolder,): boolean {
  /**
   The category and the package's folder name.
   */
  const [, category = '', name = '',] = entry.folder
    .split('/',);
  /**
   Every dependency it runs with.
   */
  const dependencies = [
    ...(entry.node
      ?.dependencies
      ?? []),
    ...(entry.cargo
      ?.dependencies
      ?? []),
  ];
  /**
   Its own files, among which a plugin's manifest stands.
   */
  const paths = new Set(ownPathsOf(entry,),);
  return entry.statement
    .alsoIs
    .includes('plugin-or-server',)
    || ((entry.node
      ?.piExtensions
      .length
      ?? 0) > 0)
    || dependencies.includes('@oxlint/plugins',)
    || dependencies.some(function serves(dependency,): boolean {
      return SERVER_DEPENDENCIES.has(dependency,);
    },)
    || PLUGIN_MANIFESTS.some(function holds(manifest,): boolean {
      return paths.has(manifest,);
    },)
    || (category === 'codex-plugin')
    || (name === 'mcp')
    || name.endsWith('-mcp',);
}

/**
 Whether a package with code is a web page: it holds an HTML entry, a client build or a component source, or says so.

 @param entry - the package

 @returns true when it is

 @example
 ```ts
 isWebPage(entry);
 ```
 */
export function isWebPage(entry: PackageFolder,): boolean {
  return entry.statement
    .alsoIs
    .includes('web-page',)
    || ownPathsOf(entry,)
      .some(function isPageSource(path,): boolean {
        return (path === 'index.html') || (path === 'src/index.html')
          || (path === 'rolldown.client.config.ts')
          || (path.startsWith('src/',) && (path.endsWith('.astro',) || path.endsWith('.svelte',)
            || path.endsWith('.vue',)));
      },);
}

/**
 Whether a package reads text of any length, by its folder's name or its statement.

 @param entry - the package

 @returns true when it does

 @example
 ```ts
 readsText(entry);
 ```
 */
export function readsText(entry: PackageFolder,): boolean {
  /**
   The category and the package's folder name.
   */
  const [, category = '', name = '',] = entry.folder
    .split('/',);
  return entry.statement
    .alsoIs
    .includes('reads-text',)
    || ((!NOT_TEXT_READING_CATEGORIES.has(category,))
      && [
        ...category.split('-',),
        ...name.split('-',),
      ].some(function isReadingWord(word,): boolean {
        return TEXT_READING_WORDS.has(word,);
      },));
}

//endregion Reading a package
