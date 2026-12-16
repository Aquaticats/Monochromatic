/**
 The files a move reads for rewriting, the source root's other entries when its level goes, and the difference between a
 file's two texts.
 */

import {
  readdir,
  stat,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';
import {
  sourceTreeFiles,
} from './source-tree-files.ts';
import {
  lineOf,
} from './native-source-folder-move-reading-the-target-blocks.ts';
import {
  type MovedPath,
  type MoveOptions,
  THE_FILE_KEYED_MOVERS_TEST_FILE,
  THIS_TOOLS_OWN_FILE_STEM,
} from './native-source-folder-move-types.ts';

/**
 Whether a folder stands at one path, read without following a link.

 @param path - the path a walk would start from

 @returns whether a folder stands there, which a path holding nothing or a file answers no to

 @example
 ```ts
 await aFolderStandsAt({ path: '/repo/package/git-policy/cli/bin' });
 ```
 */
async function aFolderStandsAt({ path, }: {
  readonly path: string;
},): Promise<boolean> {
  try {
    /**
     What the path itself is, without following a link.
     */
    const found = await stat(path,);
    return found.isDirectory();
  }
  catch (error) {
    if (Error.isError(error) && ('code' in error)
      && ((error.code === 'ENOENT') || (error.code === 'ENOTDIR'))) return false;
    throw error;
  }
}

/**
 The folders of this package whose TypeScript and `mise.toml` files name the crate's sources.
 */
const HARNESS_FOLDERS: readonly string[] = [
  'bin',
  'e2e',
];

/**
 The files one harness folder holds that a move reads.

 @param crateRoot - the crate's root

 @param folder - the folder's own name under the crate's root

 @returns each file's path a move reads, and none when the folder stands nowhere

 @example
 ```ts
 await harnessFilesOf({ crateRoot: '/repo/package/git-policy/cli', folder: 'bin' });
 ```
 */
async function harnessFilesOf({
  crateRoot,
  folder,
}: {
  readonly crateRoot: string;
  readonly folder: string;
},): Promise<readonly string[]> {
  /**
   The folder's own path under the crate's root.
   */
  const root: string = join(
    crateRoot,
    folder,
  );
  if (!await aFolderStandsAt({ path: root, },)) return [];
  /**
   Every file the folder holds, which the crate's sources name.
   */
  const files: readonly string[] = await sourceTreeFiles({ root, },);
  return files.filter(function isRead(path): boolean {
    return path.endsWith('.ts',) || path.endsWith('.toml',)
      || ((folder === 'e2e') && path.endsWith('.md',));
  },);
}

/**
 The TypeScript and `mise.toml` files of one folder that names the crate's sources.

 @param root - the folder's own path

 @returns each file's path a move reads, and none when the folder stands nowhere

 @example
 ```ts
 await sourceFilesOf({ root: '/repo/package/git-policy-cli-fuzz' });
 ```
 */
async function sourceFilesOf({ root, }: {
  readonly root: string;
},): Promise<readonly string[]> {
  if (!await aFolderStandsAt({ path: root, },)) return [];
  /**
   Every file the folder holds, which the crate's sources name.
   */
  const files: readonly string[] = await sourceTreeFiles({ root, },);
  return files.filter(function isRead(path): boolean {
    return path.endsWith('.ts',) || path.endsWith('.toml',);
  },);
}

/**
 Every entry under the source root's folder that this move does not place, with the path it moves to.

 The level take renames every file, link and other entry of the source root's folder one level up, because the crate
 root's modules stand directly under `src/` once the level goes.

 @param crateRoot - the crate's root

 @param sourceRoot - the source root's path under `src/`

 @param taken - the paths a placement or a link already carries, which the level's list leaves out

 @returns each entry's old path and its new one

 @example
 ```ts
 await levelMoves({ crateRoot, sourceRoot: 'native', placements });
 ```
 */
export async function levelMoves({
  crateRoot,
  sourceRoot,
  taken,
}: {
  readonly crateRoot: string;
  readonly sourceRoot: string;
  readonly taken: ReadonlySet<string>;
},): Promise<readonly MovedPath[]> {
  /**
   Each entry's own path under the source root's folder.
   */
  const entries: readonly string[] = await everyEntryUnder({
    folder: join(
      crateRoot,
      'src',
      sourceRoot,
    ),
  },);
  return entries.map(function oneLevelUp(path): MovedPath {
    return {
      from: `src/${sourceRoot}/${path}`,
      to: `src/${path}`,
    };
  },)
    .filter(function notAlreadyCarried(path): boolean {
      return !taken.has(path.from,);
    },);
}

/**
 Every entry below one folder, files, links and the rest alike, each once.

 @param folder - the folder to walk

 @param below - the path of that folder under the one the walk started at, which a nested call names

 @returns each entry's path under the folder the walk started at, in code unit order

 @example
 ```ts
 await everyEntryUnder({ folder: '/repo/package/git-policy/cli/src' });
 ```
 */
export async function everyEntryUnder({
  folder,
  below = '',
}: {
  readonly folder: string;
  readonly below?: string;
},): Promise<readonly string[]> {
  /**
   Every entry the folder holds, each read without following a link.
   */
  const entries = await readdir(
    folder,
    { withFileTypes: true, },
  );
  /**
   Every entry's own path, with what each folder below holds, read once for the folder.
   */
  const perEntry: readonly (readonly string[])[] = await Promise.all(entries.map(function pathsOf(entry): Promise<readonly string[]> {
    /**
     The entry's own path under the folder the walk started at.
     */
    const path: string = below === '' ? entry.name : `${below}/${entry.name}`;
    if (!entry.isDirectory()) return Promise.resolve([path,],);
    return everyEntryUnder({
      folder: join(
        folder,
        entry.name,
      ),
      below: path,
    },);
  },),);
  return perEntry.flat()
    .toSorted();
}

/**
 Every file the rewrite reads: the crate's sources and ledgers, its two release documents, and the TypeScript and
 `mise.toml` paths of the folders that name sources.

 @param crateRoot - the crate's own root, which names every folder this reading walks

 @param besideTheCrate - the folders beside the crate whose TypeScript and `mise.toml` name its sources

 @returns every file's absolute path, each once

 @example
 ```ts
 const paths = await filesToRewrite({ crateRoot: '/repo/package/git-policy/cli' });
 ```
 */
export async function filesToRewrite({
  crateRoot,
  besideTheCrate = [],
}: {
  readonly crateRoot: string;
  readonly besideTheCrate?: readonly string[];
},): Promise<readonly string[]> {
  /**
   The crate's own sources and the two lists beside them, walked once.
   */
  const own: readonly string[] = (await sourceTreeFiles({
    root: join(
      crateRoot,
      'src',
    ),
  },)).filter(function isRead(path): boolean {
    if (path.endsWith('items_nameable_from_outside_release.txt',)) return false;
    if (path.endsWith('.json',)) return !path.includes('/word_merge_corpus/',);
    return path.endsWith('.rs',) || path.endsWith('.txt',);
  },);
  /**
   The TypeScript and `mise.toml` files of this package's harness folders, and of every folder beside the crate that
   names this crate's sources, such as the fuzz drivers.
   */
  const harness: readonly string[] = [
    join(
      crateRoot,
      'mise.toml',
    ),
    ...(await Promise.all([
      ...HARNESS_FOLDERS.map(function filesOf(folder) {
        return harnessFilesOf({
          crateRoot,
          folder,
        },);
      },),
      ...besideTheCrate.map(function filesOf(beside) {
        return sourceFilesOf({ root: beside, },);
      },),
    ],)).flat(),
  ];
  /**
   The crate's own prose and data outside `src/`, which name source paths too: its two release documents, its design
   page, its Clippy configuration and its test image's recipe. A `.json` file under `src/` is one of these when it is not
   a fixture of another program's bytes.
   */
  const prose: readonly string[] = [
    join(
      crateRoot,
      'clippy.toml',
    ),
    join(
      crateRoot,
      'DESIGN.md',
    ),
    join(
      crateRoot,
      'native-test-base.Containerfile',
    ),
  ];
  /**
   Every path the rewrite reads, each as the walk and the crate's own documents name it.
   */
  const everyPath: readonly string[] = [
    ...own,
    ...harness,
    ...prose,
    join(
      crateRoot,
      'README.md',
    ),
    join(
      crateRoot,
      'SPEC.md',
    ),
    /**
     The manifest, whose `[lib]` and `[[test]]` `path` lines name the crate's root files and its test targets: a `path`
     line follows the file it names on every move, not only on the move that takes the source root's level.
     */
    join(
      crateRoot,
      'Cargo.toml',
    ),
    /**
     The file rule's list, whose `index-item` keys hold a source path and a `crate::` path alike, both of which a move
     rewrites. The folder rule's list is the move's own to write (`planAllowList`), so it is not read here.
     */
    join(
      crateRoot,
      'layout-allow-list',
      'file-rule.txt',
    ),
  ];
  /**
   Each path of the list once, in the order the walk found it.
   */
  const eachOnce: readonly string[] = [...new Set(everyPath,),];
  return eachOnce.filter(function notThisTool(path): boolean {
    /**
     The files of this tool itself, which the stem of its own family names: its whole source, whose TSDoc examples and
     ledger of the paths a move met are its own sentences rather than a program's references to the crate, and its own unit
     test file, whose fixture strings spell the folders and crate paths of the made-up crates its controls build. A move
     rewrites no path in any of them, and no string of one is a second spelling of a folder the move carries.
     */
    const ownStemPath = join(
      crateRoot,
      'bin',
      THIS_TOOLS_OWN_FILE_STEM,
    );
    /**
     The file-keyed mover's own unit test file under `bin`, left unrewritten for the same reason.
     */
    const fileKeyedTestPath = join(
      crateRoot,
      'bin',
      THE_FILE_KEYED_MOVERS_TEST_FILE,
    );
    return !((path.startsWith(ownStemPath,) && path.endsWith('.ts',)) || (path === fileKeyedTestPath));
  },);
}

/**
 Whether one path is a file only tests compile, which the crate's layout rules never read as a module of the folder.

 A file whose own name ends `_tests.rs` or `_test.rs`, one named `tests.rs`, and one standing in a folder named `tests`
 are the four shapes the module tree leaves out (`package/linter/monochromatic-lint/src/layout_module_tree.rs`, its top
 doc).

 @param path - the file's path under the crate's root

 @returns whether only tests compile the file

 @example
 ```ts
 isATestFile({ path: 'src/native/lock/index_lock_tests.rs' }); // true
 isATestFile({ path: 'src/native/lock/index_lock.rs' }); // false
 ```
 */
export function isATestFile({ path }: {
  readonly path: string;
},): boolean {
  /**
   The path's segments, the last of which is the file's own name.
   */
  const segments: readonly string[] = path.split('/',);
  /**
   The file's own name.
   */
  const name: string = segments.at(-1,) ?? '';
  if (name.endsWith('_tests.rs',) || name.endsWith('_test.rs',)
    || (name === 'tests.rs')) return true;
  return segments.slice(
    0,
    -1,
  )
    .includes('tests',);
}

/**
 The text of one file as the crate's layout rules read it: no test file at all, and no item `#[cfg(test)]` gates.

 The two layout rules read production code only (`package/linter/monochromatic-lint/src/layout_source_facts.rs`, its top
 doc): a file only tests compile is no module of the folder, and an item marked for test builds is skipped with
 everything inside it. A line an allow-list entry is written for must rest on a use that reading can see, so every proof
 and every folder-use reading a move makes goes through this text.

 @param text - the file's own text

 @param path - the file's path under the crate's root

 @returns the text the rules read, and empty for a file only tests compile

 @example
 ```ts
 productionTextOf({ text: 'pub fn a() {}\n#[cfg(test)]\nmod b;\n', path: 'src/native/lock/x.rs' }); // 'pub fn a() {}\n'
 ```
 */
export function productionTextOf({
  text,
  path
}: {
  readonly text: string;
  readonly path: string;
},): string {
  if (isATestFile({ path, },)) return '';
  /**
   The lines the rules read, in the file's own order.
   */
  const kept: string[] = [];
  /**
   The file's lines, and the position the walk stands at.
   */
  const lines: readonly string[] = text.split('\n',);
  /**
   The position the walk stands at, which every dropped item moves past.
   */
  let at = 0;
  while (at < lines.length) {
    /**
     The line's own text, without the spaces in front of it.
     */
    const line: string = lineOf({
      lines,
      position: at,
    },)
      .trim();
    if (!line.startsWith('#[cfg(test)]',)) {
      kept.push(lineOf({
        lines,
        position: at,
      },),);
      at += 1;
      continue;
    }
    at += 1;
    /**
     The attributes that stand between the gate and the item it gates, on lines of their own.
     */
    while ((at < lines.length)
      && lineOf({
        lines,
        position: at,
      },)
        .trim()
        .startsWith('#[',)
      && (!lineOf({
        lines,
        position: at,
      },)
        .includes('{',))
      && (!lineOf({
        lines,
        position: at,
      },)
        .includes(';',))) at += 1;
    if (at >= lines.length) break;
    /**
     The item's first line, which the walk drops with its body.
     */
    at += 1;
    /**
     How many braces stand open inside the item's body, which a `use` or a `mod` line never opens.
     */
    let open: number = 0;
    /**
     The line the walk reads, which the item's closing brace ends.
     */
    let scanned: number = at - 1;
    while (scanned < lines.length) {
      for (const character of lineOf({
        lines,
        position: scanned,
      },)) {
        if (character === '{') open += 1;
        if (character === '}') open -= 1;
      }
      if (open <= 0) break;
      scanned += 1;
    }
    at = Math.max(
      at,
      scanned + 1,
    );
  }
  /**
   The text the rules read, with every test-only item dropped.
   */
  const read: string = kept.join('\n',);
  return read;
}
