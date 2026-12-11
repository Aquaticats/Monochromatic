/**
 The files a move reads for rewriting, the source root's other entries when its level goes, and the difference between a
 file's two texts.
 */

import {
  existsSync,
} from 'node:fs';
import {
  readdir,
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
  THIS_TOOLS_OWN_FILE_STEM,
} from './native-source-folder-move-types.ts';

/**
 Every entry under the source root's folder that this move does not place, with the path it moves to.

 The level take renames every file, link and other entry of the source root's folder one level up, because the crate
 root's modules stand directly under `src/` once the level goes.

 @param options - the crate's root, the source root's path under `src/` and the placements the move writes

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

 @param options - the folder to walk and, for a nested call, the path of that folder under the one the walk started at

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
  readonly below?: string | undefined;
},): Promise<readonly string[]> {
  const entries = await readdir(
    folder,
    { withFileTypes: true, },
  );
  /**
   Every entry's own path, and what each folder below holds.
   */
  const paths: string[] = [];
  for (const entry of entries) {
    const path: string = below === '' ? entry.name : `${below}/${entry.name}`;
    if (entry.isDirectory()) {
      paths.push(...await everyEntryUnder({
        folder: join(
          folder,
          entry.name,
        ),
        below: path,
      },),);
      continue;
    }
    paths.push(path,);
  }
  return paths.toSorted();
}

/**
 Every file the rewrite reads: the crate's sources and ledgers, its two release documents, and the TypeScript and
 `mise.toml` paths of the folders that name sources.

 @param options - the move's options, which name the crate and the folders beside it

 @returns every file's absolute path, each once

 @example
 ```ts
 const paths = await filesToRewrite({ options });
 ```
 */
export async function filesToRewrite({ options, }: {
  readonly options: MoveOptions;
},): Promise<readonly string[]> {
  const { crateRoot, } = options;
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
   The TypeScript and `mise.toml` files of this package's harness folders.
   */
  const harness: string[] = [join(
    crateRoot,
    'mise.toml',
  ),];
  for (const folder of [
    'bin',
    'e2e',
  ]) {
    const root: string = join(
      crateRoot,
      folder,
    );
    if (!existsSync(root,)) continue;
    for (const path of await sourceTreeFiles({ root, },))
      if (path.endsWith('.ts',) || path.endsWith('.toml',)
        || ((folder === 'e2e') && path.endsWith('.md',))) harness.push(path,);
  }
  /**
   The same for every folder beside the crate that names this crate's sources, such as the fuzz drivers.
   */
  for (const beside of options.besideTheCrate ?? []) {
    if (!existsSync(beside,)) continue;
    for (const path of await sourceTreeFiles({ root: beside, },))
      if (path.endsWith('.ts',) || path.endsWith('.toml',)) harness.push(path,);
  }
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
  return [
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
  ].filter(function first(
    path,
    position,
    all
  ): boolean {
    return all.indexOf(path,) === position;
  },).filter(function notThisTool(path): boolean {
    /**
     The files of this tool itself, which the stem of its own family names: its whole source, whose TSDoc examples and
     ledger of the paths a move met are its own sentences rather than a program's references to the crate, and its own unit
     test file, whose fixture strings spell the folders and crate paths of the made-up crates its controls build. A move
     rewrites no path in any of them, and no string of one is a second spelling of a folder the move carries.
     */
    return !(path.startsWith(
      join(
        crateRoot,
        'bin',
        THIS_TOOLS_OWN_FILE_STEM,
      ),
    ) && path.endsWith('.ts',));
  },);
}

/**
 Whether one path is a file only tests compile, which the crate's layout rules never read as a module of the folder.

 A file whose own name ends `_tests.rs` or `_test.rs`, one named `tests.rs`, and one standing in a folder named `tests`
 are the four shapes the module tree leaves out (`package/linter/monochromatic-lint/src/layout_module_tree.rs`, its top
 doc).

 @param options - the file's path under the crate's root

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

 @param options - the file's text and its path under the crate's root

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
  return kept.join('\n',);
}
