/**
 The dependency graph a check's coverage follows: `workspace:*` entries in `package.json` files and `path =` entries in
 `Cargo.toml` files.

 A change to a package selects every check whose subject depends on it, so the plan follows both kinds of entry to their
 folder and closes the relation over the whole graph. This is bootstrapping code: it imports `node:` builtins only and
 scans text rather than parsing it with expressions, so a manifest from any branch costs one linear read.

 @module
 */

import { SelectionError, } from './ci-push-checks-error.ts';
import {
  folderOfPath,
  isFolderPath,
  PATH_SEPARATOR,
} from './ci-push-checks-paths.ts';
import {
  type Absence,
  present,
} from './ci-push-checks-types.ts';

//region Reading a manifest's declared folders

/**
 The dependency sections of a `package.json` whose entries are followed, because each one runs or ships with the package
 that declares it. `peerDependencies` stay out: a peer is the consumer's to install, and no code of the declaring package
 runs from it.
 */
const FOLLOWED_PACKAGE_SECTIONS: readonly string[] = [
  'dependencies',
  'devDependencies',
  'optionalDependencies',
];

/**
 The workspace protocol a followed entry must use.

 A catalog version or a range names a registry package, which no folder of this repository holds, so following it would
 select nothing and a changed folder would stop selecting its consumer.
 */
const WORKSPACE_PROTOCOL = 'workspace:';

/**
 The Cargo tables whose `path =` entries are followed, by name.

 `[lib]`, `[[bin]]`, `[[bench]]`, `[[test]]` and `[[example]]` hold a `path =` too, and it names a file inside the same
 crate rather than another crate, so only a table named here is read.
 */
const FOLLOWED_CARGO_TABLES: readonly string[] = [
  'dependencies',
  'dev-dependencies',
  'build-dependencies',
  'workspace.dependencies',
];

/**
 The Cargo tables a `target` block holds, which follow the same three names.
 */
const FOLLOWED_TARGET_TABLES: readonly string[] = [
  'dependencies',
  'dev-dependencies',
  'build-dependencies',
];

/**
 The dependency graph over the repository's package and crate folders.
 */
export type DependencyGraph = {
  /**
   The folder of every workspace package name, so a `workspace:*` entry reaches the folder it names.
   */
  readonly folderOfName: ReadonlyMap<string, string>;
  /**
   The folders each folder declares.
   */
  readonly declares: ReadonlyMap<string, readonly string[]>;
};

/**
 The name a `package.json` declares, when it declares one.

 @param text - one `package.json`'s text

 @returns the name, or an empty string for a manifest that declares none

 @throws {@link SelectionError} when the text is not JSON, because a manifest the checkout cannot read is not a manifest
 without dependencies

 @example
 ```ts
 nameOfPackageManifest('{"name":"@monochromatic-dev/logger-core"}'); // '@monochromatic-dev/logger-core'
 ```
 */
export function nameOfPackageManifest(text: string,): string {
  /**
   The manifest as a value, which is the only form a `package.json` is read in.
   */
  const manifest = parsedManifestOf(text,);
  if (!manifest.present) return '';
  if (((typeof manifest.value) !== 'object') || (manifest.value === null)) return '';
  /**
   The name this manifest declares, when it declares one as a string.
   */
  const {name} = manifest.value as { readonly name?: unknown; };
  return (typeof name) === 'string' ? name : '';
}

/**
 One `package.json` as a value.

 @param text - the manifest's text

 @returns the parsed value, or {@link NOTHING_FOUND} when the text holds none

 @throws {@link SelectionError} when the text is not JSON, because a manifest the checkout cannot read is not a manifest
 without dependencies

 @example
 ```ts
 parsedManifestOf('{}').present; // true
 ```
 */
function parsedManifestOf(text: string,): Absence<unknown> {
  try {
    return present<unknown>(JSON.parse(text,),);
  }
  catch (error) {
    throw new SelectionError(`a package.json is not JSON: ${String(error,)}`,);
  }
}

/**
 Whether one parsed value is a JSON object, which is the only shape a manifest's own fields are read from.

 @param value - the value a read answered

 @returns whether the value is an object with named fields

 @example
 ```ts
 isRecord({}); // true
 isRecord([]); // true, an array is an object with named fields
 isRecord('text'); // false
 ```
 */
function isRecord(value: unknown,): value is Readonly<Record<string, unknown>> {
  return ((typeof value) === 'object') && (value !== null);
}

/**
 Every `[section]` entry one `package.json` section names, as name and specifier pairs.

 @param manifest - the manifest as a parsed value

 @param section - the section's own name

 @returns each entry, in the order the manifest lists them

 @example
 ```ts
 entriesOfSection({ manifest: {}, section: 'dependencies' }); // []
 ```
 */
function entriesOfSection({
  manifest,
  section,
}: {
  readonly manifest: Record<string, unknown>;
  readonly section: string;
},): readonly {
  readonly name: string;
  readonly specifier: string
}[] {
  /**
   The section's own value, which a manifest may leave out entirely.
   */
  const entries = manifest[section];
  if (((typeof entries) !== 'object') || (entries === null)) return [];
  /**
   Each entry of that section, as far as it names a string specifier.
   */
  const read: {
    readonly name: string;
    readonly specifier: string
  }[] = [];
  for (const [name, specifier,] of Object.entries(entries,)) {
    if ((typeof specifier) !== 'string') continue;
    read.push({
      name,
      specifier,
    },);
  }
  return read;
}

/**
 The folders one `package.json` declares through its workspace entries.

 @param options - the manifest's parsed value, its folder, and the workspace names the tree declares

 @returns every declared folder, once each, in the order the sections and entries name them

 @example
 ```ts
 foldersOfPackageManifest({ manifest, from: 'package/logger/core.fuzz', folderOfName });
 ```
 */
/**
 The folders one `package.json` declares through its workspace entries.

 @param manifest - the manifest as a parsed value

 @param from - the folder the manifest sits in

 @param folderOfName - the folder each workspace package name belongs to

 @returns every declared folder, once each, in the order the sections and entries name them

 @example
 ```ts
 foldersOfPackageManifest({ manifest, from: 'package/logger/core.fuzz', folderOfName });
 ```
 */
export function foldersOfPackageManifest({
  manifest,
  from,
  folderOfName,
}: {
  readonly manifest: Readonly<Record<string, unknown>>;
  readonly from: string;
  readonly folderOfName: ReadonlyMap<string, string>;
},): readonly string[] {
  /**
   The declared folders, once each.
   */
  const folders = new Set<string>();
  for (const section of FOLLOWED_PACKAGE_SECTIONS) {
    for (const entry of entriesOfSection({
      manifest,
      section,
    },)) {
      if (!entry.specifier
        .startsWith(WORKSPACE_PROTOCOL,)) continue;
      /**
       The folder this entry names, when the workspace declares the name.
       */
      const folder = folderOfName.get(entry.name,);
      if ((folder === undefined) || (folder === from)) continue;
      folders.add(folder,);
    }
  }
  return [...folders,];
}

/**
 Every `path = "..."` entry of the Cargo tables the graph follows, as the manifest wrote it.

 @param text - one `Cargo.toml`'s text

 @returns each declared path and the crate folder that declares it

 @example
 ```ts
 cargoDependenciesOf({ text: '[dependencies]\nforbidden-regex = { path = "../core" }\n' });
 ```
 */
export function cargoDependenciesOf({
  text,
}: {
  readonly text: string;
},): readonly string[] {
  /**
   The declared paths, once each.
   */
  const declared: string[] = [];
  /**
   The Cargo table the current line sits in, with its brackets removed, or an empty string outside every table.
   */
  let table = '';
  for (const line of text.split('\n',)) {
    /**
     The line with its trailing comment removed, which is the form Cargo reads it in.
     */
    const trimmed = line.trim();
    if (trimmed === '') continue;
    if (trimmed.startsWith('[',)) {
      table = tableNameOf(trimmed,);
      continue;
    }
    if (!followsTable(table,)) continue;
    /**
     The `path = "..."` entry this line holds, when it holds one.
     */
    const entry = quotedValueAfter({
      line: trimmed,
      key: 'path',
    },);
    if (entry === '') continue;
    declared.push(entry,);
  }
  return declared;
}

/**
 The name a Cargo table header declares, with its brackets and any `target` prefix removed.

 @param header - one table header line, as `[dependencies.serde]` or `[[bin]]`

 @returns the table's own name, as `dependencies.serde` or `bin`

 @example
 ```ts
 tableNameOf('[target.\'cfg(unix)\'.dependencies]'); // 'dependencies'
 tableNameOf('[[bin]]'); // 'bin'
 ```
 */
function tableNameOf(header: string,): string {
  /**
   The header without its leading and trailing brackets.
   */
  const name = header.replaceAll(
    '[[',
    '',
  )
    .replaceAll(
    ']]',
    '',
    )
    .replaceAll(
    '[',
    '',
    )
    .replaceAll(
    ']',
    '',
    )
    .trim();
  /**
   The table's name with a `target` block's condition removed, which has no bearing on whether the table is followed.
   */
  const targetAt = name.indexOf('target.',);
  if (targetAt !== 0) return name;
  for (const target of FOLLOWED_TARGET_TABLES) {
    if (name.endsWith(`.${target}`,)) return target;
  }
  return name;
}

/**
 Whether one Cargo table's `path =` entries name other crates.

 @param table - a table's name, as `tableNameOf` writes it

 @returns whether the table's entries are dependencies

 @example
 ```ts
 followsTable('dependencies.forbidden-regex'); // true
 followsTable('lib'); // false
 ```
 */
function followsTable(table: string,): boolean {
  for (const followed of FOLLOWED_CARGO_TABLES) {
    if (table === followed) return true;
  }
  for (const followed of FOLLOWED_TARGET_TABLES) {
    if (table.startsWith(`${followed}.`,)) return true;
  }
  return false;
}

/**
 The quoted value after one key on one line, as a Cargo table writes `path = "../core"`.

 @param options - the line and the key to read

 @returns the quoted text, or an empty string when the line holds no such key with a quoted value

 @example
 ```ts
 quotedValueAfter({ line: 'a = { path = "../core", version = "1" }', key: 'path' }); // '../core'
 ```
 */
/**
 The quoted value after one key on one line, as a Cargo table writes `path = "../core"`.

 @param line - the manifest line the value is read from

 @param key - the Cargo key whose quoted value is read

 @returns the quoted text, or an empty string when the line holds no such key with a quoted value

 @example
 ```ts
 quotedValueAfter({ line: 'a = { path = "../core", version = "1" }', key: 'path' }); // '../core'
 ```
 */
function quotedValueAfter({
  line,
  key,
}: {
  readonly line: string;
  readonly key: string;
},): string {
  /**
   Where the key's own name stands on this line.
   */
  const keyAt = line.indexOf(`${key} =`,);
  if (keyAt === (-1)) return '';
  /**
   Where the quoted value opens, after that key.
   */
  const opensAt = line.indexOf(
    '"',
    keyAt + key.length,
  );
  if (opensAt === (-1)) return '';
  /**
   Where the quoted value closes.
   */
  const closesAt = line.indexOf(
    '"',
    opensAt + 1,
  );
  if (closesAt === (-1)) return '';
  return line.slice(
    opensAt + 1,
    closesAt,
  );
}

//endregion Reading a manifest's declared folders

//region Building the graph

/**
 One manifest file the tree holds, as the reader names it.

 The reader is `git ls-tree`, so the set is the tree's own and never a folder walk that could pass a generated file.
 */
export type ManifestFile = {
  /**
   The repository-relative path of the manifest file.
   */
  readonly path: string;
  /**
   The manifest's text, as the commit holds it.
   */
  readonly text: string;
};

/**
 The folder a Cargo dependency's `path = "..."` entry names, from the crate folder that declares it.

 @param options - the crate folder and the entry's own text

 @returns the named folder, or an empty string when it leaves the repository or names no package folder

 @example
 ```ts
 cargoFolderOf({ from: 'package/forbidden-strings/cli', entry: '../../forbidden-strings/core' });
 // 'package/forbidden-strings/core'
 ```
 */
/**
 The folder a Cargo dependency's `path = "..."` entry names, from the crate folder that declares it.

 @param from - the folder the manifest sits in

 @param entry - the path text a manifest wrote

 @returns the named folder, or an empty string when it leaves the repository or names no package folder

 @example
 ```ts
 cargoFolderOf({ from: 'package/forbidden-strings/cli', entry: '../../forbidden-strings/core' });
 // 'package/forbidden-strings/core'
 ```
 */
export function cargoFolderOf({
  from,
  entry,
}: {
  readonly from: string;
  readonly entry: string;
},): string {
  /**
   The named folder's parts, starting from the crate folder that declared it.
   */
  const parts: string[] = from.split(PATH_SEPARATOR,);
  for (const part of entry.split(PATH_SEPARATOR,)) {
    if ((part === '') || (part === '.')) continue;
    if (part === '..') {
      if (parts.length === 0) return '';
      parts.pop();
      continue;
    }
    parts.push(part,);
  }
  /**
   The resolved path, which only a `package/<category>/<name>` folder can be a node of the graph.
   */
  const resolved = parts.join(PATH_SEPARATOR,);
  return isFolderPath(resolved,) ? resolved : '';
}

/**
 One manifest, with the kind of file it is and the folder that holds it.
 */
type ReadManifest = {
  /**
   The `package/<category>/<name>` folder the manifest sits in.
   */
  readonly from: string;
  /**
   Whether the manifest is a `package.json` or a `Cargo.toml`.
   */
  readonly cargo: boolean;
  /**
   The manifest's text.
   */
  readonly text: string;
};

/**
 Every manifest the tree holds, with the folder each sits in.

 @param manifestFiles - every `package.json` and `Cargo.toml` path the tree holds, with its text

 @returns each manifest a graph node can be read from, with its folder

 @example
 ```ts
 readManifestsOf([{ path: 'package/logger/core/package.json', text: '{}' }]);
 ```
 */
function readManifestsOf(manifestFiles: readonly ManifestFile[],): readonly ReadManifest[] {
  /**
   Each manifest, as far as it sits in a package folder.
   */
  const read: ReadManifest[] = [];
  for (const manifest of manifestFiles) {
    /**
     The folder this manifest sits in, which is the graph's node.
     */
    const folder = folderOfPath(manifest.path,);
    if (!folder.present) continue;
    read.push({
      from: folder.value,
      cargo: !manifest.path
        .endsWith('/package.json',),
      text: manifest.text,
    },);
  }
  return read;
}

/**
 The dependency graph over every package and crate manifest the tree holds.

 @param manifestFiles - every `package.json` and `Cargo.toml` path the tree holds, with its text

 @returns the workspace names and the declared folders, which the coverage of a check is closed over

 @throws {@link SelectionError} when two manifests declare one workspace name, because a `workspace:*` entry would then
 reach whichever was read last

 @example
 ```ts
 const graph = manifestGraphOf([{ path: 'package/logger/core/package.json', text },]);
 ```
 */
export function manifestGraphOf(manifestFiles: readonly ManifestFile[],): DependencyGraph {
  /**
   Every manifest, as far as it sits in a package folder.
   */
  const manifests = readManifestsOf(manifestFiles,);
  /**
   The folder of every workspace package name, which a `workspace:*` entry resolves through.
   */
  const folderOfName = new Map<string, string>();
  for (const manifest of manifests) {
    if (manifest.cargo) continue;
    /**
     The name this manifest declares, or an empty string when it declares none.
     */
    const name = nameOfPackageManifest(manifest.text,);
    if (name === '') continue;
    /**
     The folder already declared for this name, which makes the entry ambiguous.
     */
    const declared = folderOfName.get(name,);
    if ((declared !== undefined) && (declared !== manifest.from)) {
      throw new SelectionError(`Two folders declare the workspace name ${name}: ${declared} and ${manifest.from}`,);
    }
    folderOfName.set(
      name,
      manifest.from,
    );
  }
  /**
   Every folder's declarations, once each.
   */
  const declares = new Map<string, readonly string[]>();
  for (const manifest of manifests) {
    for (const folder of declaresOf({
      manifest,
      folderOfName,
    },)) {
      /**
       The declarations this folder already holds, which a second entry is added to.
       */
      const held = declares.get(manifest.from,) ?? [];
      declares.set(
        manifest.from,
        [...new Set([
          ...held,
          folder,
        ],),],
      );
    }
  }
  return {
    folderOfName,
    declares,
  };
}

/**
 The folders one manifest declares.

 @param options - the manifest and the workspace names the tree declares

 @returns each declared folder, in the order the manifest names them

 @example
 ```ts
 declaresOf({ manifest, folderOfName });
 ```
 */
/**
 The folders one manifest declares.

 @param manifest - the manifest as a parsed value

 @param folderOfName - the folder each workspace package name belongs to

 @returns each declared folder, in the order the manifest names them

 @example
 ```ts
 declaresOf({ manifest, folderOfName });
 ```
 */
function declaresOf({
  manifest,
  folderOfName,
}: {
  readonly manifest: ReadManifest;
  readonly folderOfName: ReadonlyMap<string, string>;
},): readonly string[] {
  if (!manifest.cargo) {
    /**
     The manifest as a value, which its sections are read from.
     */
    const parsed = parsedManifestOf(manifest.text,);
    if (!parsed.present) return [];
    if (!isRecord(parsed.value,)) return [];
    return foldersOfPackageManifest({
      manifest: parsed.value,
      from: manifest.from,
      folderOfName,
    },);
  }
  /**
   Each folder this crate's path entries name, as far as they name a package folder.
   */
  const folders: string[] = [];
  for (const entry of cargoDependenciesOf({ text: manifest.text, },)) {
    /**
     The declared folder, resolved from the crate folder that declares it.
     */
    const folder = cargoFolderOf({
      from: manifest.from,
      entry,
    },);
    if (folder !== '') folders.push(folder,);
  }
  return [...new Set(folders,),];
}

//endregion Building the graph

//region Closing a check's coverage

/**
 Every folder a check reads: the folders it names and every folder those declare, closed over the whole graph.

 @param options - the folders the check names and the graph its coverage closes over

 @returns every folder the check depends on, once each

 @example
 ```ts
 coveredFoldersOf({ subjects: ['package/logger/core.fuzz'], graph }); // ['package/logger/core.fuzz', 'package/logger/core']
 ```
 */
/**
 Every folder a check reads: the folders it names and every folder those declare, closed over the whole graph.

 @param subjects - the folders the check itself names

 @param graph - the dependency graph the coverage closes over

 @returns every folder the check depends on, once each

 @example
 ```ts
 coveredFoldersOf({ subjects: ['package/logger/core.fuzz'], graph }); // ['package/logger/core.fuzz', 'package/logger/core']
 ```
 */
export function coveredFoldersOf({
  subjects,
  graph,
}: {
  readonly subjects: readonly string[];
  readonly graph: DependencyGraph;
},): readonly string[] {
  /**
   The folders reached so far.
   */
  const reached = new Set<string>();
  /**
   The folders still to follow.
   */
  const pending: string[] = [...subjects,];
  while (pending.length > 0) {
    /**
     The folder at the top of the stack, taken off so it is never followed twice.
     */
    const folder = pending.pop();
    if (folder === undefined) break;
    if (reached.has(folder,)) continue;
    reached.add(folder,);
    for (const declared of graph.declares
      .get(folder,)
      ?? []) pending.push(declared,);
  }
  return [...reached,];
}

//endregion Closing a check's coverage
