/**
 The system-manager guard a run is armed with: the links that stand in front of `systemctl`, `systemd-run` and the four names this
 machine links to `systemctl`, the shell those links point at, the table of options those tools read, the reading of one call, the
 decision about it, and what the shell's entry answers with. `system-manager-guard-of-a-run.ts` is that entry, and
 `system-manager-guard-stand-in.ts` is the entry a run armed before 2026-11-30 still holds a link to: neither is exported, because
 a caller reaches each of them only as a program.

 Kept in a file of its own because `index-of-starting-a-run.ts` had come to the line budget a file is allowed, and this is the group
 that grows when the guard learns another name.

 @module
 */

export {
  type ArmingOfTheStandIns,
  armingOfTheStandIns,
  FOLDERS_THE_REAL_TOOLS_ARE_IN,
  realToolPathOf,
} from './arming-the-stand-ins-of-a-run-from-the-copy-in-its-folder.ts';

export {
  type AFileOfTheGuardsCopy,
  copyOfTheGuardMadeIn,
  THE_PACKAGES_THE_GUARD_IMPORTS_FOLDER_NAME,
  type TheCommitAGuardsCopyWasMadeFrom,
  type TheGuardsCopy,
} from './copying-a-runs-own-guard.ts';

export {
  ARMED_FROM_FILE_NAME,
  FILES_THE_GUARDS_COPY_HOLDS,
  GUARD_ENTRY_FILE_NAME,
  PACKAGES_THE_GUARDS_COPY_HOLDS,
  THE_GUARDS_SOURCE_FOLDER_NAME,
} from './names-of-a-runs-own-guard.ts';

export { guardsSourceFolderOf, } from './the-folder-a-runs-guard-is-read-from.ts';

export {
  CALLS_REFUSED_FILE_NAME,
  CALLS_REFUSED_VARIABLE,
  isAProgramThatEndsTheMachine,
  LINK_NAMES_OF_THE_GUARD,
  PROGRAMS_THAT_END_THE_MACHINE,
  REAL_SYSTEMCTL_VARIABLE,
  REAL_SYSTEMD_RUN_VARIABLE,
  REAL_TOOL_VARIABLE_OF,
  STAND_IN_ENTRY_NAME,
  STAND_IN_FOLDER_NAME,
  STAND_IN_PROGRAMS,
  UNITS_STARTED_FILE_NAME,
  UNITS_STARTED_VARIABLE,
  UNIT_PREFIX_VARIABLE,
  callAsWritten,
  type AProgramTheGuardStandsInFor,
  type MachineEndingProgram,
} from './names-of-the-stand-ins.ts';

export {
  type DecisionOfACallToTheSystemManager,
  decisionOfACallToTheSystemManager,
  SLICE_WORD_OF_A_RUNS_UNIT,
  SYSTEM_MANAGER_REFUSAL_EXIT_STATUS,
  type UnitNamingOfACall,
} from './refusal-of-a-call-to-the-system-manager.ts';

export {
  missingRequiredPropertiesIn,
  notePropertyAssignment,
  refusedForAUnitWithoutProperties,
  REQUIRED_PROPERTIES_OF_A_UNIT,
  type RequiredUnitProperty,
  unitNameWithItsType,
} from './required-properties-of-a-unit-the-guard-starts.ts';

export {
  OPTIONS_OF_SYSTEMCTL,
  OPTIONS_OF_SYSTEMD_RUN,
  type OptionArity,
  type OptionOfATool,
  SYSTEMD_RELEASE_OF_THE_OPTION_TABLES,
  VERBS_OF_SYSTEMCTL_THAT_ONLY_READ,
} from './options-the-system-manager-tools-accept.data.ts';

export {
  readTheWordsOfACall,
  type ReadingOfTheWords,
  type ScopeOfACall,
  type SystemManagerProgram,
} from './reading-the-words-of-a-call-to-the-system-manager.ts';

export {
  type BecomingTheRealTool,
  type OutcomeOfAStandInCall,
  outcomeOfACallToTheSystemManager,
  pathOfTheRealTool,
  programOfThisStandIn,
} from './the-call-a-stand-in-runs.ts';

export {
  type TheCallAStandInWasGiven,
  theCallAStandInWasGiven,
} from './the-call-a-stand-in-was-given.ts';

export {
  PASSES_THE_CALL_ON_SCRIPT_NAME,
  passesTheCallOnScript,
  writeThePassesTheCallOnScript,
} from './the-call-a-stand-in-passes-on.ts';
