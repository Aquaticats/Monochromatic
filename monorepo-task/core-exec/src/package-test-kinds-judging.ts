/**
 What the package test kinds check asks of one package, and what it says about a package it refuses.

 @module
 */

import type { Excuse, } from './package-test-kinds-excuses.ts';
import {
  commandsOf,
  hasCode,
  isPluginOrServer,
  isWebPage,
  readsText,
  type TestKind,
} from './package-test-kinds-needs.ts';
import type {
  PackageFolder,
  Repository,
} from './package-test-kinds-repository.ts';
import type { Supplied, } from './package-test-kinds-supplied.ts';
import {
  FIXTURE_CATEGORY,
  packageFolderOf,
} from './package-test-kinds-test-files.ts';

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
export const MANIFEST_NAMES: readonly string[] = [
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
      readonly problem: 'no-format-check';
      readonly folder: string;
      /**
       The task file of a crate that has the target, empty when none has.
       */
      readonly example: string;
    }
    | {
      readonly problem: 'no-run-rust-tests';
      readonly folder: string;
    }
    | {
      readonly problem: 'rust-tests-for-release';
      readonly folder: string;
      /**
       The task, or the program's path from the package folder.
       */
      readonly place: string;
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
      readonly problem: 'covering-without-speed-test';
      readonly folder: string;
      readonly covering: string;
      readonly gone: boolean;
    }
    | {
      readonly problem: 'speed-test-stale';
      readonly folder: string;
      readonly entryKind: string;
      readonly covering: string;
      readonly why: string;
    }
    | {
      readonly problem: 'unreadable';
      readonly detail: string;
    };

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
export function isPartOfAnother({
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
    || ((dotAt > folder.lastIndexOf('/',))
      && SIDECAR_KINDS.has(folder.slice(dotAt + 1,),)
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
export function needsOf(entry: PackageFolder,): readonly {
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
    {
      kind: 'speed-test',
      command: '',
    },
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
export function testExtensionFor({
  entry,
  kind,
  command,
}: {
  readonly entry: PackageFolder;
  readonly kind: TestKind;
  readonly command: string;
},): string {
  if (kind === 'speed-test') {
    if (entry.cargo !== undefined) return '.rs';
    return entry.files
      .some(function isKotlin(path,): boolean {
        return path.endsWith('.kt',);
      },)
      ? '.kt'
      : '.ts';
  }
  if (kind === 'starts-the-command') return commandsOf(entry,)
    .some(function isCrateCommand(one,): boolean {
      return (one.name === command)
        && one.entries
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

/**
 The shortest test file of any judged package that supplies a kind, in one language, so a reader has one to copy.

 @param repository - the loaded repository

 @param supplied - what each judged package's tests supply

 @param kind - the kind

 @param extension - the language's extension

 @returns its path, empty when none does

 @example
 ```ts
 exampleTestFile({ repository, supplied, kind: 'own-tests', extension: '.ts' });
 ```
 */
export function exampleTestFile({
  repository,
  supplied,
  kind,
  extension,
}: {
  readonly repository: Repository;
  readonly supplied: ReadonlyMap<string, readonly Supplied[]>;
  readonly kind: TestKind;
  readonly extension: string;
},): string {
  /**
   The length of a test file.

   @param path - a test file or driver

   @returns its length, or infinity for a file not read

   @example
   ```ts
   lengthOf('package/a/b/src/c.unit.test.ts');
   ```
   */
  function lengthOf(path: string,): number {
    return repository.scripts
      .get(path,)
      ?.length
      ?? repository.rust
        .get(path,)
        ?.length
      ?? Number.POSITIVE_INFINITY;
  }
  return [...supplied.values(),].flat()
    .filter(function isOfKind(one,): boolean {
      return (one.kind === kind)
        && one.by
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
    },)[0]
    ?? '';
}
