/**
 The "Write the release notes" step of the `release` job of `.github/workflows/music-player-release.yml`: fills the
 run's values and the version's changelog entry into the notes text, and writes `notes.md` for the step that creates
 the release.

 The Alpine release the musl archives promise is read from their `INSTALL.txt`; both archives of a release must name the
 same one. A dry run may build only some platforms, so an archive the run did not build is not read; a release always
 builds both, which the plan step of the detect job refuses otherwise, and the check of the release files has already
 refused anything the plan did not promise.

 Imports only `node:` modules and sibling files that do, because the workflow runs it before any dependency is
 installed.

 @module
 */

import { writeFile, } from 'node:fs/promises';

import {
  annotationDataOf,
  failWith,
  pathFacts,
  readTextIfPresent,
  refuseOnStandardOutput,
  requiredEnvironment,
  runProgram,
  say,
  StepExitError,
} from './github-actions-step-support.ts';
import { RELEASE_NOTES_TEMPLATE, } from './music-player-release-notes-template.ts';
import {
  muslLegs,
  PLATFORMS,
} from './music-player-release-platforms.ts';

//region Names

/**
 File the notes are written into, which the step that creates the release reads.
 */
export const NOTES_FILE = 'notes.md';

/**
 Folder that holds one changelog entry per version.
 */
const CHANGELOG_DIRECTORY = 'package/music-player/changelog';

/**
 What the notes say for the Alpine release when the run built no musl archive.
 */
const NO_ALPINE_ARCHIVE = '(no Alpine archive in this run)';

/**
 The line of the notes text that stands for the changelog entry.
 */
const CHANGES_LINE = '@CHANGES@';

/**
 Start of the line of `INSTALL.txt` that names the Alpine release.
 */
const INSTALL_ALPINE_PREFIX = 'Needs Alpine ';

/**
 What follows the version on that line.
 */
const INSTALL_ALPINE_SUFFIX = ' or newer ';

//endregion Names

//region Reading the Alpine release

/**
 Whether text is one or more ASCII digits.

 @param text - Text to test

 @returns True for a non-empty run of `0` to `9`

 @example
 ```ts
 isDigits('25',); // true
 ```
 */
function isDigits(text: string,): boolean {
  if (text === '')
    return false;
  for (const character of text) {
    if ((character < '0') || (character > '9'))
      return false;
  }
  return true;
}

/**
 The Alpine releases an `INSTALL.txt` names, one per line of the form `Needs Alpine <major>.<minor> or newer ...`, joined
 by line breaks, so two such lines read as one value no other archive can match.

 @param installText - Text of `INSTALL.txt`

 @returns The release such as `3.25`, or nothing when no line names one

 @example
 ```ts
 const branch = alpineBranchOf('Needs Alpine 3.25 or newer (musl).',); // '3.25'
 ```
 */
export function alpineBranchOf(installText: string,): string {
  return installText.split('\n',)
    .flatMap(function branchOfLine(line: string,): readonly string[] {
      if (!line.startsWith(INSTALL_ALPINE_PREFIX,))
        return [];
      /**
       What follows the prefix.
       */
      const rest = line.slice(INSTALL_ALPINE_PREFIX.length,);
      /**
       Where the version ends.
       */
      const end = rest.indexOf(INSTALL_ALPINE_SUFFIX,);
      if (end === (-1))
        return [];
      /**
       The text between the prefix and the suffix, split at its dots.
       */
      const parts = rest.slice(
        0,
        end,
      )
        .split('.',);
      return (parts.length === 2) && parts.every(isDigits,) ? [parts.join('.',),] : [];
    },)
    .join('\n',);
}

/**
 Reads the Alpine release from whichever musl archives this run built.

 @param version - Product version, which the archive names carry

 @param assets - Folder the release files were downloaded into

 @returns The release both archives name, or the words for a run without one

 @throws {@link StepExitError} With status 1 when an archive names no release or the two differ, or with `tar`'s status
 when an archive has no `INSTALL.txt`

 @example
 ```ts
 const branch = await alpineReleaseOfArchives({ version: '0.1.21', assets: 'assets', },);
 ```
 */
async function alpineReleaseOfArchives(
  {
    version,
    assets,
  }: {
    readonly version: string;
    readonly assets: string;
  },
): Promise<string> {
  /**
   The folder name of each musl archive the release holds, in the platform table's order.
   */
  const stages = muslLegs(PLATFORMS,)
    .map(function stageOf(leg,): string {
      return `music-player-${version}-linux-musl-${leg.arch}`;
    },);
  /**
   The release named by the archives read so far, empty before the first.
   */
  const branch = await stages.reduce(
    async function readNext(
      previous: Promise<string>,
      stage: string,
    ): Promise<string> {
      /**
       The release named so far.
       */
      const known = await previous;
      /**
       The archive of this stage.
       */
      const archive = `${assets}/${stage}.tar.gz`;
      if (!(await pathFacts(archive,)).isFile)
        return known;
      /**
       The archive's `INSTALL.txt`.
       */
      const install = await runProgram({
        file: 'tar',
        args: [
          '--extract',
          '--gzip',
          '--to-stdout',
          '--file',
          archive,
          `${stage}/INSTALL.txt`,
        ],
        captureStdout: true,
        cwd: process.cwd(),
      },);
      if (install.status !== 0)
        throw new StepExitError(install.status,);
      /**
       The release this archive names.
       */
      const named = alpineBranchOf(install.stdout,);
      if ((named === '') || ((known !== '') && (named !== known)))
        refuseOnStandardOutput(`::error::The INSTALL.txt of ${stage}.tar.gz names Alpine '${annotationDataOf({ text: named, },)}'; both musl archives must name one stable release.`,);
      return named;
    },
    Promise.resolve('',),
  );
  return branch === '' ? NO_ALPINE_ARCHIVE : branch;
}

//endregion Reading the Alpine release

//region Filling the text

/**
 The values of one run that the notes text has a placeholder for.
 */
export type ReleaseNotesValues = {
  /**
   Product version.
   */
  readonly version: string;
  /**
   Oldest Alpine release the musl archives run on.
   */
  readonly alpineBranch: string;
  /**
   Commit the release is built from.
   */
  readonly sha: string;
  /**
   Address of the workflow run.
   */
  readonly runUrl: string;
  /**
   Tag of the release.
   */
  readonly tag: string;
  /**
   `owner/name` of the repository.
   */
  readonly repository: string;
  /**
   SHA-256 of the Android release certificate.
   */
  readonly certificate: string;
};

/**
 Fills the notes text. The values are put in as they are, and the changelog entry replaces its line without being read
 for placeholders, so punctuation and examples in it stay literal.

 @param values - The run's values

 @param changelog - Text of the version's changelog entry, empty when the version has none

 @returns The notes

 @example
 ```ts
 const notes = releaseNotes({ values, changelog: '## Since 0.1.20\n', },);
 ```
 */
export function releaseNotes(
  {
    values,
    changelog,
  }: {
    readonly values: ReleaseNotesValues;
    readonly changelog: string;
  },
): string {
  /**
   Each placeholder with its value.
   */
  const substitutions = [
    [
      '@VERSION@',
      values.version,
    ],
    [
      '@ALPINE_BRANCH@',
      values.alpineBranch,
    ],
    [
      '@SHA@',
      values.sha,
    ],
    [
      '@RUN_URL@',
      values.runUrl,
    ],
    [
      '@TAG@',
      values.tag,
    ],
    [
      '@REPO@',
      values.repository,
    ],
    [
      '@CERT@',
      values.certificate,
    ],
  ] as const;
  /**
   The text with every value in place; `split` and `join` take a value as it is, where a replacement string would read
   `$` in it.
   */
  const filled = substitutions.reduce(
    function fill(
      text: string,
      [placeholder, value,]: readonly [
        string,
        string,
      ],
    ): string {
      return text.split(placeholder,)
        .join(value,);
    },
    RELEASE_NOTES_TEMPLATE,
  );
  return filled.split(`${CHANGES_LINE}\n`,)
    .join(changelog,);
}

//endregion Filling the text

/**
 Runs the whole step.

 @throws {@link StepExitError} With status 1 when a real release has no changelog text or the musl archives do not name
 one Alpine release

 @example
 ```ts
 await writeReleaseNotes();
 ```
 */
export async function writeReleaseNotes(): Promise<void> {
  /**
   Digest of the Android release certificate, which the notes print for users to check.
   */
  const certificate = requiredEnvironment('EXPECTED_ANDROID_CERT_SHA256',);
  /**
   Product version.
   */
  const version = requiredEnvironment('VERSION',);
  /**
   The changelog entry of this version.
   */
  const changes = `${CHANGELOG_DIRECTORY}/${version}.md`;
  /**
   Its text, empty when the version has none, which only a dry run accepts.
   */
  const changelog = await readTextIfPresent(changes,);
  if ((requiredEnvironment('DRY_RUN',) === 'false') && (changelog.trim() === '')) {
    failWith({
      message: `::error::${changes} holds no text. A real release needs the version's changelog entry; write it and commit it with the version bump.`,
      status: 1,
    },);
  }
  /**
   The notes.
   */
  const notes = releaseNotes({
    values: {
      version,
      alpineBranch: await alpineReleaseOfArchives({
        version,
        assets: process.env
          .ASSETS
          ?? 'assets',
      },),
      sha: requiredEnvironment('SHA',),
      runUrl: requiredEnvironment('RUN_URL',),
      tag: requiredEnvironment('TAG',),
      repository: requiredEnvironment('REPO',),
      certificate,
    },
    changelog,
  },);
  await writeFile(
    NOTES_FILE,
    notes,
    'utf8',
  );
  // The log shows what will be published, a dry run's only output of the notes.
  say(notes.endsWith('\n',) ? notes.slice(
    0,
    -1,
  ) : notes,);
}
