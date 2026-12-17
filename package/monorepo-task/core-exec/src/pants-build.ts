#!/usr/bin/env node

/**
 Generate Pants BUILD files from the repository's mise task files.

 The `mise.toml` files stay the source of truth. Each package target is an `adhoc_tool` running an argv list in the
 local workspace environment, with a timeout of its own and a dependency edge for every `depends` and sequence entry.
 A task the generator cannot express is refused by name with its reason, in the generated BUILD file and on standard
 error, instead of disappearing.

 Usage:
   node package/monorepo-task/core-exec/src/pants-build.ts --package package/pi-shared/model-pool --write
   node package/monorepo-task/core-exec/src/pants-build.ts --report
 */

import {
  glob,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  join,
  resolve,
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

export {
  parseShellWords,
} from './pants-build-argv.ts';
export {
  directChildrenOf,
  pantsTargetName,
  planPackageTasks,
  variablesOf,
} from './pants-build-plan.ts';
export {
  renderPackageBuild,
  renderRootBuild,
  runnablesOf,
} from './pants-build-render.ts';
export {
  expandVariables,
  resolveTask,
  tasksOf,
} from './pants-build-template.ts';
export { parseTomlText, } from './pants-build-toml.ts';
export type {
  PackageGeneration,
  RefusedTask,
  TaskPlan,
  TomlTable,
} from './pants-build-types.ts';

//region Command-line values

/**
 Options parsed from the command line.
 */
type CliOptions = {
  /**
   Package paths named with `--package`.
   */
  readonly packages: readonly string[];
  /**
   Whether every active package was requested.
   */
  readonly all: boolean;
  /**
   Whether BUILD files are written.
   */
  readonly write: boolean;
  /**
   Whether the summary is printed.
   */
  readonly report: boolean;
  /**
   Repository root to read and write.
   */
  readonly root: string;
};

/**
 Print this program's usage line.

 @example
 ```ts
 printUsage();
 ```
 */
function printUsage(): void {
  console.error('usage: pants-build (--package <path> ... | --all) [--write] [--report] [--root <path>]',);
}

/**
 Parse the command-line arguments.

 @param argv - arguments after the script name

 @returns options or the reason the command line is invalid

 @example
 ```ts
 const options = parseCli(['--package', 'package/a/b', '--write']);
 ```
 */
function parseCli(argv: readonly string[],): CliOptions | { readonly error: string; } {
  /**
   Parsing state while walking the arguments.
   */
  const state: {
    readonly packages: string[];
    all: boolean;
    write: boolean;
    report: boolean;
    root: string;
    position: number;
  } = {
    packages: [],
    all: false,
    write: false,
    report: false,
    root: process.cwd(),
    position: 0,
  };
  while (state.position < argv.length) {
    /**
     The argument at the current position.
     */
    const argument = argv[state.position];
    if (argument === '--all') {
      state.all = true;
      state.position += 1;
      continue;
    }
    if (argument === '--write') {
      state.write = true;
      state.position += 1;
      continue;
    }
    if (argument === '--report') {
      state.report = true;
      state.position += 1;
      continue;
    }
    if ((argument === '--package') || (argument === '--root')) {
      /**
       The value following the option.
       */
      const value = argv[state.position + 1];
      if (value === undefined) {
        return { error: `${argument} needs a value`, };
      }
      if (argument === '--package') {
        state.packages.push(value,);
      }
      else {
        state.root = resolve(value,);
      }
      state.position += 2;
      continue;
    }
    if ((argument !== undefined) && argument.startsWith('--package=',)) {
      state.packages.push(argument.slice('--package='.length,),);
      state.position += 1;
      continue;
    }
    if ((argument !== undefined) && argument.startsWith('--root=',)) {
      state.root = resolve(argument.slice('--root='.length,),);
      state.position += 1;
      continue;
    }
    return { error: `unknown argument "${String(argument,)}"`, };
  }
  return {
    packages: state.packages,
    all: state.all,
    write: state.write,
    report: state.report,
    root: state.root,
  };
}

//endregion Command-line values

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
async function readConfig({
  root,
  relativePath,
}: {
  readonly root: string;
  readonly relativePath: string;
},): Promise<TomlTable> {
  /**
   The parsed source text.
   */
  const source = await readFile(join(root, relativePath,), 'utf8',);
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
async function activePackages(root: string,): Promise<readonly string[]> {
  /**
   Package paths found so far.
   */
  const paths: string[] = [];
  for await (const path of glob('package/*/*/mise.toml', { cwd: root, },)) {
    paths.push(path.slice(0, -'/mise.toml'.length,),);
  }
  return paths.sort();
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
async function generatePackage({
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
    relativePath: join(packagePath, 'mise.toml',),
  },);
  /**
   The package's plans in declaration order.
   */
  const plans = planPackageTasks({ rootConfig, packageConfig, packagePath, },);
  return renderPackageBuild({ packagePath, plans, },);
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
async function writeGenerations({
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
  for (const generation of generations) {
    await writeFile(join(root, generation.packagePath, 'BUILD',), generation.text,);
  }
  /**
   Every binary named by a generated package BUILD file.
   */
  const binaries: string[] = [];
  for await (const path of glob('package/*/*/BUILD', { cwd: root, },)) {
    /**
     The BUILD file text.
     */
    const fileText = await readFile(join(root, path,), 'utf8',);
    binaries.push(...runnablesOf(fileText,),);
  }
  await writeFile(join(root, 'BUILD',), renderRootBuild(binaries,),);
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
function reportGeneration(generation: PackageGeneration,): number {
  /**
   Total tasks declared by the package.
   */
  const total = generation.plans.length;
  /**
   Tasks refused by the generator.
   */
  const refused = generation.refused.length;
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
function announceRefusals(generation: PackageGeneration,): number {
  for (const refusal of generation.refused) {
    console.error(`refused ${generation.packagePath}:${refusal.taskName}: ${refusal.reason}`,);
  }
  return generation.refused.length;
}

//endregion Repository reads

//region Main

/**
 Run the command line.

 @returns process exit status

 @example
 ```ts
 process.exitCode = await main();
 ```
 */
async function main(): Promise<number> {
  /**
   Parsed command-line options or a usage error.
   */
  const parsed = parseCli(process.argv.slice(2,),);
  if ('error' in parsed) {
    console.error(parsed.error,);
    printUsage();
    return 2;
  }
  /**
   Parsed options after the error check.
   */
  const { packages, all, write, report, root, } = parsed;
  if (!all && packages.length === 0) {
    printUsage();
    return 2;
  }
  /**
   The root configuration table.
   */
  const rootConfig = await readConfig({ root, relativePath: 'mise.toml', },);
  /**
   Package paths to generate.
   */
  const paths = all ? await activePackages(root,) : packages;
  if (report) {
    /**
     The last refusal count reported.
     */
     const reportCounts = { refused: 0, };
    for (const packagePath of paths) {
      /**
       Generation result for one package.
       */
      const generation = await generatePackage({ root, packagePath, rootConfig, },);
      reportCounts.refused += reportGeneration(generation,);
    }
    return reportCounts.refused === 0 ? 0 : 1;
  }
  /**
   Generations collected for output.
   */
  const generations: PackageGeneration[] = [];
  /**
   The refusal count announced so far.
   */
  const announced = { refused: 0, };
  for (const packagePath of paths) {
    /**
     Generation result for one package.
     */
    const generation = await generatePackage({ root, packagePath, rootConfig, },);
    generations.push(generation,);
    announced.refused += announceRefusals(generation,);
  }
  if (write) {
    await writeGenerations({ root, generations, write, },);
  }
  else {
    for (const generation of generations) {
      console.log(generation.text,);
    }
  }
  return announced.refused === 0 ? 0 : 1;
}

if (import.meta.main) {
  process.exitCode = await main();
}

//endregion Main
