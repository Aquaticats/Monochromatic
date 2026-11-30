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
  realToolPathOf,
} from './arming-the-stand-ins-of-a-run.ts';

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
  type AProgramTheGuardStandsInFor,
  type MachineEndingProgram,
} from './names-of-the-stand-ins.ts';

export {
  type DecisionOfACallToTheSystemManager,
  decisionOfACallToTheSystemManager,
  SYSTEM_MANAGER_REFUSAL_EXIT_STATUS,
} from './refusal-of-a-call-to-the-system-manager.ts';

export {
  OPTIONS_OF_SYSTEMCTL,
  OPTIONS_OF_SYSTEMD_RUN,
  type OptionArity,
  type OptionOfATool,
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
  PASSES_THE_CALL_ON_SCRIPT_NAME,
  passesTheCallOnScript,
  writeThePassesTheCallOnScript,
} from './the-call-a-stand-in-passes-on.ts';
