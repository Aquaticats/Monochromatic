/**
 Repository reads and writes for the Pants BUILD-file generator.

 @module
 */

import {
  glob,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import {
  planPackageTasks,
} from './pants-build-plan.ts';
import {
  renderPackageBuild,
  renderRootBuild,
  runnablesOf,
} from './pants-build-render.ts';
import { parseTomlText, } from './pants-build-toml.ts';
import type {
  PackageGeneration,
  TomlTable,
} from './pants-build-types.ts';

//region Repository reads

/**
 Read and parse one TOML file under the repository root.

 @param root - repository root

 @param relativePath - path relative to the root

 @returns decoded table

 @example
 ```ts
 const config = await readConfig({ root: '/repo', relativePath: 'mise.toml' });
 ```
 */
export async function readConfig({
  root,
  relativePath,
}: {
  readonly root: string;
  readonly relativePath: string;
},): Promise<TomlTable> {
  /**
   The parsed source text.
   */
  const source = await readFile(
    join(
      root,
      relativePath,
    ),
    'utf8',
  );
  return parseTomlText(source,);
}

/**
 List active package folders holding a `mise.toml`.

 @param root - repository root

 @returns package paths relative to the root, in path order

 @example
 ```ts
 const packages = await activePackages('/repo');
 ```
 */
export async function activePackages(root: string,): Promise<readonly string[]> {
  /**
   Package paths found so far.
   */
  const paths: string[] = [];
  for await (const path of glob(
    'package/*/*/mise.toml',
    { cwd: root, },
  )) {
    paths.push(path.slice(
      0,
      -'/mise.toml'.length,
    ),);
  }
  return paths.toSorted();
}

/**
 Generate one package from its mise configuration.

 @param root - repository root

 @param packagePath - package path relative to the root

 @param rootConfig - parsed root configuration

 @returns generation result

 @example
 ```ts
 const generation = await generatePackage({ root: '/repo', packagePath: 'package/a/b', rootConfig });
 ```
 */
export async function generatePackage({
  root,
  packagePath,
  rootConfig,
}: {
  readonly root: string;
  readonly packagePath: string;
  readonly rootConfig: TomlTable;
},): Promise<PackageGeneration> {
  /**
   The package's decoded configuration.
   */
  const packageConfig = await readConfig({
    root,
    relativePath: join(
      packagePath,
      'mise.toml',
    ),
  },);
  /**
   The package's plans in declaration order.
   */
  const plans = planPackageTasks({
    rootConfig,
    packageConfig,
    packagePath,
  },);
  return renderPackageBuild({
    packagePath,
    plans,
  },);
}

/**
 Write the package BUILD files and the root BUILD file naming every used binary.

 @param root - repository root

 @param generations - generations to write

 @param write - whether to write anything

 @example
 ```ts
 await writeGenerations({ root: '/repo', generations, write: true });
 ```
 */
export async function writeGenerations({
  root,
  generations,
  write,
}: {
  readonly root: string;
  readonly generations: readonly PackageGeneration[];
  readonly write: boolean;
},): Promise<void> {
  if (!write) {
    return;
  }
  await Promise.all(generations.map(async function writeOne(generation,) {
    await writeFile(
      join(
        root,
        generation.packagePath,
        'BUILD',
      ),
      generation.text,
    );
  },),);
  /**
   Every generated package BUILD path.
   */
  const buildPaths: string[] = [];
  for await (const path of glob(
    'package/*/*/BUILD',
    { cwd: root, },
  )) {
    buildPaths.push(path,);
  }
  /**
   The text of every generated package BUILD file.
   */
  const buildTexts = await Promise.all(buildPaths.map(async function readOne(path,) {
    return await readFile(
      join(
        root,
        path,
      ),
      'utf8',
    );
  },),);
  /**
   Every binary named by a generated package BUILD file.
   */
  const binaries: string[] = [];
  for (const fileText of buildTexts) {
    binaries.push(...runnablesOf(fileText,),);
  }
  await writeFile(
    join(
      root,
      'BUILD',
    ),
    renderRootBuild(binaries,),
  );
}

/**
 Print one generation's summary and every refused task.

 @param generation - one package generation

 @returns number of refused tasks

 @example
 ```ts
 const refused = reportGeneration(generation);
 ```
 */
export function reportGeneration(generation: PackageGeneration,): number {
  /**
   Total tasks declared by the package.
   */
  const total = generation.plans
    .length;
  /**
   Tasks refused by the generator.
   */
  const refused = generation.refused
    .length;
  /**
   Tasks emitted as targets.
   */
  const emitted = total - refused;
  console.log(`${generation.packagePath}: ${String(emitted,)}/${String(total,)} tasks emitted`,);
  for (const refusal of generation.refused) {
    console.error(`refused ${generation.packagePath}:${refusal.taskName}: ${refusal.reason}`,);
  }
  return refused;
}

/**
 Print every refusal outside report mode.

 @param generation - one package generation

 @returns number of refused tasks

 @example
 ```ts
 announceRefusals(generation);
 ```
 */
export function announceRefusals(generation: PackageGeneration,): number {
  for (const refusal of generation.refused) {
    console.error(`refused ${generation.packagePath}:${refusal.taskName}: ${refusal.reason}`,);
  }
  return generation.refused
    .length;
}

//endregion Repository reads
