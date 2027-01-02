/**
 The one line that starts a job user's GitHub runner under its sandbox
 profile, in its own runner folder, so every process the job starts inherits
 the profile.

 @module
 */

//region Runner command

/**
 Quotes one path as one shell word.

 @param word - path to quote

 @returns quoted word
 */
function shellWord(word: string,): string {
  return `'${word.replaceAll('\'', `'\\''`,)}'`;
}

/**
 Builds the line that starts `run.sh` under `sandbox-exec` with the job
 user's profile, from inside the runner folder.

 @param profilePath - sandbox profile the runner runs under

 @param runnerFolder - folder holding `run.sh` and the runner's own files

 @returns shell line that starts the runner sandboxed
 */
export function macosJobUserRunnerCommand({
  profilePath,
  runnerFolder,
}: {
  readonly profilePath: string;
  readonly runnerFolder: string;
},): string {
  return `cd ${shellWord(runnerFolder,)} && /usr/bin/sandbox-exec -f ${shellWord(profilePath,)} ./run.sh`;
}

//endregion Runner command
