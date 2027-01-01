/**
 The exit status a `run-commit` guest script uses when it ends before the
 caller's command line starts, so the host keeps no template from a run that
 never reached its command.

 @module
 */

//region Status

/**
 Exit status meaning the guest failed during checkout or preparation, before
 the caller's command started; no worktree template is saved from such a run.
 */
export const RUN_COMMIT_COMMAND_NOT_STARTED_EXIT_STATUS = 125;

//endregion Status
