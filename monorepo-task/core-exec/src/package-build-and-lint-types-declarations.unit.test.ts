/**
 Holds every package's committed `BUILD` to the rule the owner's answer of 2026-11-29 sets: `lint.types` is a type
 check and builds nothing, and a package that needs a build before its type check runs it from the combined
 `buildAndLint.types` target.

 The set of packages is a relation read from what each `BUILD` declares, never a list of names: every package that
 declares both `build` and `lint.types` declares `buildAndLint.types`, no other package declares it, no `lint.types`
 target or local dependency of it reaches a build target, and every combined target reaches a build target.
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  glob,
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';

//region Reading BUILD targets

/**
 One Pants target block read from a BUILD file.
 */
type BuildTarget = {
  /**
   Target name without the address prefix.
   */
  readonly name: string;
  /**
   Execution dependencies as written.
   */
  readonly dependencies: readonly string[];
  /**
   The block's whole text, for argument checks.
   */
  readonly text: string;
};

/**
 One package BUILD file and its targets.
 */
type PackageBuild = {
  /**
   Package path from the repository root.
   */
  readonly path: string;
  /**
   Targets by name.
   */
  readonly targets: ReadonlyMap<string, BuildTarget>;
};

/**
 Names of the three targets this guard relates.
 */
const BUILD_TARGET_NAME = 'build';
const TYPE_CHECK_TARGET_NAME = 'lint.types';
const COMBINED_TARGET_NAME = 'buildAndLint.types';

/**
 Repository root, from this file's location inside `package/monorepo-task/core-exec/src`.
 */
const repositoryRoot = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 Quoted strings in one text slice, in order.
 */
function quotedStringsIn(text: string,): readonly string[] {
  const values: string[] = [];
  let at = 0;
  while (at < text.length) {
    const start = text.indexOf('"', at,);
    if (start === (-1)) break;
    const end = text.indexOf('"', start + 1,);
    if (end === (-1)) break;
    values.push(text.slice(start + 1, end,),);
    at = end + 1;
  }
  return values;
}

/**
 Reads every `adhoc_tool` target block of one BUILD file.
 */
function targetsOfBuild(text: string,): ReadonlyMap<string, BuildTarget> {
  const targets = new Map<string, BuildTarget>();
  const openMarker = 'adhoc_tool(';
  const closeMarker = '\n)';
  let from = 0;
  while (from < text.length) {
    const open = text.indexOf(openMarker, from,);
    if (open === (-1)) break;
    const close = text.indexOf(closeMarker, open + openMarker.length,);
    if (close === (-1)) break;
    const block = text.slice(open, close + closeMarker.length,);
    let name = '';
    for (const line of block.split('\n',)) {
      const trimmed = line.trim();
      if (trimmed.startsWith('name="',)) {
        name = trimmed.slice('name="'.length, -2,);
        break;
      }
    }
    let dependencies: readonly string[] = [];
    const dependenciesAt = block.indexOf('execution_dependencies=[',);
    if (dependenciesAt !== (-1)) {
      const listStart = dependenciesAt + 'execution_dependencies=['.length;
      const listEnd = block.indexOf(']', listStart,);
      if (listEnd !== (-1)) dependencies = quotedStringsIn(block.slice(listStart, listEnd,),);
    }
    if (name !== '') targets.set(name, { name, dependencies, text: block, },);
    from = close + closeMarker.length;
  }
  return targets;
}

/**
 Whether a target name is a build target.
 */
function isBuildTargetName(name: string,): boolean {
  return (name === BUILD_TARGET_NAME) || name.startsWith(`${BUILD_TARGET_NAME}.`,);
}

/**
 The local target names one dependency list names.
 */
function localDependenciesOf(dependencies: readonly string[],): readonly string[] {
  const local: string[] = [];
  for (const dependency of dependencies) {
    if (dependency.startsWith(':',)) local.push(dependency.slice(1,),);
  }
  return local;
}

/**
 Whether a target or one of its local dependencies reaches a build target.
 */
function reachesBuild({
  targetName,
  targets,
  visited = new Set<string>(),
}: {
  readonly targetName: string;
  readonly targets: ReadonlyMap<string, BuildTarget>;
  readonly visited?: Set<string>;
},): boolean {
  if (isBuildTargetName(targetName,)) return true;
  if (visited.has(targetName,)) return false;
  visited.add(targetName,);
  const target = targets.get(targetName,);
  if (target === undefined) return false;
  for (const dependency of localDependenciesOf(target.dependencies,)) {
    if (reachesBuild({ targetName: dependency, targets, visited, },)) return true;
  }
  return false;
}

//endregion Reading BUILD targets

//region What the repository declares

/**
 The paths of every active package BUILD file, in path order.
 */
const buildPaths = (await Array.fromAsync(glob('package/*/*/BUILD', { cwd: repositoryRoot, },),)).toSorted();

/**
 Every active package BUILD file, read once.
 */
const packageBuilds: readonly PackageBuild[] = await Promise.all(
  buildPaths.map(async function readBuild(path,) {
    const text = await readFile(join(repositoryRoot, path,), 'utf8',);
    return {
      path,
      targets: targetsOfBuild(text,),
    };
  },),
);

/**
 Packages declaring both a build and a type check.
 */
const packagesWithBoth = packageBuilds.filter(function hasBoth(packageBuild,) {
  return packageBuild.targets.has(BUILD_TARGET_NAME,)
    && packageBuild.targets.has(TYPE_CHECK_TARGET_NAME,);
},);

/**
 Packages declaring the combined target.
 */
const packagesWithCombined = packageBuilds.filter(function hasCombined(packageBuild,) {
  return packageBuild.targets.has(COMBINED_TARGET_NAME,);
},);

//endregion

await describe({
  name: `package ${COMBINED_TARGET_NAME} declarations`,
  children: [
    it({
      name: 'finds the target files and the declarations it counts, so the checks below are not vacuous',
      fn: async (): Promise<void> => {
        expect(packageBuilds.length,).toBeGreaterThan(0,);
        expect(packagesWithBoth.length,).toBeGreaterThan(0,);
        expect(packagesWithCombined.length,).toBeGreaterThan(0,);
      },
    },),
    it({
      name: 'reaches no build target from any package type check',
      fn: async (): Promise<void> => {
        const violations = packageBuilds.flatMap(function buildsFromTypeCheck(packageBuild,): string[] {
          const typeCheck = packageBuild.targets.get(TYPE_CHECK_TARGET_NAME,);
          if (typeCheck === undefined) return [];
          return reachesBuild({ targetName: TYPE_CHECK_TARGET_NAME, targets: packageBuild.targets, },)
            ? [`${packageBuild.path}: ${TYPE_CHECK_TARGET_NAME} reaches a build target`,]
            : [];
        },);
        expect(violations,).toEqual([],);
      },
    },),
    it({
      name: 'declares the combined target in every package that declares both a build and a type check',
      fn: async (): Promise<void> => {
        const missing = packagesWithBoth.filter(function lacks(packageBuild,) {
          return !packageBuild.targets.has(COMBINED_TARGET_NAME,);
        },).map(function name(packageBuild,) {
          return `${packageBuild.path}: no ${COMBINED_TARGET_NAME} target`;
        },);
        expect(missing,).toEqual([],);
      },
    },),
    it({
      name: 'declares the combined target in no package that lacks a build or a type check',
      fn: async (): Promise<void> => {
        const extra = packagesWithCombined.filter(function lacksEither(packageBuild,) {
          return !(packageBuild.targets.has(BUILD_TARGET_NAME,)
            && packageBuild.targets.has(TYPE_CHECK_TARGET_NAME,));
        },).map(function name(packageBuild,) {
          return packageBuild.path;
        },);
        expect(extra,).toEqual([],);
      },
    },),
    it({
      name: 'runs a step of its own from every combined target',
      fn: async (): Promise<void> => {
        const problems = packagesWithCombined.flatMap(function checks(packageBuild,): string[] {
          const combined = packageBuild.targets.get(COMBINED_TARGET_NAME,);
          if (combined === undefined) return [`${packageBuild.path}: no ${COMBINED_TARGET_NAME} target`];
          const localSteps = localDependenciesOf(combined.dependencies,)
            .filter(function isStep(name,) {
              return (name.includes('buildAndLint',)) || (name === TYPE_CHECK_TARGET_NAME);
            },);
          return localSteps.length === 0
            ? [`${packageBuild.path}: ${COMBINED_TARGET_NAME} has no step of its own`]
            : [];
        },);
        expect(problems,).toEqual([],);
      },
    },),
  ],
},);
