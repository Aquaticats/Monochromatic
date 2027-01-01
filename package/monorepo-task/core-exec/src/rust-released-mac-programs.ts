/**
 Which path crates the programs a release registry lists for the Mac reach for that system, read from the answer of
 `cargo metadata` handed in, and the excuses that still keep one of them from its macOS Clippy run.

 The registry is the only list of programs: a crate released for the Mac is one whose `githubRelease.builds` names a
 compiler target that holds `apple`. The metadata is read with `--filter-platform aarch64-apple-darwin`, so a dependency
 under a `cfg` that leaves the Mac out is not there, and an edge whose kinds are all `dev` is a test's alone. Only packages
 with a local manifest under `package/` are crates the Rust lint job lints.

 Imports only `node:` builtins, because the check chooser and the job run it with the runner's own Node.

 @module
 */

import {
  dirname,
  relative,
  resolve,
  sep,
} from 'node:path';

//region Constants

/**
 The registry of crate releases, whose `githubRelease.builds` names the programs released for the Mac.
 */
export const RELEASE_REGISTRY_PATH = 'package/crate-release/cli/releasable-crates.json';

/**
 The folder every crate this repository lints sits under.
 */
const PACKAGE_FOLDER = 'package/';

/**
 What a compiler target that builds for the Mac holds.
 */
const MAC_TARGET_MARKER = 'apple';

/**
 The Cargo dependency kind that marks an edge only tests use.
 */
const TEST_DEPENDENCY_KIND = 'dev';

//endregion Constants

//region What the registry and the metadata say

/**
 One released program's way to a path crate it reaches for the Mac.
 */
export type ReleasedMacReachEntry = {
  /**
   The released program's folder.
   */
  readonly program: string;
  /**
   The crate folders on a shortest way from the program to the crate, the program and the crate included.
   */
  readonly way: readonly string[];
};

/**
 Each path crate the released Mac programs reach, by its folder.
 */
export type ReleasedMacReach = ReadonlyMap<string, ReleasedMacReachEntry>;

/**
 Whether a parsed value is an object with named fields.

 @param value - the parsed value

 @returns true for a plain object

 @example
 ```ts
 isFields({}); // true
 ```
 */
function isFields(value: unknown,): value is Readonly<Record<string, unknown>> {
  return ((typeof value) === 'object') && (value !== null)
    && (!Array.isArray(value,));
}

/**
 The folders of the programs a release registry lists for the Mac.

 @param text - the registry's text, or an empty string for a checkout without one

 @returns the program folders, ordered and once each

 @throws SyntaxError when the text is not JSON

 @example
 ```ts
 releasedProgramFoldersOf({ text: '{}' }); // []
 ```
 */
export function releasedProgramFoldersOf({ text, }: { readonly text: string; },): readonly string[] {
  if (text.trim() === '') return [];
  /**
   The registry as a value.
   */
  const registry: unknown = JSON.parse(text,);
  if (!isFields(registry,)) return [];
  /**
   The folders found so far.
   */
  const folders = new Set<string>();
  for (const entry of Object.values(registry,)) {
    if ((!isFields(entry,)) || (((typeof entry.crateDir) !== 'string'))) continue;
    /**
     The release's builds, when the registry lists any.
     */
    const release = entry.githubRelease;
    if ((!isFields(release,)) || (!isFields(release.builds))) continue;
    if (!Object.keys(release.builds,)
      .some(function isMac(target: string,): boolean {
        return target.includes(MAC_TARGET_MARKER,);
      },)) continue;
    folders.add(entry.crateDir,);
  }
  return [...folders,].toSorted();
}

/**
 The crate folder of one package's manifest, or an empty string when the manifest lies outside the checkout or outside
 `package/`.

 @param manifestPath - the package's `manifest_path` as Cargo printed it

 @param repoRoot - the checkout root

 @returns the crate folder with forward slashes, or an empty string

 @example
 ```ts
 localCrateFolderOf({ manifestPath: '/repo/package/a/b/Cargo.toml', repoRoot: '/repo' }); // 'package/a/b'
 ```
 */
function localCrateFolderOf({
  manifestPath,
  repoRoot,
}: {
  readonly manifestPath: string;
  readonly repoRoot: string;
},): string {
  /**
   The manifest's folder from the checkout root, with forward slashes.
   */
  const folder = relative(
    resolve(repoRoot,),
    dirname(resolve(manifestPath,),),
  )
    .split(sep,)
    .join('/',);
  return folder.startsWith(PACKAGE_FOLDER,) ? folder : '';
}

/**
 The packages of one `cargo metadata` answer whose manifests lie in this checkout, by the package identifier.

 @param metadata - the parsed metadata document

 @param repoRoot - the checkout root

 @returns the package identifier to crate folder, and each crate folder to identifier

 @throws Error when the document holds no packages list

 @example
 ```ts
 localPackagesOf({ metadata: { packages: [] }, repoRoot: '/repo' });
 ```
 */
function localPackagesOf({
  metadata,
  repoRoot,
}: {
  readonly metadata: unknown;
  readonly repoRoot: string;
},): {
  readonly folderOfId: ReadonlyMap<string, string>;
  readonly idOfFolder: ReadonlyMap<string, string>;
} {
  if (!isFields(metadata,)) throw new Error('cargo metadata printed no metadata object',);
  if (!Array.isArray(metadata.packages,)) throw new Error('cargo metadata printed no packages list',);
  /**
   The local package folders by identifier.
   */
  const folderOfId = new Map<string, string>();
  /**
   The local package identifiers by folder.
   */
  const idOfFolder = new Map<string, string>();
  for (const entry of metadata.packages) {
    if (!isFields(entry,)) continue;
    if (((typeof entry.id) !== 'string') || ((typeof entry.manifest_path) !== 'string')) continue;
    /**
     Its folder in this checkout, or nothing when it lies outside.
     */
    const folder = localCrateFolderOf({
      manifestPath: entry.manifest_path,
      repoRoot,
    },);
    if (folder === '') continue;
    folderOfId.set(
      entry.id,
      folder,
    );
    idOfFolder.set(
      folder,
      entry.id,
    );
  }
  return {
    folderOfId,
    idOfFolder,
  };
}

/**
 The packages one package identifier reaches through edges that are not only tests, with a shortest way to each.

 @param metadata - the parsed metadata document

 @param startId - the released program's package identifier

 @param folderOfId - each local package's folder

 @returns each reached local crate's folder, with its way in crate folders

 @throws Error when the document holds no resolve graph

 @example
 ```ts
 reachedFromPackageIn({ metadata, startId, folderOfId });
 ```
 */
function reachedFromPackageIn({
  metadata,
  startId,
  folderOfId,
}: {
  readonly metadata: unknown;
  readonly startId: string;
  readonly folderOfId: ReadonlyMap<string, string>;
},): ReadonlyMap<string, readonly string[]> {
  if (!isFields(metadata,)) throw new Error('cargo metadata printed no metadata object',);
  /**
   The resolve graph.
   */
  const resolveGraph = metadata.resolve;
  if ((!isFields(resolveGraph,)) || (!Array.isArray(resolveGraph.nodes,))) {
    throw new Error('cargo metadata printed no resolve graph',);
  }
  /**
   Each package's package dependencies that are not only tests.
   */
  const edgesOf = new Map<string, readonly string[]>();
  for (const node of resolveGraph.nodes) {
    if ((!isFields(node,)) || (((typeof node.id) !== 'string'))) continue;
    /**
     The dependencies this node reaches through an edge that is not only tests.
     */
    const edges: string[] = [];
    if (Array.isArray(node.deps,)) {
      for (const dep of node.deps) {
        if ((!isFields(dep,)) || (((typeof dep.pkg) !== 'string'))) continue;
        /**
         The dependency kinds of this edge.
         */
        const kinds = Array.isArray(dep.dep_kinds) ? dep.dep_kinds : [];
        if ((kinds.length > 0) && kinds.every(function isTest(one: unknown,): boolean {
          return isFields(one,) && (one.kind === TEST_DEPENDENCY_KIND);
        },)) continue;
        edges.push(dep.pkg,);
      }
    }
    edgesOf.set(
      node.id,
      edges.toSorted(),
    );
  }
  /**
   The way to each reached identifier, kept as the chain of identifiers from the start.
   */
  const wayOf = new Map<string, readonly string[]>([
    [
      startId,
      [startId,],
    ],
  ],);
  /**
   The identifiers still to follow.
   */
  const pending = [startId,];
  while (pending.length > 0) {
    /**
     The next identifier in the queue.
     */
    const current = pending.shift();
    if (current === undefined) break;
    /**
     Its way from the start.
     */
    const way = wayOf.get(current,) ?? [];
    for (const next of edgesOf.get(current,) ?? []) {
      if (wayOf.has(next,)) continue;
      wayOf.set(
        next,
        [
          ...way,
          next,
        ],
      );
      pending.push(next,);
    }
  }
  /**
   The reached local crates, with the local crate folders of their way.
   */
  const reached = new Map<string, readonly string[]>();
  for (const [id, way,] of wayOf) {
    /**
     The local crate folder of this identifier, when it is one.
     */
    const folder = folderOfId.get(id,);
    if (folder === undefined) continue;
    reached.set(
      folder,
      way.flatMap(function folderOfStep(step: string,): readonly string[] {
        /**
         The local folder of the step.
         */
        const stepFolder = folderOfId.get(step,);
        return stepFolder === undefined ? [] : [stepFolder,];
      },),
    );
  }
  return reached;
}

/**
 Each path crate the release registry's Mac programs reach, read from the `cargo metadata` answer handed in for each.

 @param registryText - the release registry's text

 @param metadataByProgram - each released Mac program's parsed `cargo metadata` answer, by folder

 @param repoRoot - the checkout root the metadata's manifest paths lie under

 @returns each reached local crate's folder, with the first program in order that reaches it and its way

 @throws SyntaxError when the registry text is not JSON

 @throws Error when a program's metadata holds no packages or resolve graph

 @example
 ```ts
 releasedMacReachOf({ registryText: '{}', metadataByProgram: new Map(), repoRoot: process.cwd() });
 ```
 */
export function releasedMacReachOf({
  registryText,
  metadataByProgram,
  repoRoot,
}: {
  readonly registryText: string;
  readonly metadataByProgram: ReadonlyMap<string, unknown>;
  readonly repoRoot: string;
},): ReleasedMacReach {
  /**
   Each reached crate's program and way found so far.
   */
  const reach = new Map<string, ReleasedMacReachEntry>();
  for (const program of releasedProgramFoldersOf({ text: registryText, },)) {
    /**
     The metadata answer handed in for this program.
     */
    const metadata = metadataByProgram.get(program,);
    if (metadata === undefined) continue;
    /**
     The local packages of its metadata.
     */
    const {
      folderOfId,
      idOfFolder,
    } = localPackagesOf({
      metadata,
      repoRoot,
    },);
    /**
     The program's own package identifier.
     */
    const startId = idOfFolder.get(program,);
    if (startId === undefined) continue;
    for (const [folder, way,] of reachedFromPackageIn({
      metadata,
      startId,
      folderOfId,
    },)) {
      if (reach.has(folder,)) continue;
      reach.set(
        folder,
        {
          program,
          way,
        },
      );
    }
  }
  return reach;
}

/**
 Whether an excuse's words keep a reached crate without its macOS Clippy run, which only a C library that cannot be
 built for the Mac from Linux does.

 @param why - the excuse's words

 @returns whether it names a C library that cannot be built for the Mac from Linux

 @example
 ```ts
 excuseKeepsMacReach({ why: 'aws-lc-sys compiles C with Apple\'s compiler' }); // true
 ```
 */
export function excuseKeepsMacReach({ why, }: { readonly why: string; },): boolean {
  /**
   The excuse in lower case, so the words' case does not decide.
   */
  const words = why.toLowerCase();
  if (words.includes('compiles c',)) return true;
  if (!words.includes('c library',)) return false;
  return (words.includes('cannot be built',)) || (words.includes('cannot build',));
}

/**
 Why a reached crate's excuse is refused, naming the program, the way to the crate and both ways out.

 @param folder - the reached crate's folder

 @param excuseKind - the excuse list's kind for the system

 @param reach - the released program that reaches it and the way

 @param why - the excuse's words

 @returns the refusal

 @example
 ```ts
 macRefusalOf({ folder: 'package/a/core', excuseKind: 'rust-macos-clippy', reach: { program: 'package/b/cli', way: ['package/b/cli', 'package/a/core'] }, why: 'no program for macOS uses it' });
 ```
 */
export function macRefusalOf({
  folder,
  excuseKind,
  reach,
  why,
}: {
  readonly folder: string;
  readonly excuseKind: string;
  readonly reach: ReleasedMacReachEntry;
  readonly why: string;
},): string {
  /**
   The crate folders of the way.
   */
  const wayParts = reach.way;
  /**
   The way written with arrows.
   */
  const way = wayParts.join(' -> ',);
  return `${folder} is reached for macOS by the released program ${reach.program} through ${way}, so its ${excuseKind} excuse "${why}" does not hold; move the dependency under [target.'cfg(target_os = "linux")'.dependencies] or make the crate compile for the Mac`;
}

//endregion What the registry and the metadata say
