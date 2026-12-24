#!/usr/bin/env node

/**
 The "Start the image" step of `.github/workflows/playwright-image.yml`: starts `<IMAGE>:<TAG>`, the image the step
 before it built, and fails unless what the browser suites need in it works, so that the push step after it never
 publishes an image they cannot use. A tag is never rebuilt once published, so a broken image would stay broken.

 The container is started the way the suites start theirs (`runPlaywright` in the root `BUILD`): the image's own user,
 the same bound and security option, and `/work` as the working folder. Inside it
 `playwright-image-start-check-inside-the-image.ts` asks for the pinned bun and for `npx`, and opens and reads a page in
 Chromium, Firefox and WebKit.

 The image holds browsers but no Playwright library (the suites take theirs from the workspace), so this step downloads
 the `playwright-core` release `pnpm-lock.yaml` resolves for the workspace and checks it against the digest the lock
 records, before anything reads it. A library and an image that disagree about a browser build fail here the way they
 would fail the suites.

 The checkout is not mounted: the container gets the one program it runs and the library, both read-only. The push step
 runs programs from the checkout with the workflow's token, so a freshly built image must not be able to write them.

 Reads `IMAGE`, `TAG` and `RUNNER_TEMP` from the environment, and `playwright.Dockerfile` and `pnpm-lock.yaml` from the
 current directory. `CONTAINER_LIMIT_DISK_WEIGHT=off` leaves the disk weight out, as hosted runners need. Imports only
 `node:` modules and source files that do, because the workflow runs it before any dependency is installed.

 @example
 ```bash
 IMAGE=ghcr.io/aquaticats/monochromatic-playwright TAG=0123456789abcdef RUNNER_TEMP=/tmp/runner node package/monorepo-task/core-exec/src/playwright-image-start-check.ts
 ```
 */

import { createHash, } from 'node:crypto';
import {
  mkdir,
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  type ContainerLimits,
  containerLimitArguments,
} from '../../../container-limit/core/src/index.ts';
import {
  failWith,
  requiredEnvironment,
  runProgramOrEnd,
  runStep,
  say,
} from './github-actions-step-support.ts';
import {
  BUN_VERSION_ARGUMENT,
  PLAYWRIGHT_DOCKERFILE_PATH,
} from './playwright-dockerfile-bun-pin.ts';
import {
  PNPM_LOCK_PATH,
  playwrightVersionFromPnpmLock,
} from './playwright-dockerfile-image-pin.ts';
import { curlFlags, } from './playwright-image-registry-requests.ts';

/**
 Bound of the started container: the one the browser suites run theirs under (`playwrightBound` in the root `BUILD`), so
 the image starts here as it starts for them. This check needs far less: three browsers opening one page each peaked at
 1.05 GiB and 164 processes (`memory.peak` and `pids.peak` of the container, image `162884156914267c`, 2026-12-24).
 */
const START_BOUND = {
  memory: '5g',
  cpus: 4,
  pidsLimit: 2048,
} as const satisfies ContainerLimits;

/**
 The program that runs inside the container, a sibling of this file.
 */
const INSIDE_PROGRAM = 'playwright-image-start-check-inside-the-image.ts';

/**
 Folder of the image the suites work in, which holds what this step mounts.
 */
const WORK_FOLDER = '/work';

/**
 Name of the folder, in the container's work folder, where the downloaded library is mounted.
 */
const LIBRARY_MOUNT_NAME = 'playwright-core';

/**
 Name of the package that holds the browser drivers, without the test runner the suites add on top of it.
 */
const LIBRARY_PACKAGE = 'playwright-core';

/**
 The folder every npm release archive holds its files in.
 */
const ARCHIVE_TOP_FOLDER = 'package';

/**
 What starts the digest `pnpm-lock.yaml` records for a package.
 */
const INTEGRITY_PREFIX = 'sha512-';

/**
 What precedes the digest on the lock's resolution line.
 */
const INTEGRITY_FIELD = 'integrity: ';

/**
 Reads the bun version `playwright.Dockerfile` pins.

 @param dockerfileText - Whole text of the file

 @returns The value of its `ARG BUN_VERSION=` line

 @throws {@link StepExitError} With status 1 when the file has no such line, or the line has no value

 @example
 ```ts
 const version = pinnedBunVersion('ARG BUN_VERSION=1.5.0\n',);
 ```
 */
function pinnedBunVersion(dockerfileText: string,): string {
  /**
   What the line that pins the version starts with.
   */
  const assignment = `ARG ${BUN_VERSION_ARGUMENT}=`;
  /**
   The line, when the file has one.
   */
  const line = dockerfileText.split('\n',)
    .find(function isPin(candidate,) {
      return candidate.startsWith(assignment,);
    },);
  /**
   What follows the equals sign.
   */
  const version = line?.slice(assignment.length,)
    .trim() ?? '';
  if (version === '')
    failWith({
      message: `::error::${PLAYWRIGHT_DOCKERFILE_PATH} has no '${assignment}<version>' line, so there is no bun version to ask the image for. Restore the line; the daily update writes its value from chromapm.lock.json.`,
      status: 1,
    },);
  return version;
}

/**
 Reads the digest `pnpm-lock.yaml` records for one release of a package.

 @param lockText - Whole text of the lock

 @param entry - The package and version, as the lock's `packages` section names them

 @returns The digest, `sha512-` and base64

 @throws {@link StepExitError} With status 1 when the lock holds no such entry with a sha512 digest

 @example
 ```ts
 const integrity = lockedIntegrity({ lockText, entry: 'playwright-core@1.66.1', },);
 ```
 */
function lockedIntegrity(
  {
    lockText,
    entry,
  }: {
    readonly lockText: string;
    readonly entry: string;
  },
): string {
  /**
   The lock's lines.
   */
  const lines = lockText.split('\n',);
  /**
   Position of the entry's key in the `packages` section, whose resolution is the line after it.
   */
  const key = lines.indexOf(`  ${entry}:`,);
  /**
   The resolution line, empty when there is no such entry.
   */
  const resolution = key === (-1) ? '' : lines[key + 1] ?? '';
  /**
   Position of the digest in that line.
   */
  const start = resolution.indexOf(`${INTEGRITY_FIELD}${INTEGRITY_PREFIX}`,);
  if (start === (-1))
    failWith({
      message: `::error::${PNPM_LOCK_PATH} records no ${INTEGRITY_PREFIX} digest for ${entry}, so a download of it could not be checked. Regenerate the lock with 'pnpm install --lockfile-only'.`,
      status: 1,
    },);
  /**
   The line from the digest on.
   */
  const rest = resolution.slice(start + INTEGRITY_FIELD.length,);
  /**
   The digest ends at the next field or at the end of the braces.
   */
  const end = [...rest,].findIndex(function ends(character,) {
    return (character === ',') || (character === '}');
  },);
  return rest.slice(
    0,
    end === (-1) ? rest.length : end,
  );
}

/**
 Downloads the library release the workspace resolves, checks it against the lock's digest and unpacks it.

 @param lockText - Whole text of `pnpm-lock.yaml`

 @param folder - Folder that receives the archive and its files

 @returns The folder that holds the library's files

 @throws {@link StepExitError} With the status of `curl` or `tar` when either fails, or status 1 when the lock has no
   usable entry or the download does not match its digest

 @example
 ```ts
 const library = await fetchLibrary({ lockText, folder, },);
 ```
 */
async function fetchLibrary(
  {
    lockText,
    folder,
  }: {
    readonly lockText: string;
    readonly folder: string;
  },
): Promise<string> {
  /**
   The release the suites' Playwright is.
   */
  const version = playwrightVersionFromPnpmLock(lockText,);
  /**
   Name of the release archive.
   */
  const archiveName = `${LIBRARY_PACKAGE}-${version}.tgz`;
  /**
   What the lock says its bytes hash to.
   */
  const expected = lockedIntegrity({
    lockText,
    entry: `${LIBRARY_PACKAGE}@${version}`,
  },);
  /**
   Where the archive is written.
   */
  const archive = join(
    folder,
    archiveName,
  );
  await runProgramOrEnd({
    file: 'curl',
    args: [
      ...curlFlags({ showError: true, },),
      '--fail',
      '--location',
      '--output',
      archive,
      `https://registry.npmjs.org/${LIBRARY_PACKAGE}/-/${archiveName}`,
    ],
    cwd: process.cwd(),
  },);
  /**
   What the downloaded bytes hash to.
   */
  const actual = `${INTEGRITY_PREFIX}${createHash('sha512',)
    .update(await readFile(archive,),)
    .digest('base64',)}`;
  if (actual !== expected)
    failWith({
      message: `::error title=Unexpected download::${archiveName} hashes to ${actual} where ${PNPM_LOCK_PATH} records ${expected}, so it was not unpacked. A rerun is right after a broken download; a second mismatch means the registry and the lock disagree.`,
      status: 1,
    },);
  await runProgramOrEnd({
    file: 'tar',
    args: [
      '--extract',
      '--gzip',
      '--file',
      archive,
      '--directory',
      folder,
    ],
    cwd: process.cwd(),
  },);
  return join(
    folder,
    ARCHIVE_TOP_FOLDER,
  );
}

/**
 Fetches the library and starts the image with the program that checks it.

 @throws {@link StepExitError} With the status of a failing program, which for `podman run` is the status of the check
   inside the image, or status 1 when a pin cannot be read or the download does not match

 @example
 ```ts
 await startImage();
 ```
 */
async function startImage(): Promise<void> {
  /**
   The image the build step tagged.
   */
  const reference = `${requiredEnvironment('IMAGE',)}:${requiredEnvironment('TAG',)}`;
  /**
   The bun version the image must answer with.
   */
  const bunVersion = pinnedBunVersion(await readFile(
    PLAYWRIGHT_DOCKERFILE_PATH,
    'utf8',
  ),);
  /**
   Folder of the download, in the runner's temporary folder.
   */
  const folder = join(
    requiredEnvironment('RUNNER_TEMP',),
    'playwright-image-start-check',
  );
  await mkdir(
    folder,
    { recursive: true, },
  );
  /**
   The unpacked library.
   */
  const library = await fetchLibrary({
    lockText: await readFile(
      PNPM_LOCK_PATH,
      'utf8',
    ),
    folder,
  },);
  /**
   Where the program is in the container.
   */
  const program = `${WORK_FOLDER}/${INSIDE_PROGRAM}`;
  /**
   Where the library is in the container.
   */
  const libraryInside = `${WORK_FOLDER}/${LIBRARY_MOUNT_NAME}`;
  say(`starting ${reference}`,);
  await runProgramOrEnd({
    file: 'podman',
    args: [
      'run',
      '--rm',
      ...containerLimitArguments(START_BOUND,),
      '--security-opt',
      'label=disable',
      '--volume',
      `${join(
        import.meta.dirname,
        INSIDE_PROGRAM,
      )}:${program}:ro`,
      '--volume',
      `${library}:${libraryInside}:ro`,
      '--workdir',
      WORK_FOLDER,
      reference,
      'node',
      program,
      libraryInside,
      bunVersion,
    ],
    cwd: process.cwd(),
  },);
}

await runStep(startImage,);
