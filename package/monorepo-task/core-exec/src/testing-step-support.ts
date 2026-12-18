/**
 Built testing seam for the workflow step support: the Windows program lookup and the `cmd.exe` escaping a step uses
 to start a batch shim such as the `task-run` launcher.

 A seam of its own rather than a block in `testing.ts`: that file is at its `eslint/max-lines` budget, as
 `testing-music-player-release.ts` records. Every name re-exported here is internal and carries no compatibility
 promise.

 @module
 */

export {
  escapeWindowsBatchArgument,
  escapeWindowsBatchFile,
} from './github-actions-step-support-windows-quoting.ts';
export {
  windowsProgramLaunch,
  type ProgramLaunch,
} from './github-actions-step-support-windows-program.ts';
