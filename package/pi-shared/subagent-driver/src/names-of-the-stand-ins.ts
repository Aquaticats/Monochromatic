/**
 The links this run's guard puts first on its `PATH`, the variables that name the real tools for them, and the file a refused call is
 noted in: the pieces the driver arms a run with and the stand-in reads.

 One entry answers both links: it reads the program's name out of the link's own path, so the two programs share one body and one
 folder.

 @module
 */

import type { SystemManagerProgram } from './reading-the-words-of-a-call-to-the-system-manager.ts';

//region Constants

/**
 The folder this run's guard makes inside the run folder, named here so the links and the driver's line agree.
 */
export const STAND_IN_FOLDER_NAME = 'stand-ins-for-the-system-manager';

/**
 The stand-in's entry, which sits beside the driver's own entry and answers whichever link named it.
 */
export const STAND_IN_ENTRY_NAME = 'system-manager-guard-stand-in';

/**
 The programs a run reaches through that entry, which are also the links' own names.
 */
export const STAND_IN_PROGRAMS: readonly SystemManagerProgram[] = [
  'systemctl',
  'systemd-run',
];

/**
 The variable that hands the stand-in the real `systemctl`'s path, so it never has to look for the tool on a `PATH` it is first on.
 */
export const REAL_SYSTEMCTL_VARIABLE = 'MONOCHROMATIC_REAL_SYSTEMCTL';

/**
 The variable that hands the stand-in the real `systemd-run`'s path.
 */
export const REAL_SYSTEMD_RUN_VARIABLE = 'MONOCHROMATIC_REAL_SYSTEMD_RUN';

/**
 The variable that names the file a refused call is noted in, which is inside the run's own folder.
 */
export const CALLS_REFUSED_VARIABLE = 'MONOCHROMATIC_SYSTEM_MANAGER_REFUSALS';

/**
 The name of that file inside the run folder.
 */
export const CALLS_REFUSED_FILE_NAME = 'system-manager-refusals.jsonl';

/**
 Each program's real-tool variable, which the driver fills in and the stand-in reads.
 */
export const REAL_TOOL_VARIABLE_OF: Readonly<Record<SystemManagerProgram, string>> = {
  'systemctl': REAL_SYSTEMCTL_VARIABLE,
  'systemd-run': REAL_SYSTEMD_RUN_VARIABLE,
};

//endregion Constants
