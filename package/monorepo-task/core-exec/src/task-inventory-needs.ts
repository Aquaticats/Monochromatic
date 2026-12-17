/**
 Reads the repository scopes a task's text names as paths it reads and writes.

 @module
 */

import { hasTerm, } from './task-inventory-capabilities.ts';

/**
 Repository scope a path mention belongs to.
 */
export type PathScope = 'own-package' | 'other-package' | 'root' | 'outside-repository' | 'unknown';

/**
 One path the task text names.
 */
export type PathMention = {
  readonly path: string;
  readonly scope: PathScope;
  readonly evidence: string;
};

/**
 What a task's text says it reads and writes.
 */
export type IoInfo = {
  readonly reads: readonly PathMention[];
  readonly writes: readonly PathMention[];
  readonly readScopes: readonly PathScope[];
  readonly writeScopes: readonly PathScope[];
};

/**
 Root-level files whose names in task text mean the repository root.
 */
const ROOT_FILES = [
  'mise.toml',
  'package.json',
  'pnpm-workspace.yaml',
  'pnpm-lock.yaml',
  'tsconfig.json',
  'task.ts',
  'oxlint.config.ts',
  'dprint.json',
  'file-enforcer.config.jsonc',
  'chromapm.lock.json',
  'chromapm.plan.jsonc',
  'bunfig.toml',
  'clippy.toml',
  'rustfmt.toml',
  'rust-catalog.toml',
  'unit_test_exempt_packages.json',
  'playwright.Dockerfile',
] as const;

/**
 Package spec paths named by task text.
 */
// oxlint-disable-next-line no-restricted-syntax/no-regex -- why regex: task text names sibling packages as `//package/<cat>/<name>`; input-bound: one task body; backtracking-safety: fixed segments and one bounded character class.
const PACKAGE_SPEC = /\/\/package\/[A-Za-z0-9._-]+\/[A-Za-z0-9._-]+/gu;

/**
 Bare package paths named by task text.
 */
// oxlint-disable-next-line no-restricted-syntax/no-regex -- why regex: task text names sibling packages as `package/<cat>/<name>`; input-bound: one task body; backtracking-safety: fixed segments and one bounded character class.
const PACKAGE_PATH = /(?<!\/)package\/[A-Za-z0-9._-]+\/[A-Za-z0-9._-]+/gu;

/**
 Absolute and home paths that name places outside the repository.
 */
// oxlint-disable-next-line no-restricted-syntax/no-regex -- why regex: absolute and home paths name places outside the repository; input-bound: one task body; backtracking-safety: fixed prefixes and one bounded path class.
const OUTSIDE_PATH = /(?:~\/|\$\{?HOME\}?\/|\/(?:home|tmp|var|etc|usr|opt|dev|proc|sys|run|mnt|media|Volumes)(?:\/[A-Za-z0-9._/-]*)?)(?![A-Za-z0-9._-])/gu;

/**
 Parent relative paths that escape a package.
 */
// oxlint-disable-next-line no-restricted-syntax/no-regex -- why regex: parent relative paths escape a package; input-bound: one task body; backtracking-safety: one repeated fixed two-byte prefix and bounded path class.
const PARENT_PATH = /(?:\.\.\/)+[A-Za-z0-9._/-]*/gu;

/**
 Node fs write calls that name their written path as the first string.
 */
// oxlint-disable-next-line no-restricted-syntax/no-regex -- why regex: Node fs write calls name their written path as the first string; input-bound: one task body; backtracking-safety: fixed method alternation and one bounded non-quote class.
const FS_WRITE = /['"]?(?:writeFileSync|writeFile|appendFileSync|mkdirSync|rmSync|unlinkSync|renameSync|cpSync|copyFileSync|createWriteStream)['"]?\s*\(\s*['"](?<path>[^'"]+)['"]/gu;

/**
 Output flags that name a written path in command words.
 */
// oxlint-disable-next-line no-restricted-syntax/no-regex -- why regex: output flags name a written path in command words; input-bound: one task body; backtracking-safety: fixed flag alternation and one bounded word class.
const OUTPUT_FLAG = /(?:^|\s)(?:-o|--out-dir|--outDir|--output|--pack-destination|--destination|--target-dir)[=\s]+(?<path>[^\s'"`;|&]+)/gu;

/**
 Shell redirections that name a written path.
 */
// oxlint-disable-next-line no-restricted-syntax/no-regex -- why regex: shell redirection names a written path; input-bound: one task body; backtracking-safety: fixed operators and one bounded path class.
const REDIRECT = /(?:^|\s)>>?\s*(?<path>[A-Za-z0-9._/{}$~-][^\s'"`;|&)<>]*)/gu;

/**
 Package segments in one package path.
 */
const PACKAGE_SEGMENTS = 3;

/**
 Classifies one text path against the task's own package.

 @param path - path as written
 
 @param packagePath - task's package path, absent for a root task

 @returns repository scope

 @example
 ```ts
 scopeOfPath({ path: 'package/demo/app/src/x.ts', packagePath: 'package/demo/app' }); // 'own-package'
 ```
 */
export function scopeOfPath({
  path,
  packagePath,
}: {
  readonly path: string;
  readonly packagePath?: string;
}): PathScope {
  /**
   The slashed value.
   */
  const slashed = path.replaceAll(
    '\\',
    '/',
  );
  /**
   The normalized value.
   */
  const normalized = slashed.startsWith('//',) ? slashed.slice(2,) : slashed;
  /**
   The home braced value.
   */
  const homeBraced = '$'.concat('{HOME}',);
  if (normalized.startsWith('~/',) || normalized.startsWith('$HOME',)
    || normalized.startsWith(homeBraced,)
    || (normalized.startsWith('/',) && (!normalized.startsWith('/package/',))))
    return 'outside-repository';
  if (normalized.startsWith('package/',)) {
    /**
     The found value.
     */
    const found = normalized.split('/',)
      .slice(
      0,
      PACKAGE_SEGMENTS,
      )
      .join('/',);
    if ((packagePath !== undefined) && (found === packagePath))
      return 'own-package';
    return 'other-package';
  }
  if (normalized.startsWith('..',) || normalized.includes('/../',)) {
    if (packagePath === undefined)
      return 'outside-repository';
    /**
     The depth value.
     */
    const depth = packagePath.split('/',)
      .length;
    /**
     The ups value.
     */
    const ups = normalized.split('/',)
      .filter(function parent(segment) { return segment === '..'; },)
      .length;
    return ups >= depth ? 'root' : 'own-package';
  }
  if ((ROOT_FILES as readonly string[]).includes(normalized,))
    return 'root';
  if (normalized.startsWith('./',) || (!normalized.includes('/',)))
    return packagePath === undefined ? 'root' : 'own-package';
  if (normalized.split('/',)[0] === '.git')
    return 'root';
  return packagePath === undefined ? 'root' : 'own-package';
}

/**
 Adds one path mention to a map unless the path is empty or already present.

 @param map - mention map being filled
 
 @param path - path text
 
 @param evidence - text that named the path
 
 @param packagePath - task's package path, absent for a root task
 */
function addPath({
  map,
  path,
  evidence,
  packagePath,
}: {
  readonly map: Map<string, PathMention>;
  readonly path: string;
  readonly evidence: string;
  readonly packagePath?: string;
}): void {
  if ((path === '') || (path === '../')
    || map.has(path,))
    return;
  /**
   The scope value.
   */
  const scope = scopeOfPath({
    path,
    ...(packagePath === undefined ? {} : { packagePath, }),
  },);
  map.set(
    path,
    {
      path,
      scope,
      evidence,
    },
  );
}

/**
 Extracts the paths a task text names as reads and writes.

 @param text - expanded task body and fields
 
 @param packagePath - task package path, absent for a root task
 
 @param shellRedirection - whether the task runs under a shell

 @returns path mentions and the scopes each access touches

 @example
 ```ts
 ioIn({ text: 'node src/index.ts', packagePath: 'package/demo/app', shellRedirection: false }).readScopes;
 ```
 */
export function ioIn({
  text,
  packagePath,
  shellRedirection,
}: {
  readonly text: string;
  readonly packagePath?: string;
  readonly shellRedirection: boolean;
}): IoInfo {
  /**
   The reads value.
   */
  const reads = new Map<string, PathMention>();
  /**
   The writes value.
   */
  const writes = new Map<string, PathMention>();
  for (const pattern of [
    PACKAGE_SPEC,
    PACKAGE_PATH,
    OUTSIDE_PATH,
    PARENT_PATH,
  ]) {
    for (let match = pattern.exec(text,); match !== null; match = pattern.exec(text,))
      addPath({
        map: reads,
        path: match[0],
        evidence: match[0],
        ...(packagePath === undefined ? {} : { packagePath, }),
      },);
  }
  /**
   The lower text value.
   */
  const lowerText = text.toLowerCase();
  for (const name of ROOT_FILES) {
    if (hasTerm({
      lowerText,
      term: name,
    },))
      addPath({
        map: reads,
        path: name,
        evidence: name,
        ...(packagePath === undefined ? {} : { packagePath, }),
      },);
  }
  /**
   The write patterns value.
   */
  const writePatterns = shellRedirection ? [
    FS_WRITE,
    OUTPUT_FLAG,
    REDIRECT,
  ] : [
    FS_WRITE,
    OUTPUT_FLAG,
  ];
  for (const pattern of writePatterns) {
    for (let match = pattern.exec(text,); match !== null; match = pattern.exec(text,)) {
      /**
       The path value.
       */
      const path = match.groups
        ?.path;
      if (path !== undefined)
        addPath({
          map: writes,
          path,
          evidence: match[0]
            .trim(),
          ...(packagePath === undefined ? {} : { packagePath, }),
        },);
    }
  }
  /**
   The read list value.
   */
  const readList = [...reads.values(),];
  /**
   The write list value.
   */
  const writeList = [...writes.values(),];
  /**
   The read scopes value.
   */
  const readScopes = new Set<PathScope>(readList.map(function scopeOf(entry) {
    return entry.scope;
  },),);
  readScopes.add(packagePath === undefined ? 'root' : 'own-package',);
  /**
   The write scopes value.
   */
  const writeScopes = new Set<PathScope>(writeList.map(function scopeOf(entry) {
    return entry.scope;
  },),);
  return {
    reads: readList,
    writes: writeList,
    readScopes: [...readScopes,].toSorted(),
    writeScopes: [...writeScopes,].toSorted(),
  };
}

/**
 Whether an outside path is a task input or output, not a runtime probe.

 @param path - outside path mention

 @returns whether the path matters for a Pants answer
 */
function mattersOutside({ path, }: { readonly path: string; },): boolean {
  return (!path.startsWith('/proc/',)) && (!path.startsWith('/sys/',));
}

/**
 Whether one task's reported paths require a Pants answer for places outside the repository.

 @param io - reads and writes found in text

 @returns whether an outside path is not just a runtime probe

 @example
 ```ts
 touchesOutsideRepository({ io }); // true for a task writing ~/.config/x
 ```
 */
export function touchesOutsideRepository({ io, }: { readonly io: IoInfo; },): boolean {
  /**
   The outside write value.
   */
  const outsideWrite = io.writes
    .some(function isOutside(entry) { return entry.scope === 'outside-repository'; },);
  /**
   The outside read value.
   */
  const outsideRead = io.reads
    .some(function isOutsideRead(entry) {
      return (entry.scope === 'outside-repository') && mattersOutside({ path: entry.path, },);
    },);
  return outsideWrite || outsideRead;
}
