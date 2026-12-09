/**
 The file at a shell command's standard error: the command every call runs, the path of the file it writes, the words the command
 wrote there, the text a result carries them in, and the arming of the extension Pi loads with it.

 Kept in a file of its own, as the other surfaces are, so no one list outgrows the line budget a file is allowed.

 @module
 */

export {
  type ArmingOfTheFileAtACommandsStandardError,
  armTheFileAtACommandsStandardError,
  commandWhoseStandardErrorIsAFile,
  fileOfOneCallsStandardError,
  textWithTheCommandsOwnWords,
  wordsACommandWroteToItsStandardError,
} from './a-commands-standard-error-goes-to-a-file-extension.ts';
export {
  A_COMMANDS_STANDARD_ERROR_GOES_TO_A_FILE_ENTRY_NAME,
  aCommandsStandardErrorGoesToAFileArguments,
} from './a-commands-standard-error-goes-to-a-file-in-pi.ts';
