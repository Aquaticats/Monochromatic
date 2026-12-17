/**
 Library surface of ending a shell command that holds a run's place without writing a byte: the idle limit and the measurements it
 stands on, the watch that ends one, the file the driver leaves its sentence in, the extension Pi loads to hand that sentence to the
 agent as the result of its call, and the process reads both make.

 Kept in a file of its own, as the other surfaces are, so no one list outgrows the line budget a file is allowed.

 @module
 */

export {
  IDLE_COMMAND_MILLISECONDS,
  IDLE_COMMAND_MILLISECONDS_VARIABLE,
  IDLE_COMMAND_MINUTES,
  idleCommandMillisecondsOf,
} from './idle-command-constants.ts';
export {
  type IdleCommandEnding,
  type IdleCommandEndingRequest,
  startEndingIdleCommands,
} from './idle-commands-of-a-run.ts';
export {
  type KillOfACommand,
  detachedRootsOfPi,
  killProcessTreeOfACommand,
  processFolderOfTheMachine,
  unitOfTheRun,
} from './watched-processes-of-a-run.ts';
export {
  ENDED_COMMAND_FILE_NAME,
  ENDED_COMMAND_NOTICE_VARIABLE,
  endedCommandOfCall,
  endedCommandOfLine,
  endedCommandsFileIn,
  endedCommandsFileOfPiEnvironment,
  lineOfEndedCommand,
} from './ended-commands-file-of-a-run.ts';
export {
  ENDED_COMMAND_NOTICE_ENTRY_NAME,
  endedCommandNoticeArguments,
} from './ended-command-notice-in-pi.ts';
export {
  armTheEndedCommandNotice,
  type ArmingOfTheEndedCommandNotice,
  type EndedCommandResult,
  resultOfEndedCommand,
  sentenceOfEndedCommand,
} from './ended-command-notice-extension.ts';
export {
  NO_FIELDS_IN_THAT_STAT_LINE,
  NO_PROCESS_IN_THAT_FOLDER,
  NO_WCHAR,
  NOTHING_READ_FROM_THAT_RECORD,
  childPidsOf,
  processOf,
  processesOfACommand,
  type ProcessOfACommand,
} from './processes-of-a-command.ts';
export {
  aUnitHasAProcess,
  unitsACommandWaitsOn,
} from './units-a-command-waits-on.ts';
export { durationTextOf, } from './duration-text-of.ts';
