/**
 Package tasks translated from the matching `mise.toml` for
 `@monochromatic-dev/monorepo-task-cli`.
 */

import type { PackageTaskFile, } from '../../monorepo-task/cli/src/types.ts';
import tasksForCompilingTheApp from './tasks_for_compiling_the_app.ts';
import tasksForLintingAndTestingTheApp from './tasks_for_linting_and_testing_the_app.ts';
import tasksForLintingTypescript from './tasks_for_linting_typescript.ts';
import tasksForRunningInTheContainer from './tasks_for_running_in_the_container.ts';
import tasksForRunningTheTerminal from './tasks_for_running_the_terminal.ts';
import tasksForTheContainerImages from './tasks_for_the_container_images.ts';

/**
 Task declarations this module contributes to the package task file.
 */
const tasks: PackageTaskFile = {
  ...tasksForTheContainerImages,
  ...tasksForCompilingTheApp,
  ...tasksForLintingAndTestingTheApp,
  ...tasksForRunningInTheContainer,
  ...tasksForRunningTheTerminal,
  ...tasksForLintingTypescript,
};

export default tasks;
