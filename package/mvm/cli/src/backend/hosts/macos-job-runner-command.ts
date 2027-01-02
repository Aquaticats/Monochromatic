/**
 The one line that starts a job user's GitHub runner under its sandbox
 profile, in its own runner folder, so every process the job starts inherits
 the profile.

 @module
 */

//region Runner command

import {
  shellQuote,
} from '@monochromatic-dev/shell-argument-core/ts/shell-quote.ts';

/**
 Builds the line that starts `run.sh` under `sandbox-exec` with the job
 user's profile, from inside the runner folder.

 @param profilePath - sandbox profile the runner runs under

 @param runnerFolder - folder holding `run.sh` and the runner's own files

 @returns shell line that starts the runner sandboxed

 @example
 ```ts
 macosJobUserRunnerCommand({ profilePath: '/var/db/macos-job-users/jobuser/job-user.sb', runnerFolder: '/Volumes/MacData/job-users/jobuser/work/runner' });
 ```
 */
export function macosJobUserRunnerCommand({
  profilePath,
  runnerFolder,
}: {
  readonly profilePath: string;
  readonly runnerFolder: string;
},): string {
  return `cd ${shellQuote(runnerFolder,)} && /usr/bin/sandbox-exec -f ${shellQuote(profilePath,)} ./run.sh`;
}

//endregion Runner command
