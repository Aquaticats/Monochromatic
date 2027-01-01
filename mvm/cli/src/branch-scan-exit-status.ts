/**
 The exit statuses of `mvm scan-a-branch`, kept apart from the scan itself so the
 command line reads one without loading every scan module.

 @module
 */

//region The statuses a scan exits with

/**
 What a scan exits with when it found nothing of a refusing class.
 */
export const CLEAN_EXIT_STATUS = 0;

/**
 What a scan exits with when it found something of a refusing class, which is a
 status of its own so the caller can tell a finding from a failure.
 */
export const FINDINGS_EXIT_STATUS = 1;

/**
 What a scan exits with when it could not read the branch it was asked about, so
 a failure to scan never reads as a clean branch.
 */
export const REFUSAL_EXIT_STATUS = 2;

//endregion The statuses a scan exits with
