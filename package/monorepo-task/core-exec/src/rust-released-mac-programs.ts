/**
 Which programs a release registry lists for the Mac, and the excuse rule that keeps a crate a released Mac program
 reaches without its macOS Clippy run.

 The registry is the only list of programs: a crate released for the Mac is one whose `githubRelease.builds` names a
 compiler target that holds `apple`.

 @module
 */

//region Constants

/**
 The registry of crate releases, whose `githubRelease.builds` names the programs released for the Mac.
 */
export const RELEASE_REGISTRY_PATH = 'package/crate-release/cli/releasable-crates.json';

/**
 What a compiler target that builds for the Mac holds.
 */
const MAC_TARGET_MARKER = 'apple';

/**
 The Cargo excuse kind for the macOS Clippy run.
 */
export const MAC_CLIPPY_EXCUSE_KIND = 'rust-macos-clippy';

//endregion Constants

//region What the registry says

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

//endregion What the registry says

//region The excuse rule and its refusal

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

//endregion The excuse rule and its refusal
