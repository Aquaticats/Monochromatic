#!/usr/bin/env node

/**
 The "Create the build release with every asset at once" step of `.github/workflows/site-publish.yml`: the origin's
 commit point. It is one release in the builds repository holding every asset at once, because immutable releases forbid
 adding files later.

 The design's five steps, in its order: the notes (written before the call that reads them), the archive of the whole
 `dist/`, the manifest of its checksum in `sha256sum`'s own format, the detached signature over that manifest, and one
 `gh release create` call carrying all three assets. `--target` is left out on purpose: an empty repository has no
 commit for a tag to name, so the builds repository is created with an initial commit and the tag forms from that
 branch's head.

 Reads `BUILD`, `COMMIT`, `SITE_BUILDS_GPG_KEY`, `SITE_BUILDS_GPG_PASSPHRASE`, the `GH_TOKEN` `gh` reads, and the
 runner's `GITHUB_SERVER_URL`, `GITHUB_REPOSITORY` and `GITHUB_RUN_ID`. Runs at the repository root with the built site
 downloaded into `package/ssg/aquati.cat/dist`, and writes `notes.md`, the archive, `SHA256SUMS` and `SHA256SUMS.gpg`
 there, the last three of which the job hands to the mirror job.

 The key and the passphrase reach `gpg` through its standard input, never its command line, so neither is in `ps`.

 Imports only `node:` modules and sibling files that do, because the release job runs it on the runner's own Node with no
 dependency installed.

 @example
 ```bash
 node package/monorepo-task/core-exec/src/site-publish-create-release.ts
 ```
 */

import {
  readFile,
  writeFile,
} from 'node:fs/promises';

import {
  jsonAt,
  pathFacts,
  requiredEnvironment,
  runProgram,
  runStep,
  say,
} from './github-actions-step-support.ts';
import {
  BUILD_COMMIT_DIGITS,
  BUILD_PATTERN,
  FULL_COMMIT_DIGITS,
} from './site-publish-build-id.ts';

//region What the release is made of

/**
 The repository the release is created in.
 */
const BUILDS_REPOSITORY = 'Aquaticats/aquati.cat-builds';

/**
 The built site, as the download step of the release job leaves it.
 */
const DIST_DIRECTORY = 'package/ssg/aquati.cat/dist';

/**
 The site's own manifest inside the built site, which names the build.
 */
const MANIFEST_PATH = `${DIST_DIRECTORY}/site-build.json`;

/**
 The asset that holds the archive's checksum.
 */
const CHECKSUMS_NAME = 'SHA256SUMS';

/**
 The asset that holds the signature over {@link CHECKSUMS_NAME}.
 */
const CHECKSUMS_SIGNATURE_NAME = 'SHA256SUMS.gpg';

/**
 The file the release notes are written to.
 */
const NOTES_NAME = 'notes.md';

//endregion What the release is made of

/**
 Runs one program of the release and refuses the release when it does not answer 0.

 @param program - Program name, found on `PATH`

 @param args - Its arguments, none of which may hold a secret

 @param input - Text for its standard input, which is how a secret reaches it

 @returns What the program printed to standard output; standard error passes through to the step's log

 @throws {@link Error} When the program cannot be started or does not answer 0
 */
async function runOrRefuse(
  {
    program,
    args,
    input,
  }: {
    readonly program: string;
    readonly args: readonly string[];
    readonly input?: string;
  },
): Promise<string> {
  /**
   What the program left.
   */
  const answer = await runProgram({
    file: program,
    args,
    captureStdout: true,
    reportStartFailure: false,
    cwd: process.cwd(),
    ...(input === undefined ? {} : { input, }),
  },);
  if (answer.startErrorCode !== undefined) {
    throw new Error(`The release step could not start ${program}: ${answer.startErrorCode}. Nothing was released.`,);
  }
  if (answer.status !== 0) {
    throw new Error(
      `${program} ${args.join(' ',)} answered ${answer.status}. Nothing was released, and no half-uploaded release is left behind: gh release create makes a draft first and publishes it only after every asset is attached.`,
    );
  }
  return answer.stdout;
}

/**
 Refuses a build id or a commit the release would not be able to name one build with.

 @param build - Build id the build job stamped

 @param commit - Commit the build job published

 @throws {@link Error} When either has the wrong shape, or the two name different commits
 */
function checkBuildAndCommit(
  {
    build,
    commit,
  }: {
    readonly build: string;
    readonly commit: string;
  },
): void {
  if (!BUILD_PATTERN.test(build,)) {
    throw new Error(`The build id '${build}' is not the shape the build job stamps (date fields, then twelve hex digits). Nothing was released.`,);
  }
  if (commit.length !== FULL_COMMIT_DIGITS) {
    throw new Error(`The commit '${commit}' is not a full ${FULL_COMMIT_DIGITS}-digit lowercase hex hash. Nothing was released.`,);
  }
  /**
   The digits of the commit a build id of it ends with.
   */
  const commitPrefix = commit.slice(
    0,
    BUILD_COMMIT_DIGITS,
  );
  if (!build.endsWith(commitPrefix,)) {
    throw new Error(
      `The build id ${build} does not end with ${commitPrefix}, the commit's first ${BUILD_COMMIT_DIGITS} hex digits, so the release would name two different builds. Nothing was released.`,
    );
  }
}

/**
 Refuses a downloaded tree that is not the build this run stamped.

 @param build - Build id this run stamped

 @throws {@link Error} When the manifest is absent, is not JSON, or names another build
 */
async function checkDownloadedSite(build: string,): Promise<void> {
  /**
   Whether the download put the site where this step packs it from.
   */
  const { exists, } = await pathFacts(MANIFEST_PATH,);
  if (!exists) {
    throw new Error(
      `${MANIFEST_PATH} is not there, so the downloaded artifact is not the tree the build job uploaded. Nothing was released; read the artifact download step of this job.`,
    );
  }
  /**
   The manifest's text.
   */
  const text = await readFile(
    MANIFEST_PATH,
    'utf8',
  );
  /**
   The build the manifest names, or nothing when it names none.
   */
  const manifestBuild = jsonAt({
    value: JSON.parse(text,) as unknown,
    keys: ['build',],
  },);
  if (manifestBuild !== build) {
    throw new Error(
      `${MANIFEST_PATH} names build ${String(manifestBuild,)} and this run stamped ${build}. Nothing was released: the release would carry a tree that answers another build than the one every check asks for.`,
    );
  }
}

await runStep(async function createSiteBuildRelease(): Promise<void> {
  /**
   The build id the build job stamped.
   */
  const build = process.env
    .BUILD
    ?? '';
  /**
   The commit the build job built.
   */
  const commit = process.env
    .COMMIT
    ?? '';
  checkBuildAndCommit({
    build,
    commit,
  },);
  await checkDownloadedSite(build,);
  /**
   The archive asset's name.
   */
  const archiveName = `aquati.cat_${build}.tar`;
  /**
   This run's page, where the sweep report the notes name is kept.
   */
  const runUrl = `${requiredEnvironment('GITHUB_SERVER_URL',)}/${requiredEnvironment('GITHUB_REPOSITORY',)}/actions/runs/${
    requiredEnvironment('GITHUB_RUN_ID',)
  }`;
  // 1. The release notes, written before the call that reads them.
  await writeFile(
    NOTES_NAME,
    [
      `aquati.cat ${build}`,
      '',
      `Commit: ${commit}`,
      `Sweep report: ${runUrl}`,
      '',
      `Assets: ${archiveName} (the whole dist/, compression companions included), ${CHECKSUMS_NAME}, ${CHECKSUMS_SIGNATURE_NAME}.`,
      'The archive names its members in sorted order with a fixed owner, so the same tree always packs the same archive.',
      '',
    ].join('\n',),
  );
  // 2. The archive, from the artifact's own bytes.
  await runOrRefuse({
    program: 'tar',
    args: [
      '--create',
      '--file',
      archiveName,
      `--directory=${DIST_DIRECTORY}`,
      '--sort=name',
      '--owner=0',
      '--group=0',
      '--numeric-owner',
      '.',
    ],
  },);
  // 3. The manifest, in sha256sum's own format (sysupdate.d(5), "SHA256SUMS manifest files").
  await writeFile(
    CHECKSUMS_NAME,
    await runOrRefuse({
      program: 'sha256sum',
      args: [
        '--binary',
        archiveName,
      ],
    },),
  );
  // 4. The detached signature over the manifest, the key and the passphrase through gpg's standard input.
  await runOrRefuse({
    program: 'gpg',
    args: [
      '--batch',
      '--yes',
      '--import',
    ],
    input: process.env
      .SITE_BUILDS_GPG_KEY
      ?? '',
  },);
  await runOrRefuse({
    program: 'gpg',
    args: [
      '--batch',
      '--yes',
      '--pinentry-mode=loopback',
      '--passphrase-fd=0',
      '--detach-sign',
      '--output',
      CHECKSUMS_SIGNATURE_NAME,
      CHECKSUMS_NAME,
    ],
    input: process.env
      .SITE_BUILDS_GPG_PASSPHRASE
      ?? '',
  },);
  // 5. One call, every asset, with the token of the builds repository.
  await runOrRefuse({
    program: 'gh',
    args: [
      'release',
      'create',
      build,
      archiveName,
      CHECKSUMS_NAME,
      CHECKSUMS_SIGNATURE_NAME,
      '--repo',
      BUILDS_REPOSITORY,
      '--title',
      `aquati.cat ${build}`,
      '--notes-file',
      NOTES_NAME,
      '--latest',
    ],
  },);
  say(`Released ${build} into ${BUILDS_REPOSITORY} with ${archiveName}, ${CHECKSUMS_NAME} and ${CHECKSUMS_SIGNATURE_NAME}.`,);
},);
