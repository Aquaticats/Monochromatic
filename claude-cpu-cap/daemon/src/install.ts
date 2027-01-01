/**
 Runs the install command for the built watcher bundle and prints what it did.

 `pants --no-pantsd export-codegen //package/claude-cpu-cap/daemon:install` runs this entry. `--home`, `--node` and `--bundle` override the
 folders and files the task uses, which is how the tests install into disposable homes. A failed start leaves the old
 `current` copy in place and prints why; nothing here restarts a service unit.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { runInstallCommand, } from './install-command.ts';

try {
  /**
   Arguments the process was started with.
   */
  const { argv: processArguments } = process;
  /**
   Arguments after the script name.
   */
  const argv = processArguments.slice(2,);
  /**
   What this run installed.
   */
  const result = await runInstallCommand({
    argv,
  },);
  console.log(`installed ${result.installedBundlePath}`,);
  if (result.currentChanged) {
    console.log(
      `current now points at releases/${result.releaseName}${
        result.previousTarget === undefined ? '' : ` (was ${result.previousTarget})`
      }`,
    );
  } else {
    console.log(`current already pointed at releases/${result.releaseName}`,);
  }
  for (const releaseName of result.removedReleaseNames) {
    console.log(`removed older release ${releaseName}`,);
  }
  for (const warning of result.removalWarnings) {
    console.error(`claude-cpu-cap install: warning: ${warning}`,);
  }
  console.log('run systemctl --user restart claude-cpu-watch.service to start the installed copy',);
}
catch (error) {
  console.error(`claude-cpu-cap install: ${caughtValueText(error,)}`,);
  process.exitCode = 1;
}
