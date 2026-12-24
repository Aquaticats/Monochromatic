/**
 The package test kinds check: every package has the tests its kind needs, or an entry that says why; no entry outlives
 its gap; and some task runs every test file.

 @module
 */

import { posix, } from 'node:path';

import {
  EXCUSE_LIST,
  excuseListOf,
  type Excuse,
  type ExcuseList,
} from './package-test-kinds-excuses.ts';
import {
  commandsOf,
  hasCode,
  isPluginOrServer,
  isWebPage,
  readsText,
  type TestKind,
} from './package-test-kinds-needs.ts';
import { runTestFiles, } from './package-test-kinds-reach.ts';
import {
  repositoryOf,
  type PackageFolder,
  type PackageNames,
  type Repository,
} from './package-test-kinds-repository.ts';
import {
  suppliedTo,
  type Supplied,
} from './package-test-kinds-supplied.ts';
import {
  FIXTURE_CATEGORY,
  packageFolderOf,
} from './package-test-kinds-test-files.ts';
import type { CheckoutTree, } from './package-test-kinds-tree.ts';

//region Shapes

/**
 Sidecar packages: each is part of its sibling's tests, so it needs no kinds of its own.
 */
const SIDECAR_KINDS: ReadonlySet<string> = new Set([
  'bench',
  'conformance',
  'container-tests',
  'e2e',
  'fixture',
  'fuzz',
  'matrix',
  'mutation',
],);

/**
 The manifests that say what a package with code is.
 */
const MANIFEST_NAMES: readonly string[] = [
  'package.json',
  'Cargo.toml',
  'build.gradle',
  'build.gradle.kts',
  '.claude-plugin/plugin.json',
  'package-kind.json',
];

/**
 One package or entry the check refuses.
 */
export type Finding =
  | {
    readonly problem: 'missing';
    readonly folder: string;
    readonly kind: TestKind;
    /**
     The command no test starts, empty for every other kind.
     */
    readonly command: string;
    /**
     The test file of another package to copy, empty when none supplies the kind.
     */
    readonly example: string;
  }
  | {
    readonly problem: 'unrun';
    readonly folder: string;
    readonly files: readonly string[];
  }
  | {
    readonly problem: 'stale';
    readonly folder: string;
    readonly excuse: Excuse;
  }
  | {
    readonly problem: 'unclear';
    readonly folder: string;
  }
  | {
    readonly problem: 'unreadable';
    readonly detail: string;
  };

/**
 What the check found.
 */
export type CheckResult = {
  /**
   How many packages were judged.
   */
  readonly packages: number;
  /**
   Everything refused.
   */
  readonly findings: readonly Finding[];
};

//endregion Shapes

//region Judging one package

/**
 Whether a package is another's sidecar, or a fixture of other tests.

 @param repository - the loaded repository

 @param folder - the package folder

 @returns true when it needs no tests of its own

 @example
 ```ts
 isPartOfAnother({ repository, folder: 'package/a/b.fuzz' });
 ```
 */
function isPartOfAnother({
  repository,
  folder,
}: {
  readonly repository: Repository;
  readonly folder: string;
},): boolean {
  /**
   Where the sidecar's kind begins.
   */
  const dotAt = folder.lastIndexOf('.',);
  return folder.startsWith(`package/${FIXTURE_CATEGORY}/`,)
    || ((dotAt > folder.lastIndexOf('/',)) && SIDECAR_KINDS.has(folder.slice(dotAt + 1,),)
      && repository.packages
        .has(folder.slice(
          0,
          dotAt,
        ),));
}

/**
 Every kind a package needs, with the command each command kind is for.

 @param entry - the package

 @returns the needs

 @example
 ```ts
 needsOf(entry);
 ```
 */
function needsOf(entry: PackageFolder,): readonly {
  readonly kind: TestKind;
  readonly command: string;
}[] {
  /**
   Whether it holds code.
   */
  const code = hasCode(entry,);
  return [
    ...(code
      ? [{
        kind: 'own-tests',
        command: '',
      } as const,]
      : []),
    ...commandsOf(entry,)
      .map(function startNeed(command,): {
        kind: TestKind;
        command: string;
      } {
        return {
          kind: 'starts-the-command',
          command: command.name,
        };
      },),
    ...((code && isPluginOrServer(entry,))
      ? [{
        kind: 'uses-the-built-file',
        command: '',
      } as const,]
      : []),
    ...((code && isWebPage(entry,))
      ? [{
        kind: 'runs-in-a-browser',
        command: '',
      } as const,]
      : []),
    ...((code && readsText(entry,))
      ? [{
        kind: 'large-or-hostile-input',
        command: '',
      } as const,]
      : []),
  ];
}

/**
 The language a package's missing test would be written in.

 @param entry - the package

 @param kind - the kind

 @param command - the command, for the command kind

 @returns the file extension of such a test

 @example
 ```ts
 testExtensionFor({ entry, kind: 'own-tests', command: '' }); // '.ts'
 ```
 */
function testExtensionFor({
  entry,
  kind,
  command,
}: {
  readonly entry: PackageFolder;
  readonly kind: TestKind;
  readonly command: string;
},): string {
  if (kind === 'starts-the-command') return commandsOf(entry,)
    .some(function isCrateCommand(one,): boolean {
      return (one.name === command) && one.entries
        .some(function isBinary(path,): boolean {
          return path.startsWith('target/',);
        },);
    },)
    ? '.rs'
    : '.ts';
  if (entry.cargo !== undefined) return '.rs';
  return entry.files
    .some(function isKotlin(path,): boolean {
      return path.endsWith('.kt',);
    },)
    ? '.kt'
    : '.ts';
}

//endregion Judging one package

//region The check

/**
 Reads the excuse list of a tree, empty when the tree holds none.

 @param tree - the checkout

 @returns the list

 @example
 ```ts
 await excusesOf(tree);
 ```
 */
async function excusesOf(tree: CheckoutTree,): Promise<ExcuseList> {
  if (!tree.paths
    .includes(EXCUSE_LIST,)) return {
    excuses: [],
    problems: [],
  };
  return excuseListOf({ text: await tree.textOf(EXCUSE_LIST,), },);
}

/**
 Runs the check on a tree.

 @param tree - the checkout

 @returns how many packages were judged and everything refused

 @example
 ```ts
 await checkPackageTestKinds({ tree: await checkoutTreeOf({ root }) });
 ```
 */
export async function checkPackageTestKinds({ tree, }: { readonly tree: CheckoutTree; },): Promise<CheckResult> {
  /**
   Everything read from the tree.
   */
  const repository = await repositoryOf({ tree, },);
  /**
   The test files some task runs.
   */
  const run = runTestFiles({ repository, },);
  /**
   The list of excuses.
   */
  const list = await excusesOf(tree,);
  /**
   Each workspace package's folder by name.
   */
  const names: PackageNames = new Map([...repository.packages
    .values(),].flatMap(function nameOf(one,): [
    string,
    string,
  ][] {
    return one.node === undefined ? [] : [[
      one.node
        .name,
      one.folder,
    ],];
  },),);
  /**
   The packages judged: every one but sidecars and fixtures.
   */
  const judged = [...repository.packages,].filter(function needsTests([folder,],): boolean {
    return !isPartOfAnother({
      repository,
      folder,
    },);
  },);
  /**
   What each judged package's run tests supply.
   */
  const supplied = new Map<string, readonly Supplied[]>(judged
    .map(function supplies([folder, entry,],): [
      string,
      readonly Supplied[],
    ] {
      return [
        folder,
        suppliedTo({
          repository,
          run,
          entry,
          names,
        },),
      ];
    },),);
  /**
   The length of a test file, to name the shortest one as the example.

   @param path - a test file or driver

   @returns its length

   @example
   ```ts
   lengthOf('package/a/b/src/c.unit.test.ts');
   ```
   */
  function lengthOf(path: string,): number {
    return repository.scripts
      .get(path,)
      ?.length ?? repository.rust
      .get(path,)
      ?.length ?? Number.POSITIVE_INFINITY;
  }
  /**
   The shortest test file of any package that supplies a kind, in one language.

   @param kind - the kind

   @param extension - the language's extension

   @returns its path, empty when none does

   @example
   ```ts
   exampleOf({ kind: 'own-tests', extension: '.ts' });
   ```
   */
  function exampleOf({
    kind,
    extension,
  }: {
    readonly kind: TestKind;
    readonly extension: string;
  },): string {
    return [...supplied.values(),].flat()
      .filter(function isOfKind(one,): boolean {
        return (one.kind === kind) && one.by
          .endsWith(extension,)
          && repository.testFiles
            .has(one.by,)
          && supplied.has(packageFolderOf(one.by,),);
      },)
      .map(function fileOf(one,): string {
        return one.by;
      },)
      .toSorted(function shorterFirst(
        left,
        right,
      ): number {
        return (lengthOf(left,) - lengthOf(right,)) || left.localeCompare(right,);
      },)[0] ?? '';
  }
  /**
   Everything refused, and the excuses that excused something.
   */
  const findings: Finding[] = [
    ...repository.unreadable,
    ...list.problems
      .map(function inList(problem,): string {
        return `${EXCUSE_LIST}: ${problem}`;
      },),
  ].map(function unreadable(detail,): Finding {
    return {
      problem: 'unreadable',
      detail,
    };
  },);
  /**
   The excuses that still excuse something.
   */
  const used = new Set<Excuse>();
  /**
   The excuse of one package for one thing.

   @param folder - the package

   @param kind - the kind

   @param name - the command or file pattern

   @returns the excuses that cover it

   @example
   ```ts
   excusing({ folder: 'package/a/b', kind: 'own-tests', name: '' });
   ```
   */
  function excusing({
    folder,
    kind,
    covers,
  }: {
    readonly folder: string;
    readonly kind: string;
    readonly covers: (name: string,) => boolean;
  },): boolean {
    /**
     The excuses that cover it.
     */
    const found = list.excuses
      .filter(function isFor(excuse,): boolean {
        return (excuse.folder === folder) && (excuse.kind === kind) && covers(excuse.name,);
      },);
    for (const excuse of found) used.add(excuse,);
    return found.length > 0;
  }
  for (const [folder, entry,] of judged) {
    if (hasCode(entry,) && (!MANIFEST_NAMES.some(function holds(name,): boolean {
      return repository.paths
        .has(`${folder}/${name}`,);
    },))) findings.push({
      problem: 'unclear',
      folder,
    },);
    /**
     What its tests supply, as kind and command.
     */
    const has = new Set((supplied.get(folder,) ?? []).map(function keyOf(one,): string {
      return `${one.kind} ${one.command}`;
    },),);
    for (const { kind, command, } of needsOf(entry,)) {
      if (has.has(`${kind} ${command}`,) || excusing({
        folder,
        kind,
        covers: function isCommand(name,): boolean {
          return name === command;
        },
      },)) continue;
      findings.push({
        problem: 'missing',
        folder,
        kind,
        command,
        example: exampleOf({
          kind,
          extension: testExtensionFor({
            entry,
            kind,
            command,
          },),
        },),
      },);
    }
  }
  for (const [folder,] of repository.packages) {
    /**
     The package's test files no task runs and no entry covers.
     */
    const unrun = [...repository.testFiles
      .keys(),].filter(function isUnrun(path,): boolean {
        return (packageFolderOf(path,) === folder) && (!run.has(path,))
          && (!excusing({
            folder,
            kind: 'unrun-test-files',
            covers: function matches(pattern,): boolean {
              return posix.matchesGlob(
                path.slice(folder.length + 1,),
                pattern,
              );
            },
          },));
      },);
    if (unrun.length > 0) findings.push({
      problem: 'unrun',
      folder,
      files: unrun.map(function insidePackage(path,): string {
        return path.slice(folder.length + 1,);
      },),
    },);
  }
  return {
    packages: judged.length,
    findings: [
      ...findings,
      ...list.excuses
        .filter(function isUnused(excuse,): boolean {
          return !used.has(excuse,);
        },)
        .map(function stale(excuse,): Finding {
          return {
            problem: 'stale',
            folder: excuse.folder,
            excuse,
          };
        },),
    ],
  };
}

//endregion The check
