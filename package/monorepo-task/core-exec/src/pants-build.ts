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
  parseCli,
  printUsage,
} from './pants-build-cli-arguments.ts';
import {
  activePackages,
  announceRefusals,
  generatePackage,
  readConfig,
  reportGeneration,
  writeGenerations,
} from './pants-build-repository.ts';
import type {
  PackageGeneration,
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
  resolveTask,
  tasksOf,
} from './pants-build-extends.ts';
export {
  expandVariables,
} from './pants-build-template.ts';
export { parseTomlText, } from './pants-build-toml.ts';
export type {
  PackageGeneration,
  RefusedTask,
  TaskPlan,
  TomlTable,
} from './pants-build-types.ts';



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
  const parsed = parseCli(process.argv
    .slice(2,),);
  if ('error' in parsed) {
    console.error(parsed.error,);
    printUsage();
    return 2;
  }
  /**
   Parsed options after the error check.
   */
  const {
    packages,
    all,
    write,
    report,
    root,
  } = parsed;
  if ((!all) && (packages.length === 0)) {
    printUsage();
    return 2;
  }
  /**
   The root configuration table.
   */
  const rootConfig = await readConfig({
    root,
    relativePath: 'mise.toml',
  },);
  /**
   Package paths to generate.
   */
  const paths = all ? await activePackages(root,) : packages;
  /**
   Generations for every requested package, in path order.
   */
  const generations: readonly PackageGeneration[] = await Promise.all(
    paths.map(async function generateOne(packagePath,) {
      return await generatePackage({
        root,
        packagePath,
        rootConfig,
      },);
    },),);
  if (report) {
    /**
     Total tasks refused across the requested packages.
     */
    const reportCount = { refused: 0, };
    for (const generation of generations) {
      reportCount.refused += reportGeneration(generation,);
    }
    return reportCount.refused === 0 ? 0 : 1;
  }
  /**
   Total tasks refused across the requested packages.
   */
  const announced = { refused: 0, };
  for (const generation of generations) {
    announced.refused += announceRefusals(generation,);
  }
  if (write) {
    await writeGenerations({
      root,
      generations,
      write,
    },);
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
