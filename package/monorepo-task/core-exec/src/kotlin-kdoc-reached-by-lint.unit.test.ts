/**
 Guards that every package declaring `lint.detekt` in its Pants `BUILD` reaches that target from its own `lint`
 target, which is how the root lint aggregate enforces the monorepo KDoc rule: the root lint fans out to each
 package's `lint` and does not list `lint.detekt` itself, so a package whose `lint` skips detekt lets undocumented
 Kotlin pass the aggregate.
 */

import {
  glob,
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

//region Reading targets out of a BUILD file

/**
 One Pants target block read from a BUILD file.
 */
type DeclaredTarget = {
  /**
   Target name without the address prefix.
   */
  readonly name: string;
  /**
   Execution dependencies as the BUILD file writes them.
   */
  readonly dependencies: readonly string[];
};

/**
 Repository root, from this file's location inside `package/monorepo-task/core-exec/src`.
 */
const REPOSITORY_ROOT = join(import.meta.dirname, '..', '..', '..', '..',);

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
function targetsOfBuild(text: string,): readonly DeclaredTarget[] {
  const targets: DeclaredTarget[] = [];
  const openMarker = 'adhoc_tool(';
  const closeMarker = '\n)';
  let from = 0;
  while (from < text.length) {
    const open = text.indexOf(openMarker, from,);
    if (open === (-1)) break;
    const close = text.indexOf(closeMarker, open + openMarker.length,);
    if (close === (-1)) break;
    const block = text.slice(open, close + closeMarker.length,);
    const lines = block.split('\n',);
    let name = '';
    for (const line of lines) {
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
      if (listEnd !== (-1)) {
        dependencies = quotedStringsIn(block.slice(listStart, listEnd,),);
      }
    }
    if (name !== '') targets.push({ name, dependencies, },);
    from = close + closeMarker.length;
  }
  return targets;
}

/**
 Resolves one dependency to its fully qualified package target address.
 */
function resolvedAddress({
  dependency,
  packagePath,
}: {
  readonly dependency: string;
  readonly packagePath: string;
},): string {
  if (dependency.startsWith(':',)) return `//${packagePath}${dependency}`;
  return dependency;
}

/**
 Whether one package's `lint` target reaches its `lint.detekt` target.
 */
function lintReachesDetekt({
  packagePath,
  targets,
}: {
  readonly packagePath: string;
  readonly targets: readonly DeclaredTarget[];
},): boolean {
  const byName = new Map<string, DeclaredTarget>(
    targets.map(function index(target,) {
      return [target.name, target,];
    },),
  );
  const targetName = 'lint.detekt';
  const startName = 'lint';
  const start = byName.get(startName,);
  if (start === undefined) return false;
  const visited = new Set<string>();
  const pending = [startName,];
  while (pending.length > 0) {
    const current = pending.pop();
    if ((current === undefined) || visited.has(current,)) continue;
    if (current === targetName) return true;
    visited.add(current,);
    const target = byName.get(current,);
    if (target === undefined) continue;
    for (const dependency of target.dependencies) {
      const address = resolvedAddress({ dependency, packagePath, },);
      const prefix = `//${packagePath}:`;
      if (address.startsWith(prefix,)) {
        pending.push(address.slice(prefix.length,),);
      }
    }
  }
  return false;
}

//endregion Reading targets out of a BUILD file

/**
 Every active package `BUILD` file.
 */
const buildPaths = (await Array.fromAsync(glob('package/*/*/BUILD', { cwd: REPOSITORY_ROOT, },),)).toSorted();

/**
 Packages whose BUILD declares `lint.detekt`, with their targets.
 */
const kotlinPackages = (await Promise.all(buildPaths.map(async function readBuild(path,) {
  const text = await readFile(join(REPOSITORY_ROOT, path,), 'utf8',);
  const targets = targetsOfBuild(text,);
  const declaresDetekt = targets.some(function isDetekt(target,) {
    return target.name === 'lint.detekt';
  },);
  if (!declaresDetekt) return undefined;
  return {
    packagePath: path.slice(0, -'/BUILD'.length,),
    targets,
  };
},))).filter(function defined(value,) {
  return value !== undefined;
},);

await describe({
  name: 'each package that declares lint.detekt reaches it from its own lint target',
  children: [
    it({
      name: 'finds the Kotlin packages declaring lint.detekt, so this guard is not vacuous',
      fn: async () => {
        expect(kotlinPackages.length,).toBeGreaterThan(0,);
      },
    },),
    ...kotlinPackages.map(function mapKotlinPackage(kotlinPackage,) {
      return it({
        name: `${kotlinPackage.packagePath} runs lint.detekt from its lint target`,
        fn: async () => {
          expect(lintReachesDetekt({
            packagePath: kotlinPackage.packagePath,
            targets: kotlinPackage.targets,
          },),).toBe(true,);
        },
      },);
    },),
  ],
},);
