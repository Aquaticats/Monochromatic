/**
 The body shared by the "Write the release notes" steps of the product release workflows: reads the values every product's
 notes use from the environment, fills the product's template, writes `notes.md` and prints it.

 Imports only `node:` modules and sibling files that do, because the release job runs it on the runner's own Node.

 @module
 */

import { writeFile, } from 'node:fs/promises';

import { requiredEnvironment, } from './github-actions-step-support.ts';

/**
 The values every product's notes placeholders are filled with.
 */
export type ReleaseNoteValues = {
  /**
   The released version.
   */
  readonly version: string;
  /**
   The commit the release is built from.
   */
  readonly sha: string;
  /**
   The URL of the workflow run that built it.
   */
  readonly runUrl: string;
  /**
   The release's tag.
   */
  readonly tag: string;
  /**
   The repository's owner and name.
   */
  readonly repository: string;
};

/**
 Reads the note values the release job's step environment carries.

 @returns The values, in the order a notes template names their placeholders

 @throws {@link StepExitError} With status 1 when any of the variables is unset

 @example
 ```ts
 const values = releaseNoteValuesFromEnvironment();
 ```
 */
export function releaseNoteValuesFromEnvironment(): ReleaseNoteValues {
  return {
    version: requiredEnvironment('VERSION',),
    sha: requiredEnvironment('SHA',),
    runUrl: requiredEnvironment('RUN_URL',),
    tag: requiredEnvironment('TAG',),
    repository: requiredEnvironment('REPO',),
  };
}

/**
 Writes `notes.md` from the values of the run and prints the notes.

 @param notesOf - Builds the notes from the values of the run

 @throws {@link StepExitError} With status 1 when a value is unset or a program the notes builder reads fails

 @example
 ```ts
 await writeReleaseNotes(systemMonitorReleaseNotes);
 ```
 */
export async function writeReleaseNotes(
  notesOf: (values: ReleaseNoteValues,) => Promise<string> | string,
): Promise<void> {
  /**
   The notes with every value in place.
   */
  const notes = await notesOf(releaseNoteValuesFromEnvironment(),);
  await writeFile(
    'notes.md',
    notes,
    'utf8',
  );
  process.stdout
    .write(notes,);
}
