/**
 The two names a source-folder move must not type: the program crate's name and the crate's own source root.

 The planning data spells every placement's crate in its own vocabulary (`doc/planning/cli-git-source-layout-groups.json`),
 and `layout-placement/the-libraries-the-split-lifts.json` names the crates that become packages of their own and the ones
 that fold into the program. The program crate is therefore the one crate name the placement data uses that neither list
 names: measured on 2026-12-08, the data uses nine crate names and the libraries file names nine, and the difference is
 the single name `cli`.

 The source root is read from the crate's own manifest: `Cargo.toml` gives the `[lib]` path and each `[[bin]]` path, and
 their one shared folder under `src/` is the root every source folder of a move stands under. Measured on 2026-12-08,
 `src/lib.rs` and `src/main.rs` share `src` itself, so the root is the empty text, and a move places each file directly
 under `src/`.

 A move that read either name from a constant would refuse a row the data places, or write a path the crate does not
 hold, as soon as the data or the manifest named something else.

 Unapproved and non-final: the owner declares completion.

 @module
 */

import {
  readFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
  relative,
} from 'node:path';

import {
  PlacementDataError,
  readPlacementData,
} from './native-source-folder-placement.ts';

export { underSourceRoot, } from './source-root-paths.ts';

/**
 What a move must know about the crate it moves, read from the data and the crate's own manifest.
 */
export interface SourceLayout {
  /** The program crate's name, as the placement data spells it, as in `cli`. */
  readonly programCrate: string;
  /** The source root's path under the crate's `src/`, as in `native`. */
  readonly sourceFolder: string;
  /** The crate's Rust edition, which the formatter is given, as in `2024`. */
  readonly edition: string;
}

/**
 What the libraries file names: the crates that become packages, and the ones that fold into the program.
 */
export interface LiftedCrates {
  /** The crates lifted into packages of their own, in the order of the lifts. */
  readonly lifted: readonly string[];
  /** The crates that fold into the program and become folders of it. */
  readonly folded: readonly string[];
}

/**
 What the data and the crate's manifest could not answer, which no retry of a later step mends.
 */
export class SourceLayoutError extends PlacementDataError {
  /**
   Names the file and the shape of it that this reading did not find.

   @param message - what is wrong with the data file or the manifest
   */
  public constructor(message: string,) {
    super(message,);
    this.name = 'SourceLayoutError';
  }
}

/**
 The crates the libraries file names, read from its two lists.

 @param path - the file, which is `layout-placement/the-libraries-the-split-lifts.json`

 @returns the lifted crates and the folded ones

 @throws SourceLayoutError when the file cannot be read or lacks a list this reading needs

 @example
 ```ts
 const crates = await readLiftedCrates({ path: 'layout-placement/the-libraries-the-split-lifts.json' });
 ```
 */
export async function readLiftedCrates({ path, }: {
  readonly path: string;
},): Promise<LiftedCrates> {
  /**
   The file's text, or the sentence naming the file that could not be read.
   */
  let text: string;
  try {
    text = await readFile(
      path,
      'utf8',
    );
  }
  catch (error) {
    throw new SourceLayoutError(`the libraries file '${path}' could not be read: ${(error as Error).message}`,);
  }
  const parsed: unknown = JSON.parse(text,);
  const lifted: unknown = (parsed as { readonly 'lifted, in the order of the lifts'?: unknown; })['lifted, in the order of the lifts'];
  const folded: unknown = (parsed as { readonly 'folded into the program'?: unknown; })['folded into the program'];
  return {
    lifted: namesOf({ value: lifted, path, list: 'lifted, in the order of the lifts', },),
    folded: namesOf({ value: folded, path, list: 'folded into the program', },),
  };
}

/**
 One list of crate names, read from the libraries file.

 @param options - the value read, the file it came from and the list's own name

 @returns the names the list holds

 @throws SourceLayoutError when the value is not a list of strings

 @example
 ```ts
 namesOf({ value: ['safe-file-saving'], path: 'lifts.json', list: 'folded into the program' });
 ```
 */
function namesOf({ value, path, list, }: {
  readonly value: unknown;
  readonly path: string;
  readonly list: string;
},): readonly string[] {
  if (!Array.isArray(value,) || !value.every(function isName(name: unknown): boolean {
    return typeof name === 'string';
  },)) {
    throw new SourceLayoutError(`the libraries file '${path}' holds no list of crate names under '${list}'`,);
  }
  return value as readonly string[];
}

/**
 The crate names the planning data spells, which are its rows' and its folders' own first words.

 @param options - the data's placements map and folder placement map, as they were read

 @returns each crate name once, in code unit order

 @example
 ```ts
 dataCrateNames({ placements, folderPlacement });
 ```
 */
export function dataCrateNames({ placements, folderPlacement, }: {
  readonly placements: ReadonlyMap<string, { readonly crate: string; }>;
  readonly folderPlacement: ReadonlyMap<string, readonly { readonly target: string; }[]>;
},): readonly string[] {
  /**
   The crate name each row and each folder target spells.
   */
  const names: Set<string> = new Set();
  for (const row of placements.values()) names.add(row.crate,);
  for (const targets of folderPlacement.values())
    for (const target of targets) {
      const slash: number = target.target.indexOf('/',);
      if (slash > 0) names.add(target.target.slice(
        0,
        slash,
      ),);
    }
  return [...names,].toSorted();
}

/**
 The program crate's name, which is the one crate name the data uses that the libraries file does not name.

 @param options - the names the data spells and the two lists of the libraries file

 @returns the program crate's name

 @throws SourceLayoutError when no name, or more than one, is the data's alone

 @example
 ```ts
 programCrate({ dataCrates: ['cli', 'safe-file-saving'], lifts: { lifted: [], folded: ['safe-file-saving'] } }); // 'cli'
 ```
 */
export function programCrate({ dataCrates, lifts, }: {
  readonly dataCrates: readonly string[];
  readonly lifts: LiftedCrates;
},): string {
  /**
   The names the libraries file gives, which the program's own name is not one of.
   */
  const named: ReadonlySet<string> = new Set([...lifts.lifted, ...lifts.folded,],);
  /**
   The crate names only the planning data holds.
   */
  const alone: readonly string[] = dataCrates.filter(function unnamed(crate): boolean {
    return !named.has(crate,);
  },);
  const one: string | undefined = alone[0];
  if (alone.length !== 1 || one === undefined) {
    throw new SourceLayoutError(
      `the planning data uses ${String(dataCrates.length,)} crate names (${dataCrates.join(', ')}) and the libraries file names ${String(named.size,)} (${[...named,].toSorted().join(', ')}): the program crate's name is the one name the libraries file does not, and this data leaves ${String(alone.length,)} (${alone.join(', ') || 'none'})`,
    );
  }
  return one;
}

/**
 The crate's manifest, as the source root and the edition are read from it.
 */
interface ManifestPaths {
  /** Each `[lib]` or `[[bin]]` path the manifest gives, as it stands in the file. */
  readonly paths: readonly string[];
  /** The edition the package declares. */
  readonly edition: string;
}

/**
 The paths and the edition a crate's `Cargo.toml` gives.

 @param text - the manifest's text

 @returns each section's path and the package's edition

 @example
 ```ts
 manifestPaths({ text: '[package]\nedition = "2024"\n[lib]\npath = "src/lib.rs"\n' });
 ```
 */
export function manifestPaths({ text, }: {
  readonly text: string;
},): ManifestPaths {
  /**
   The paths of the sections whose source root a move stands under, and the edition.
   */
  const paths: string[] = [];
  /**
   The section the reading is in, which decides whether a `path` line names a source root.
   */
  let section = '';
  /**
   The edition the package declares.
   */
  let edition = '';
  for (const line of text.split('\n',)) {
    const header: RegExpExecArray | null = /^\s*\[\[?([^\]]+)\]\]?\s*$/u.exec(line,);
    if (header !== null) {
      section = header[1] ?? '';
      continue;
    }
    const path: RegExpExecArray | null = /^\s*path\s*=\s*"([^"]+)"/u.exec(line,);
    if (path !== null && (section === 'lib' || section === 'bin')) {
      const found: string | undefined = path[1];
      if (found !== undefined) paths.push(found,);
      continue;
    }
    const declaredEdition: RegExpExecArray | null = /^\s*edition\s*=\s*"([^"]+)"/u.exec(line,);
    if (declaredEdition !== null) {
      const found: string | undefined = declaredEdition[1];
      if (found !== undefined) edition = found;
    }
  }
  return {
    paths,
    edition,
  };
}

/**
 The source root the manifest's `[lib]` and `[[bin]]` paths share, as a path under the crate's `src/`.

 A crate whose two paths stand at `src/lib.rs` and `src/main.rs` shares `src/` itself, which is the empty text: the
 crate split's target tree has no folder between `src/` and the program's folders, so a move reads that state as the
 empty source root rather than refusing it.

 @param paths - the manifest's paths, each as `Cargo.toml` writes it

 @returns the shared folder under `src/`, or the empty text when they stand at `src/` itself

 @throws SourceLayoutError when the manifest gives no path, a path outside `src/`, or two folders

 @example
 ```ts
 sourceFolder({ paths: ['src/native/lib.rs', 'src/native/main.rs'] }); // 'native'
 sourceFolder({ paths: ['src/lib.rs', 'src/main.rs'] }); // ''
 ```
 */
export function sourceFolder({ paths, }: {
  readonly paths: readonly string[];
},): string {
  if (paths.length === 0) {
    throw new SourceLayoutError('the crate\'s Cargo.toml gives no `[lib]` or `[[bin]]` path, so no source root is read',);
  }
  /**
   The folder under `src/` each path stands in.
   */
  const folders: readonly string[] = paths.map(function folderOf(path): string {
    const folder: string = dirname(path,);
    if (folder !== 'src' && !folder.startsWith('src/',)) {
      throw new SourceLayoutError(`the crate's Cargo.toml names '${path}', which stands outside 'src/', so the move cannot read a source root`,);
    }
    return relative(
      'src',
      folder,
    );
  },);
  const first: string | undefined = folders[0];
  if (folders.some(function other(folder): boolean {
    return folder !== first;
  },)) {
    throw new SourceLayoutError(`the crate's Cargo.toml names source roots in ${folders.length} folders (${[...new Set(folders,),].join(', ')}), so one move has no single source root`,);
  }
  if (first === undefined) {
    throw new SourceLayoutError('the crate\'s Cargo.toml names no source folder that one move could read',);
  }
  return first === '.' ? '' : first;
}

/**
 Reads the program crate's name, the crate's source root and its edition.

 @param options - the crate's root, the planning data's file and the libraries file

 @returns the two names a move must not type, and the edition it formats with

 @throws SourceLayoutError when the data, the libraries file or the manifest cannot answer

 @example
 ```ts
 const layout = await readSourceLayout({ crateRoot: '/repo/package/git-policy/cli', dataPath, liftsPath });
 ```
 */
export async function readSourceLayout({ crateRoot, dataPath, liftsPath, }: {
  readonly crateRoot: string;
  readonly dataPath: string;
  readonly liftsPath: string;
},): Promise<SourceLayout> {
  const data = await readPlacementData({ path: dataPath, },);
  const lifts: LiftedCrates = await readLiftedCrates({ path: liftsPath, },);
  const manifest: ManifestPaths = manifestPaths({
    text: await readFile(
      join(
        crateRoot,
        'Cargo.toml',
      ),
      'utf8',
    ),
  },);
  return {
    programCrate: programCrate({
      dataCrates: dataCrateNames({
        placements: data.placements,
        folderPlacement: data.folderPlacement,
      },),
      lifts,
    },),
    sourceFolder: sourceFolder({ paths: manifest.paths, },),
    edition: manifest.edition === '' ? '2021' : manifest.edition,
  };
}
