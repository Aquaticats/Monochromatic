/**
 Writing `playwright.Dockerfile`'s `FROM` line from the Playwright version `pnpm-lock.yaml` resolves and the digest the
 registry answers for that release's tag, which is what the daily update runs in the same commit as the dependency lock
 move.

 The write is one command of the dependency group's own step (`src/daily-update-plan.ts`), and the file is one of the
 files that group owns, so the lock and the file land in one commit or neither lands. When the lock keeps the version the
 file already names, nothing is written and no request is made. When the registry has no image for the moved version yet,
 or does not answer, the file is left byte for byte and the command says so, going on rather than failing the night:
 Playwright publishes its image at another moment than its package.

 @module
 */

import {
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { PLAYWRIGHT_DOCKERFILE_PATH, } from './playwright-dockerfile-bun-pin.ts';
import {
  type PlaywrightImagePin,
  PNPM_LOCK_PATH,
  playwrightDockerfileWithImagePin,
  playwrightImagePinFromDockerfile,
  playwrightBaseImageTag,
  playwrightVersionFromPnpmLock,
} from './playwright-dockerfile-image-pin.ts';
import {
  type FetchLike,
  PLAYWRIGHT_REGISTRY_URL,
  REGISTRY_REQUEST_TIMEOUT_MS,
  resolvePlaywrightImageDigest,
} from './playwright-image-registry-digest.ts';

/**
 What one run of the writer left: whether the file changed, or why it was left alone.
 */
export type PlaywrightImagePinWrite =
  | {
    readonly outcome: 'wrote';
    readonly pin: PlaywrightImagePin;
  }
    | {
      readonly outcome: 'unchanged';
      readonly pin: PlaywrightImagePin;
    }
    | {
      readonly outcome: 'no-image';
      readonly version: string;
      readonly tag: string;
    }
    | {
      readonly outcome: 'registry-unanswered';
      readonly version: string;
      readonly tag: string;
      readonly reason: string;
    };

/**
 Rewrites the file's Playwright base image line when the lock's version moved and the registry has its digest.

 @param repository - repository root the two paths are joined onto

 @param registryBaseUrl - registry origin, defaulting to {@link PLAYWRIGHT_REGISTRY_URL}

 @param fetchImpl - fetch implementation, defaulting to Node's `fetch`

 @param timeoutMs - longest one registry request may take

 @returns whether the file changed, or which reason left it alone

 @throws {@link Error} When the file is not there, when the lock names no Playwright version, when the file's base image
 line is absent, doubled or malformed, or when the registry body read fails after a successful answer

 @example
 ```ts
 const result = await writePlaywrightImagePinFromLock({ repository: '/repo', });
 ```
 */
export async function writePlaywrightImagePinFromLock({
  repository,
  registryBaseUrl = PLAYWRIGHT_REGISTRY_URL,
  fetchImpl,
  timeoutMs = REGISTRY_REQUEST_TIMEOUT_MS,
}: {
  readonly repository: string;
  readonly registryBaseUrl?: string;
  readonly fetchImpl?: FetchLike;
  readonly timeoutMs?: number;
},): Promise<PlaywrightImagePinWrite> {
  /**
   Absolute path of the file the image is built from.
   */
  const path = join(
    repository,
    PLAYWRIGHT_DOCKERFILE_PATH,
  );
  /**
   The lock's whole text, whose resolved Playwright version the line follows.
   */
  const lockText = await readFile(
    join(
      repository,
      PNPM_LOCK_PATH,
    ),
    'utf8',
  );
  /**
   The Playwright version the lock resolves.
   */
  const version = playwrightVersionFromPnpmLock(lockText,);
  /**
   The file's whole text as it stands.
   */
  const before = await textOfBuildFile({
    path,
    repository,
  },);
  /**
   What the file's line carries now.
   */
  const current = playwrightImagePinFromDockerfile(before,);
  if (current.version === version) {
    return {
      outcome: 'unchanged',
      pin: current,
    };
  }
  /**
   Tag of the moved version.
   */
  const tag = playwrightBaseImageTag(version,);
  /**
   What the registry answered for that tag.
   */
  const lookup = await resolvePlaywrightImageDigest({
    version,
    registryBaseUrl,
    ...(fetchImpl === undefined ? {} : { fetchImpl, }),
    timeoutMs,
  },);
  if (lookup.kind === 'no-image') {
    return {
      outcome: 'no-image',
      version,
      tag,
    };
  }
  if (lookup.kind === 'unanswered') {
    return {
      outcome: 'registry-unanswered',
      version,
      tag,
      reason: lookup.reason,
    };
  }
  /**
   The pin the moved line carries.
   */
  const pin: PlaywrightImagePin = {
    version,
    tag,
    digest: lookup.digest,
  };
  /**
   The file's whole text as the pin asks for it.
   */
  const text = playwrightDockerfileWithImagePin({
    dockerfileText: before,
    pin,
  },);
  if (text === before) {
    return {
      outcome: 'unchanged',
      pin,
    };
  }
  await writeFile(
    path,
    text,
    'utf8',
  );
  return {
    outcome: 'wrote',
    pin,
  };
}

/**
 Reads the file the image is built from, refusing with a sentence naming it when it is not there.

 A missing file is a refusal rather than a creation: this program may only rewrite the base image line of a file a person
 wrote, and creating an empty one would put a Dockerfile nobody asked for into the commit.

 @param path - absolute path of the file

 @param repository - repository root the refusal names, so a reader knows which checkout was read

 @returns the file's whole text

 @throws {@link Error} When nothing is at that path

 @example
 ```ts
 const text = await textOfBuildFile({ path, repository });
 ```
 */
async function textOfBuildFile({
  path,
  repository,
}: {
  readonly path: string;
  readonly repository: string;
},): Promise<string> {
  try {
    return await readFile(
      path,
      'utf8',
    );
  }
  catch (error) {
    throw new Error(
      `${PLAYWRIGHT_DOCKERFILE_PATH} is not there under ${repository}, so the daily update has no Playwright image pin `
        + 'to write; nothing was written',
      { cause: error, },
    );
  }
}
