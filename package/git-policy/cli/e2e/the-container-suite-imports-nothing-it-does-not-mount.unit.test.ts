/**
 The files the container's end-to-end suite imports are files that container mounts.

 What:
  `bin/e2e-native-container.ts` starts the suite's consumer as `node /fixture/e2e/concurrent-e2e-consumer.ts`, and of
  this repository it mounts two folders and nothing else: this one at `/fixture/e2e`, and `package/caught-value/core` at
  `/fixture/caught-value`, which the suite's image links at `/node_modules/@monochromatic-dev/caught-value-core`
  (`e2e/concurrent-commits.Containerfile`). This control walks the import closure of `concurrent-e2e-consumer.ts` and
  holds every edge to a file under one of those two folders, every bare specifier to a `node:` builtin or to the
  caught-value package, and every specifier to a file that stands.

 Why:
  The container has no other file of this repository, so an import that leaves the two folders ends the suite with
  `ERR_MODULE_NOT_FOUND` there and nowhere else: on this workstation the whole repository stands beside `e2e/`, so the
  same import resolves and every check here passes. Run 1 of this round put `e2e/hook-program-fixture.ts` on
  `../bin/stand-in-node-program-files-for-tests.ts`, one edge out of the mounted folder and one the container refused;
  the round's record is `doc/the-stand-in-programs-the-tests-write-2026-12-07.md`, "What the container's suite could not
  load". That import was needless as well, because the three programs that file writes are `.cjs` names, whose extension
  states the CommonJS module type under this package's `"type": "module"`.

 Why the walk starts at the consumer and not at the whole folder:
  the consumer is the one file the container starts, so its closure is exactly the set of files the container loads; a
  file beside it that it never imports is mounted and read by nothing there.

 Why a second case walks a fixture of its own:
  a control whose walk could never see an edge out of the mounts would pass every tree (`AGENTS.md` rule `QPC`). The
  fixture holds the three shapes a walk must find (a relative edge into `bin/`, a missing file, and a bare package that
  is not the caught-value one), so a walk that stopped resolving them goes red here rather than in a container's log.

 No container, image or network is reached: the walk reads this checkout's own files, and the fixture is a folder of
 this case's own under the account's scratch.

 Unapproved and non-final: the owner declares completion.

 @module
 */
import {
  mkdir,
  mkdtempDisposable,
  readFile,
  stat,
  writeFile,
} from 'node:fs/promises';
import { homedir, } from 'node:os';
import {
  dirname,
  join,
  relative,
  resolve,
  sep,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { isMissingPathError, } from '../bin/native-gate-paths.ts';

//region Where the container mounts this repository

/**
 This folder, which the container mounts at `/fixture/e2e`.
 */
const THIS_FOLDER: string = import.meta.dirname;

/**
 The package folder, one above this one.
 */
const THE_PACKAGE_FOLDER: string = resolve(
  THIS_FOLDER,
  '..',
);

/**
 The folder the container mounts at `/fixture/caught-value`: the caught-value package's source, which the suite's image
 links into `/node_modules` under this package's name.
 */
const CAUGHT_VALUE_FOLDER: string = resolve(
  THE_PACKAGE_FOLDER,
  '..',
  '..',
  'caught-value',
  'core',
);

/**
 The one package name a specifier of the suite may name, which the container answers from the mount above.
 */
const CAUGHT_VALUE_PACKAGE_NAME = '@monochromatic-dev/caught-value-core';

/**
 The file the container starts, whose import closure is what it loads.
 */
const THE_CONSUMER = join(
  THIS_FOLDER,
  'concurrent-e2e-consumer.ts',
);

/**
 The two folders a file the closure reaches may stand under.
 */
const THE_MOUNTS: readonly string[] = [
  THIS_FOLDER,
  CAUGHT_VALUE_FOLDER,
];

//endregion Where the container mounts this repository

//region Reading the specifiers one file holds

/**
 The patterns that name the module of a static import, a static export or a dynamic import.

 Each is one statement's own shape rather than a search for the word `import`: a comment that mentions an import is no
 import, and a statement may break across lines.
 */
const SPECIFIER_PATTERNS: readonly RegExp[] = [
  /^[ \t]*(?:import|export)\b[\s\S]{0,4000}?\bfrom\s*(['"])([^'"]+)\1/gm,
  /^[ \t]*import\s*(['"])([^'"]+)\1/gm,
  /\bimport\s*\(\s*(['"])([^'"]+)\1\s*\)/g,
];

/**
 Every module specifier the text of one file names, each once.

 @param text - the file's whole text

 @returns the specifiers, in the order the file names them

 @example
 ```ts
 importSpecifiersOf({ text: "import { a } from './b.ts';" }); // ['./b.ts']
 ```
 */
function importSpecifiersOf({ text }: { readonly text: string; },): readonly string[] {
  /**
   The specifiers found, in the order the patterns and the file name them.
   */
  const found: string[] = [];
  for (const pattern of SPECIFIER_PATTERNS)
    for (const match of text.matchAll(pattern)) {
      /**
       The specifier the statement names, which is the pattern's second group.
       */
      const specifier = match[2];
      if (specifier === undefined)
        continue;
      if (!found.includes(specifier,))
        found.push(specifier,);
    }
  return found;
}

/**
 The part of one subpath pattern before its star, which is the prefix a subpath is matched against.

 @param pattern - one key of a package's subpath map

 @returns the key's text before its star, or the whole key where it holds none

 @example
 ```ts
 prefixBeforeStar({ pattern: './ts/*' }); // './ts/'
 ```
 */
function prefixBeforeStar({ pattern }: { readonly pattern: string; },): string {
  /**
   The key's parts around its star, of which the first is the prefix.
   */
  const parts = pattern.split('*',);
  return parts[0] ?? pattern;
}

//endregion Reading the specifiers one file holds

//region One specifier, and the file it reaches

/**
 What one walk made of one import: the file it reached, or why no file lies there, and whether that file stands in a
 folder the container mounts.

 @param from - the file the import stands in

 @param specifier - the text the import names

 @param reached - the absolute path of the file the specifier reaches, or nothing when no file stands at it

 @param finding - what is wrong with the edge, or nothing when the container can load it
 */
type OneEdge = {
  /**
   The file the import stands in, as this walk names it.
   */
  readonly from: string;
  /**
   The specifier the file names.
   */
  readonly specifier: string;
  /**
   The file the specifier reaches, absent when no file stands at it.
   */
  readonly reached: string | undefined;
  /**
   What the container could not load, or nothing for an edge it loads.
   */
  readonly finding: string | undefined;
};

/**
 Whether one path stands inside one folder.

 @param path - the file's absolute path

 @param folder - the folder's absolute path

 @returns true when the folder is the file's folder or one of its parents

 @example
 ```ts
 standsUnder({ path: '/a/e2e/b.ts', folder: '/a/e2e' }); // true
 ```
 */
function standsUnder({ path, folder }: { readonly path: string; readonly folder: string; },): boolean {
  /**
   The file's path read from the folder, which begins with `..` for a file outside it.
   */
  const fromFolder = relative(
    folder,
    path,
  );
  return fromFolder === '' || (fromFolder !== '..' && !fromFolder.startsWith(`..${sep}`,));
}

/**
 The exports one package's `package.json` declares for its subpaths, which is what a bare specifier is read against.

 @param folder - the package's folder

 @returns one entry per subpath, its value the path it names, or empty text where the entry names an object

 @example
 ```ts
 await subpathExportsOf({ folder: '/repo/package/caught-value/core' });
 ```
 */
async function subpathExportsOf({ folder }: { readonly folder: string; },): Promise<Readonly<Record<string, string>>> {
  /**
   The package's own manifest, whose `exports` field is the producer's answer to a subpath.
   */
  const manifest = JSON.parse(await readFile(
    join(
      folder,
      'package.json',
    ),
    'utf8',
  ),) as { readonly exports?: unknown };
  /**
   The exports field as a record, absent when the manifest declares none.
   */
  const exported = manifest.exports;
  /**
   The subpaths, each read to the path it names where it names one string.
   */
  const subpaths: Record<string, string> = {};
  if ((typeof exported) === 'object' && exported !== null)
    for (const [subpath, value] of Object.entries(exported,))
      if ((typeof value) === 'string')
        subpaths[subpath] = value;
  return subpaths;
}

/**
 The file one bare specifier of the caught-value package reaches, read the way that package's own manifest declares it.

 @param specifier - the bare specifier the file names

 @returns the file's absolute path, or nothing when the package declares no such subpath

 @example
 ```ts
 await caughtValueFileOf({ specifier: '@monochromatic-dev/caught-value-core/ts' });
 ```
 */
async function caughtValueFileOf({ specifier }: { readonly specifier: string; },): Promise<string | undefined> {
  /**
   The subpath the specifier names, which is `./ts` for the package's TypeScript entry.
   */
  const subpath = `.${specifier.slice(CAUGHT_VALUE_PACKAGE_NAME.length,)}`;
  /**
   The subpaths the package declares, which is where its own manifest says each one stands.
   */
  const subpaths = await subpathExportsOf({ folder: CAUGHT_VALUE_FOLDER, },);
  /**
   The exact entry for this subpath, absent when only a wildcard answers it.
   */
  const exact: string | undefined = subpaths[subpath];
  if (exact !== undefined)
    return resolve(
      CAUGHT_VALUE_FOLDER,
      exact,
    );
  /**
   The wildcard entries whose pattern this subpath begins with, longest pattern first, which is the order a subpath map
   is read in.
   */
  const wildcards: readonly string[] = Object.keys(subpaths,)
    .filter(function namesAPattern(key: string,): boolean {
      return key.includes('*',);
    },)
    .filter(function matchesTheSubpath(key: string,): boolean {
      return subpath.startsWith(prefixBeforeStar({ pattern: key, },),);
    },)
    .sort(function longestFirst(one: string, other: string,): number {
      return other.length - one.length;
    },);
  /**
   The wildcard that answers this subpath, absent when none does.
   */
  const wildcard = wildcards[0];
  if (wildcard === undefined)
    return undefined;
  /**
   The path that wildcard declares, which is the file every subpath it answers stands at.
   */
  const pattern = subpaths[wildcard];
  if (pattern === undefined)
    return undefined;
  /**
   The pattern's path with the subpath's remainder in place of its star.
   */
  const declared = pattern.replace('*', subpath.slice(prefixBeforeStar({ pattern: wildcard, },).length,),);
  return resolve(
    CAUGHT_VALUE_FOLDER,
    declared,
  );
}

/**
 The file one relative specifier reaches, trying the ways a TypeScript source names another.

 @param from - the file the import stands in

 @param specifier - the specifier, which begins with `./` or `../`

 @returns the file's absolute path, or nothing when no file stands there

 @example
 ```ts
 await relativeFileOf({ from: '/a/e2e/x.ts', specifier: './y.ts' });
 ```
 */
async function relativeFileOf({
  from,
  specifier,
}: {
  readonly from: string;
  readonly specifier: string;
},): Promise<string | undefined> {
  /**
   The path the specifier names before any extension is added.
   */
  const named = resolve(
    dirname(
      from,
    ),
    specifier,
  );
  /**
   The files a TypeScript source may stand at for that name, in the order a resolver tries them.
   */
  const candidates: readonly string[] = [
    named,
    `${named}.ts`,
    `${named}.mts`,
    join(
      named,
      'index.ts',
    ),
  ];
  for (const candidate of candidates)
    try {
      if ((await stat(candidate,)).isFile())
        return candidate;
    }
    catch (error) {
      // A candidate that is not there is the next candidate's turn, and an answer of nothing when none is a file; any
      // other refusal is this case's own folder and is thrown on.
      if (!isMissingPathError({ error, },))
        throw error;
    }
  return undefined;
}

/**
 What one specifier of one file is to the container.

 @param from - the file the import stands in

 @param specifier - the text the import names

 @param mounts - the folders the container mounts

 @returns the edge, whose `finding` is nothing when the container can load it

 @example
 ```ts
 await edgeOf({ from: '/a/e2e/x.ts', specifier: './y.ts', mounts: ['/a/e2e'] });
 ```
 */
async function edgeOf({
  from,
  specifier,
  mounts,
}: {
  readonly from: string;
  readonly specifier: string;
  readonly mounts: readonly string[];
},): Promise<OneEdge> {
  if (specifier.startsWith('.',)) {
    /**
     The file the relative specifier reaches, absent when no file stands at it.
     */
    const reached = await relativeFileOf({
      from,
      specifier,
    },);
    if (reached === undefined)
      return {
        from,
        specifier,
        reached,
        finding: `${from} imports ${specifier}, and no file stands where that names`,
      };
    if (!mounts.some(function holdsIt(folder: string,): boolean {
      return standsUnder({
        path: reached,
        folder,
      },);
    },))
      return {
        from,
        specifier,
        reached,
        finding: `${from} imports ${specifier}, which reaches ${reached}, outside every folder the container mounts`,
      };
    return {
      from,
      specifier,
      reached,
      finding: undefined,
    };
  }
  if (specifier.startsWith('node:',))
    return {
      from,
      specifier,
      reached: undefined,
      finding: undefined,
    };
  if (specifier === CAUGHT_VALUE_PACKAGE_NAME || specifier.startsWith(`${CAUGHT_VALUE_PACKAGE_NAME}/`,))
    return {
      from,
      specifier,
      reached: await caughtValueFileOf({ specifier, },),
      finding: undefined,
    };
  return {
    from,
    specifier,
    reached: undefined,
    finding: `${from} imports ${specifier}, which is no builtin and no subpath of ${CAUGHT_VALUE_PACKAGE_NAME}, so the container resolves nothing for it`,
  };
}

//endregion One specifier, and the file it reaches

//region The walk

/**
 What one walk found: every file it reached, and every edge the container could not load.

 @param files - the files the closure holds, each once, in the order the walk reached them

 @param findings - one line per edge the container could not load, empty for a closure it loads whole
 */
type OneClosure = {
  /**
   The files the closure holds.
   */
  readonly files: readonly string[];
  /**
   What the container could not load.
   */
  readonly findings: readonly string[];
};

/**
 The import closure of one file, as the container reads it.

 @param start - the file the walk begins at

 @param mounts - the folders the container mounts

 @returns the files it reaches and every edge the container could not load

 @example
 ```ts
 await closureOf({ start: '/a/e2e/x.ts', mounts: ['/a/e2e'] });
 ```
 */
async function closureOf({
  start,
  mounts,
}: {
  readonly start: string;
  readonly mounts: readonly string[];
},): Promise<OneClosure> {
  /**
   The files reached so far, in the order the walk reached them.
   */
  const files: string[] = [];
  /**
   What the container could not load, one line per edge.
   */
  const findings: string[] = [];
  /**
   The files still to read.
   */
  const toRead: string[] = [start,];
  while (toRead.length > 0) {
    /**
     The next file to read, which the walk has not read before.
     */
    const file = toRead.shift();
    if ((file === undefined) || files.includes(file,))
      continue;
    files.push(file,);
    for (const specifier of importSpecifiersOf({ text: await readFile(
      file,
      'utf8',
    ), },)) {
      /**
       What the container makes of this one import.
       */
      const edge = await edgeOf({
        from: file,
        specifier,
        mounts,
      },);
      if (edge.finding !== undefined)
        findings.push(edge.finding,);
      if ((edge.reached !== undefined) && !files.includes(edge.reached,))
        toRead.push(edge.reached,);
    }
  }
  return {
    files,
    findings,
  };
}

//endregion The walk

//region A fixture of this case's own, holding the three shapes a walk must find

/**
 Scratch parent of this case's fixture, which is never the repository: a fixture inside `e2e/` would be read by the
 walk of the real closure.
 */
const scratchParent = join(
  homedir(),
  'temp',
  'agent',
);

/**
 One folder of this case's own, made under {@link scratchParent}.

 @param name - what the folder holds, which names it for a person who finds it

 @returns the folder's path, removed when the case's scope ends

 @example
 ```ts
 await using fixture = await fixtureOf({ name: 'a-closure' });
 ```
 */
async function fixtureOf({ name }: { readonly name: string; },): Promise<{
  readonly path: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
}> {
  await mkdir(
    scratchParent,
    {
      recursive: true,
      mode: 0o700,
    },
  );
  /**
   The folder itself, named for the case that reads it.
   */
  const folder = await mkdtempDisposable(join(
    scratchParent,
    `${name}-`,
  ),);
  return {
    path: folder.path,
    async [Symbol.asyncDispose](): Promise<void> {
      await folder[Symbol.asyncDispose]();
    },
  };
}

//endregion A fixture of this case's own, holding the three shapes a walk must find

await describe({
  name: '',
  children: [
    describe({
      name: 'the import closure of the container suite',
      children: [
        it({
          name: 'holds only files under the two folders the container mounts, and only specifiers it can resolve',
          fn: async () => {
            /**
             What the walk made of the consumer's own imports.
             */
            const closure = await closureOf({
              start: THE_CONSUMER,
              mounts: THE_MOUNTS,
            },);
            // The walk read the consumer and the files it names, so a closure of one file is a walk that resolved
            // nothing, and every finding below would be read off an empty set.
            expect(closure.files,).toContain(THE_CONSUMER,);
            expect(closure.files.length,).toBeGreaterThan(1,);
            // Joined to one line, because a bare array comparison prints `[ Array(1) ]` and leaves the file an edge
            // reached out of the failure a reader of the log would need.
            expect(closure.findings.join('\n',),).toBe('',);
          },
          timeout: 120_000,
        },),
        it({
          name: 'names the file an import of a mounted file reaches outside the mounts, and the two other shapes',
          fn: async () => {
            await using fixture = await fixtureOf({ name: 'the-container-suite-closure', },);
            /**
             The folder standing in for the mounted `e2e/`.
             */
            const mounted = join(
              fixture.path,
              'e2e',
            );
            /**
             The folder standing in for the part of the repository the container does not mount.
             */
            const beside = join(
              fixture.path,
              'bin',
            );
            await mkdir(
              mounted,
              { recursive: true, },
            );
            await mkdir(
              beside,
              { recursive: true, },
            );
            await writeFile(
              join(
                mounted,
                'consumer.ts',
              ),
              [
                "import { one, } from './one.ts';",
                "import { two, } from '../bin/two.ts';",
                "import { three, } from './three.ts';",
                "import { four, } from 'a-package-the-container-has-not';",
                '',
              ].join('\n',),
            );
            await writeFile(
              join(
                mounted,
                'one.ts',
              ),
              'export const one = 1;\n',
            );
            await writeFile(
              join(
                beside,
                'two.ts',
              ),
              'export const two = 2;\n',
            );
            /**
             What the walk made of the fixture's consumer, whose `./three.ts` stands nowhere.
             */
            const closure = await closureOf({
              start: join(
                mounted,
                'consumer.ts',
              ),
              mounts: [mounted,],
            },);
            // The file outside the mount is named with the edge that reaches it, which is the defect run 1 held.
            expect(closure.findings,).toContain(
              `${join(
                mounted,
                'consumer.ts',
              )} imports ../bin/two.ts, which reaches ${join(
                beside,
                'two.ts',
              )}, outside every folder the container mounts`,
            );
            // A specifier no file stands at is named too, because the container would stop on it as well.
            expect(closure.findings,).toContain(
              `${join(
                mounted,
                'consumer.ts',
              )} imports ./three.ts, and no file stands where that names`,
            );
            // And a bare package that is neither a builtin nor the caught-value one.
            expect(closure.findings,).toContain(
              `${join(
                mounted,
                'consumer.ts',
              )} imports a-package-the-container-has-not, which is no builtin and no subpath of ${CAUGHT_VALUE_PACKAGE_NAME}, so the container resolves nothing for it`,
            );
            expect(closure.findings.length,).toBe(3,);
          },
          timeout: 120_000,
        },),
      ],
    },),
  ],
},);
