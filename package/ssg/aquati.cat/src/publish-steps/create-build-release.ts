#!/usr/bin/env node

/**
 The "Create the build release with every asset at once" step of `.github/workflows/site-publish.yml`.

 It runs the five steps the design writes in one place (package/ssg/aquati.cat/DESIGN.site-update-of-2026-12.md, Part 3,
 "The workflow", under `release`): the release notes, which are written before the call that reads them; the archive of
 the whole `dist/`, companions included; the manifest in `sha256sum`'s own format; the detached signature over that
 manifest; and one `gh release create` carrying all three assets, because the builds repository has immutable releases on
 and a later call cannot add a file.

 The release belongs to `Aquaticats/aquati.cat-builds`, so the call maps `SITE_BUILDS_TOKEN` to `GH_TOKEN`: the job's own
 `GITHUB_TOKEN` cannot reach another repository. `--target` is left out on purpose: an empty repository has no commit for a
 tag to name, so the builds repository is created with an initial commit and the tag forms from that branch's head.

 Reads `BUILD`, `COMMIT`, `GH_TOKEN`, `SITE_BUILDS_GPG_KEY`, `SITE_BUILDS_GPG_PASSPHRASE`, `GITHUB_SERVER_URL`,
 `GITHUB_REPOSITORY` and `GITHUB_RUN_ID` from the environment. Imports `node:` modules only, because the job runs it
 before any dependency is installed.

 @example
 ```bash
 BUILD=2026.12.03.041500-4f3a1b2c9d0e COMMIT=<sha> GH_TOKEN=<token> \
   SITE_BUILDS_GPG_KEY="$(cat key.asc)" SITE_BUILDS_GPG_PASSPHRASE=<passphrase> \
   node package/ssg/aquati.cat/src/publish-steps/create-build-release.ts
 ```
 */

import { spawnSync, } from 'node:child_process';
import {
  existsSync,
  readFileSync,
  writeFileSync,
} from 'node:fs';

/**
 The repository every site build is released into, which is another repository than this one.
 */
const BUILDS_REPOSITORY = 'Aquaticats/aquati.cat-builds';

/**
 The build manifest the `build` job writes into `dist/`, which this step reads before it releases anything.
 */
const MANIFEST_PATH = 'dist/site-build.json';

/**
 The directory the archive holds, which is the whole of `dist/`.
 */
const ARCHIVE_DIRECTORY = 'dist';

/**
 The name of the manifest `systemd-sysupdate` reads beside the archive.
 */
const MANIFEST_NAME = 'SHA256SUMS';

/**
 The name of the detached signature over that manifest.
 */
const MANIFEST_SIGNATURE_NAME = 'SHA256SUMS.gpg';

/**
 The name of the file the release notes are written into before `gh release create` reads it.
 */
const NOTES_NAME = 'notes.md';

/**
 Hex digits of the commit the build id's suffix carries, which is the suffix's whole length.
 */
const BUILD_COMMIT_DIGITS = 12;

/**
 A build id the `version` job could have stamped: date fields, then twelve hex digits.
 */
const BUILD_PATTERN = /^\d{4}\.\d{2}\.\d{2}\.\d{6}-[0-9a-f]{12}$/;

/**
 Hex digits of a full Git commit hash.
 */
const FULL_COMMIT_DIGITS = 40;

/**
 A full lowercase hex commit hash, and nothing else.
 */
const FULL_COMMIT_PATTERN = new RegExp(`^[0-9a-f]{${String(FULL_COMMIT_DIGITS,)}}$`,);

/**
 Reads a variable the runner sets for every step.

 @param name - Environment variable name

 @returns Its value

 @throws Error When the variable is absent, naming the step's environment
 */
function requiredEnvironment(name: string,): string {
  const value = process.env[name];
  if (value === undefined || value === '')
    throw new Error(
      `The environment variable ${name} is unset, and this step cannot run without it. Set it in the env block of the workflow step that runs this program; GitHub itself sets only the GITHUB_* and RUNNER_* names.`,
    );
  return value;
}

/**
 Runs one program of the five, and ends the step with its own words when it fails.

 Every program inherits this step's environment, so `GH_TOKEN` reaches `gh` and nothing else has to be forwarded.

 @param program - The program's name

 @param args - Its arguments

 @param stdin - What to write to its standard input, or nothing to leave that input closed

 @returns Everything it wrote to standard output, which is empty unless the caller asked for it

 @throws Error When the program cannot be started or answers anything but zero

 @example
 ```ts
 const digests = run('sha256sum', ['--binary', 'x.tar',], undefined,);
 ```
 */
function run(program: string, args: readonly string[], stdin?: string,): string {
  const answer = spawnSync(
    program,
    [...args,],
    {
      encoding: 'utf8',
      input: stdin,
      stdio: [stdin === undefined ? 'ignore' : 'pipe', 'pipe', 'inherit',],
    },
  );
  if (answer.error !== undefined) {
    throw new Error(
      `The release step could not start ${program}: ${String(answer.error,)}. Nothing was released.`,
    );
  }
  if (answer.status !== 0) {
    throw new Error(
      `${program} ${args.join(' ',)} answered ${String(answer.status,)}. Nothing was released, and no half-uploaded release is left behind: \`gh release create\` creates a draft first and publishes it only after every asset is attached.`,
    );
  }
  return answer.stdout ?? '';
}

/**
 Reads the build manifest back, so the released tree is the build the workflow stamped.

 @param build - The build id the `version` job stamped

 @throws Error When the manifest is absent or names another build, which is what a changed artifact layout looks like
 */
function assertManifestMatches(build: string,): void {
  if (!existsSync(MANIFEST_PATH,)) {
    throw new Error(
      `${MANIFEST_PATH} is not there, so the downloaded artifact is not the tree the build job uploaded from \`path: dist\`. Nothing was released; read the artifact download step of the release job.`,
    );
  }
  const manifest = JSON.parse(readFileSync(MANIFEST_PATH, 'utf8',),) as { readonly build?: unknown; };
  if (manifest.build !== build) {
    throw new Error(
      `${MANIFEST_PATH} names build ${String(manifest.build,)} and this run stamped ${build}. Nothing was released: the release would carry a tree that answers another build than the one every check asks for.`,
    );
  }
}

/**
 Writes the release notes, which have to exist before the call that reads them.

 @param build - The build id the `version` job stamped

 @param commit - The commit the build was made from
 */
function writeNotes({ build, commit, }: { readonly build: string; readonly commit: string; },): void {
  const runUrl = `${requiredEnvironment('GITHUB_SERVER_URL',)}/${requiredEnvironment('GITHUB_REPOSITORY',)}/actions/runs/${requiredEnvironment('GITHUB_RUN_ID',)}`;
  const notes = [
    `aquati.cat ${build}`,
    '',
    `Commit: ${commit}`,
    `Sweep report: ${runUrl}`,
    '',
    `Assets: aquati.cat_${build}.tar (the whole dist/, compression companions included), ${MANIFEST_NAME}, ${MANIFEST_SIGNATURE_NAME}.`,
    'The archive names its members in sorted order with a fixed owner, so the same tree always packs the same archive.',
    '',
  ].join('\n',);
  writeFileSync(NOTES_NAME, notes,);
}

/**
 Runs the five steps of the release, in the design's order.

 @throws Error From any step that fails, so the job fails rather than releasing half of a build
 */
function createRelease(): void {
  const build = requiredEnvironment('BUILD',);
  const commit = requiredEnvironment('COMMIT',);
  const gpgKey = requiredEnvironment('SITE_BUILDS_GPG_KEY',);
  const gpgPassphrase = requiredEnvironment('SITE_BUILDS_GPG_PASSPHRASE',);
  if (!BUILD_PATTERN.test(build,)) {
    throw new Error(
      `The build id '${build}' is not the shape the version job stamps (date fields, then twelve hex digits). Nothing was released.`,
    );
  }
  if (!FULL_COMMIT_PATTERN.test(commit,)) {
    throw new Error(
      `The commit '${commit}' is not a full ${String(FULL_COMMIT_DIGITS,)}-digit lowercase hex hash. Nothing was released.`,
    );
  }
  const commitPrefix = commit.slice(0, BUILD_COMMIT_DIGITS,);
  if (!build.endsWith(commitPrefix,)) {
    throw new Error(
      `The build id ${build} does not end with ${commitPrefix}, the commit's first ${String(BUILD_COMMIT_DIGITS,)} hex digits, so the release would name two different builds. Nothing was released.`,
    );
  }
  assertManifestMatches(build,);
  const archiveName = `aquati.cat_${build}.tar`;

  // 1. The release notes, written before the call that reads them.
  writeNotes({ build, commit, },);

  // 2. The archive, from the artifact's own bytes, in a stable member order so one tree packs one archive.
  run('tar', [
    '--create',
    '--file',
    archiveName,
    `--directory=${ARCHIVE_DIRECTORY}`,
    '--sort=name',
    '--owner=0',
    '--group=0',
    '--numeric-owner',
    '.',
  ],);

  // 3. The manifest, in sha256sum's own format (sysupdate.d(5), "SHA256SUMS manifest files").
  writeFileSync(MANIFEST_NAME, run('sha256sum', ['--binary', archiveName,],),);

  // 4. The detached signature over the manifest. The key and the passphrase travel through gpg's standard input, never
  // its command line, so neither is in `ps`.
  run('gpg', ['--batch', '--yes', '--import',], gpgKey,);
  run(
    'gpg',
    [
      '--batch',
      '--yes',
      '--pinentry-mode=loopback',
      '--passphrase-fd=0',
      '--detach-sign',
      '--output',
      MANIFEST_SIGNATURE_NAME,
      MANIFEST_NAME,
    ],
    gpgPassphrase,
  );

  // 5. One call, every asset, with the token of the builds repository.
  run(
    'gh',
    [
      'release',
      'create',
      build,
      archiveName,
      MANIFEST_NAME,
      MANIFEST_SIGNATURE_NAME,
      '--repo',
      BUILDS_REPOSITORY,
      '--title',
      `aquati.cat ${build}`,
      '--notes-file',
      NOTES_NAME,
      '--latest',
    ],
  );

  console.log(`Released ${build} into ${BUILDS_REPOSITORY} with ${archiveName}, ${MANIFEST_NAME} and ${MANIFEST_SIGNATURE_NAME}.`,);
}

createRelease();
