/**
 Which packages have TypeScript unit tests the package tests check can run, read from their `BUILD` files.

 A package is found by its own `test.unit` target, so a package added later is tested without anyone naming it. A target
 that runs `cargo` is Rust's and another check's. A task a catalogue check already runs is left to that check, and a task
 that cannot run on a hosted runner is left out only by an exemption that says why.

 This module runs inside the push-checks quick job, so it imports `node:` builtins and sibling modules only and reads the
 generated `BUILD` layout line by line.

 @module
 */

import { posix, } from 'node:path';

import { pantsTargetAddressOf, } from './pants-task-invocation.ts';
import {
  declaredInputsOf,
  inputsBeyondSharedBlockOf,
  type DeclaredInputs,
} from './ci-push-checks-package-tests-declared-inputs.ts';
import {
  isPackageFolder,
} from './ci-push-checks-per-package-record-state.ts';
import {
  NOTHING_FOUND,
  present,
  type Absence,
} from './ci-push-checks-types.ts';

//region Constants

/**
 The task name a package's unit tests are declared under, as a task reference spells it.
 */
export const PACKAGE_UNIT_TEST_TASK = 'test:unit';

/**
 The name of the unit test target in a generated `BUILD` file.
 */
const UNIT_TEST_TARGET_NAME = 'test.unit';

/**
 The runnable of a target that runs cargo, which is a Rust test and no TypeScript one.
 */
const CARGO_RUNNABLE = '    runnable="//:cargo",';

/**
 The line prefix of a target's execution dependencies.
 */
const DEPENDENCIES_PREFIX = '    execution_dependencies=[';

/**
 The line prefix of the list of files whose change invalidates a target's result.
 */
const INVALIDATION_PREFIX = '    workspace_invalidation_sources=[';

//endregion Constants

//region Reading one BUILD file

/**
 One package's unit test target, as far as the check needs it.
 */
export type PackageTestTarget = {
  /**
   The package folder.
   */
  readonly folder: string;
  /**
   The other package folders whose tasks the test target runs first, so a change to them changes what the test reads.
   */
  readonly taskDependencyFolders: readonly string[];
  /**
   The path patterns outside the package's own folder that its test declares it reads.
   */
  readonly outsideReads: readonly string[];
};

/**
 The text between each pair of double quotes of one line.

 @param line - one line

 @returns the quoted texts, in order

 @example
 ```ts
 quotedTextsOf('["a", "b"]'); // ['a', 'b']
 ```
 */
function quotedTextsOf(line: string,): readonly string[] {
  /**
   Splitting at quotes leaves the quoted texts at the odd places.
   */
  const parts = line.split('"',);
  return parts.filter(function isQuoted(
    _part: string,
    at: number,
  ): boolean {
    return (at % 2) === 1;
  },);
}

/**
 The package folders the task addresses of one list name, without the package's own.

 @param addresses - execution dependency addresses

 @param folder - the package that declares them

 @returns each other package folder, once

 @example
 ```ts
 dependencyFoldersOfAddresses({ addresses: ['//package/a/core:build'], folder: 'package/b/core' }); // ['package/a/core']
 ```
 */
function dependencyFoldersOfAddresses({
  addresses,
  folder,
}: {
  readonly addresses: readonly string[];
  readonly folder: string;
},): readonly string[] {
  /**
   The folders named so far.
   */
  const folders = new Set<string>();
  for (const address of addresses) {
    if (!address.startsWith('//package/',)) continue;
    /**
     Where the folder ends and the target name begins.
     */
    const colonAt = address.indexOf(':',);
    if (colonAt === (-1)) continue;
    /**
     The folder without the leading slashes.
     */
    const named = address.slice(
      2,
      colonAt,
    );
    if ((named !== folder) && isPackageFolder(named,)) folders.add(named,);
  }
  return [...folders,];
}

/**
 The lines of the `test.unit` target of one `BUILD` file, from its name to its closing line.

 @param lines - the file's lines

 @param nameAt - where the target names itself

 @returns the target's lines after its name

 @example
 ```ts
 targetLinesOf({ lines: ['adhoc_tool(', '    name="test.unit",', ')'], nameAt: 1 }); // []
 ```
 */
function targetLinesOf({
  lines,
  nameAt,
}: {
  readonly lines: readonly string[];
  readonly nameAt: number;
},): readonly string[] {
  /**
   Where the target closes.
   */
  const endAt = lines.indexOf(
    ')',
    nameAt,
  );
  return lines.slice(
    nameAt + 1,
    endAt === (-1) ? lines.length : endAt,
  );
}

/**
 The quoted texts one list of a target holds.

 @param lines - the target's lines

 @param prefix - the start of the line that opens the list, as `    execution_dependencies=[`

 @returns each quoted text of the list, which one line or many may hold

 @example
 ```ts
 listOf({ lines: ['    execution_dependencies=[":sources"],'], prefix: '    execution_dependencies=[' }); // [':sources']
 ```
 */
export function listOf({
  lines,
  prefix,
}: {
  readonly lines: readonly string[];
  readonly prefix: string;
},): readonly string[] {
  /**
   Where the list begins.
   */
  const startAt = lines.findIndex(function opensList(line: string,): boolean {
    return line.startsWith(prefix,);
  },);
  if (startAt === (-1)) return [];
  /**
   The list's lines and everything after them.
   */
  const rest = lines.slice(startAt,);
  /**
   Where the list closes.
   */
  const closesAt = rest.findIndex(function closesList(line: string,): boolean {
    return line.includes(']',);
  },);
  return rest.slice(
    0,
    closesAt === (-1) ? rest.length : closesAt + 1,
  )
    .flatMap(quotedTextsOf,);
}

/**
 The lines of one target of a `BUILD` file, by the name it declares, or nothing when the file declares no such target.

 @param buildText - the text of the `BUILD` file

 @param targetName - the target's name, as `test.unit`

 @returns the target's lines after its name, or nothing

 @example
 ```ts
 namedTargetLinesOf({ buildText: 'adhoc_tool(\n    name="test",\n)\n', targetName: 'test' }); // present([])
 ```
 */
export function namedTargetLinesOf({
  buildText,
  targetName,
}: {
  readonly buildText: string;
  readonly targetName: string;
},): Absence<readonly string[]> {
  /**
   The file's lines.
   */
  const lines = buildText.split('\n',);
  /**
   Where the target names itself.
   */
  const nameAt = lines.indexOf(`    name="${targetName}",`,);
  if (nameAt === (-1)) return NOTHING_FOUND;
  return present(targetLinesOf({
    lines,
    nameAt,
  },),);
}

/**
 The addresses one target's execution dependencies name.

 @param target - the target's lines

 @returns each address as the file writes it

 @example
 ```ts
 executionDependenciesOf({ target: ['    execution_dependencies=[":sources"],'] }); // [':sources']
 ```
 */
export function executionDependenciesOf({ target, }: { readonly target: readonly string[]; },): readonly string[] {
  return listOf({
    lines: target,
    prefix: DEPENDENCIES_PREFIX,
  },);
}

/**
 What a check knows of one test target from its lines: the package folders whose tasks run first and the paths outside its
 own folder that it declares it reads.

 @param folder - the package folder

 @param target - the target's lines

 @param declared - what the root `BUILD` declares

 @returns the target

 @example
 ```ts
 testTargetOfLines({ folder: 'package/a/core', target: [], declared });
 ```
 */
export function testTargetOfLines({
  folder,
  target,
  declared,
}: {
  readonly folder: string;
  readonly target: readonly string[];
  readonly declared: DeclaredInputs;
},): PackageTestTarget {
  return {
    folder,
    taskDependencyFolders: dependencyFoldersOfAddresses({
      addresses: executionDependenciesOf({ target, },),
      folder,
    },),
    outsideReads: inputsBeyondSharedBlockOf({
      folder,
      invalidationSources: listOf({
        lines: target,
        prefix: INVALIDATION_PREFIX,
      },)
        .map(function fromRoot(source: string,): string {
          return posix.normalize(posix.join(
            folder,
            source,
          ),);
        },),
      declared,
    },),
  };
}

/**
 The unit test target one package's `BUILD` file declares, or nothing when it declares none that runs TypeScript.

 @param folder - the package folder

 @param buildText - the text of its `BUILD` file

 @param declared - what the root `BUILD` declares

 @returns the target, or nothing

 @example
 ```ts
 packageTestTargetOf({ folder: 'package/a/core', buildText: 'adhoc_tool(\n    name="test.unit",\n)\n', declared });
 ```
 */
export function packageTestTargetOf({
  folder,
  buildText,
  declared,
}: {
  readonly folder: string;
  readonly buildText: string;
  readonly declared: DeclaredInputs;
},): Absence<PackageTestTarget> {
  /**
   The target's own lines.
   */
  const target = namedTargetLinesOf({
    buildText,
    targetName: UNIT_TEST_TARGET_NAME,
  },);
  if (!target.present) return NOTHING_FOUND;
  if (target.value
    .includes(CARGO_RUNNABLE,)) return NOTHING_FOUND;
  return present(testTargetOfLines({
    folder,
    target: target.value,
    declared,
  },),);
}

//endregion Reading one BUILD file

//region The tested packages

/**
 One task that cannot run on a hosted runner, and why.
 */
export type PackageTestExemption = {
  /**
   The task reference, as `//package/a/b:test:unit`.
   */
  readonly task: string;
  /**
   What on a hosted runner keeps it from running.
   */
  readonly reason: string;
};

/**
 The task reference of one package's unit tests.

 @param folder - the package folder

 @returns the task reference

 @example
 ```ts
 packageUnitTestTaskOf({ folder: 'package/a/core' }); // '//package/a/core:test:unit'
 ```
 */
export function packageUnitTestTaskOf({ folder, }: { readonly folder: string; },): string {
  return `//${folder}:${PACKAGE_UNIT_TEST_TASK}`;
}

/**
 What the package tests check can test, what it leaves alone and what every package's test declares.
 */
export type TestablePackages = {
  /**
   The unit test targets the check runs, by package folder.
   */
  readonly tested: ReadonlyMap<string, PackageTestTarget>;
  /**
   The package folders whose unit tests another check runs or a hosted runner cannot run.
   */
  readonly leftOut: ReadonlySet<string>;
  /**
   The package folders that hold a `BUILD` file.
   */
  readonly present: ReadonlySet<string>;
  /**
   The path patterns the root `BUILD` declares as inputs of every package's test.
   */
  readonly sharedInputs: readonly string[];
};

/**
 The unit test targets the package tests check runs: every package's TypeScript target except the tasks another check
 already runs and the exempt ones.

 A task is compared by the Pants address it names, so `test:unit` in one spelling and `test.unit` in the other are one
 task, and a package whose other task a check runs keeps its unit tests here.

 @param buildFiles - each package folder's `BUILD` text

 @param rootBuildText - the root `BUILD` file's text, which declares the inputs outside the packages

 @param otherChecksTasks - the tasks other checks run

 @param exemptions - the tasks that cannot run on a hosted runner

 @returns the targets by package folder, the folders left out and the shared inputs

 @example
 ```ts
 testedPackagesOf({ buildFiles, rootBuildText, otherChecksTasks: [], exemptions: [] });
 ```
 */
export function testedPackagesOf({
  buildFiles,
  rootBuildText,
  otherChecksTasks,
  exemptions,
}: {
  readonly buildFiles: ReadonlyMap<string, string>;
  readonly rootBuildText: string;
  readonly otherChecksTasks: readonly string[];
  readonly exemptions: readonly PackageTestExemption[];
},): TestablePackages {
  /**
   Every Pants address that is not this check's to run.
   */
  const leftOutAddresses = new Set([
    ...otherChecksTasks,
    ...exemptions.map(function taskOfExemption(entry,): string {
      return entry.task;
    },),
  ].map(function addressOf(task: string,): string {
    return pantsTargetAddressOf({ task, },);
  },),);
  /**
   What the root `BUILD` declares.
   */
  const declared = declaredInputsOf({ rootBuildText, },);
  /**
   The targets this check runs, ordered by folder.
   */
  const tested = new Map<string, PackageTestTarget>();
  /**
   The folders whose unit tests are not this check's.
   */
  const leftOut = new Set<string>();
  for (const folder of [...buildFiles.keys(),].toSorted(function byPath(
    left: string,
    right: string,
  ): number {
    return left.localeCompare(right,);
  },)) {
    if (leftOutAddresses.has(pantsTargetAddressOf({ task: packageUnitTestTaskOf({ folder, },), },),)) {
      leftOut.add(folder,);
      continue;
    }
    /**
     The package's own target, when it declares a TypeScript one.
     */
    const target = packageTestTargetOf({
      folder,
      buildText: buildFiles.get(folder,) ?? '',
      declared,
    },);
    if (target.present) tested.set(
      folder,
      target.value,
    );
  }
  return {
    tested,
    leftOut,
    present: new Set(buildFiles.keys(),),
    sharedInputs: declared.rootInputs,
  };
}

//endregion The tested packages
