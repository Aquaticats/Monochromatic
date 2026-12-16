/**
 The `FROM` line `playwright.Dockerfile` names the Playwright base image in, read from the version `pnpm-lock.yaml`
 resolves and rendered with the digest the image registry answers for that release's tag.

 Why this module exists: the file is at the repository root, so a Docker build of it cannot read the lock, and a tag
 alone can be retagged. The line therefore carries both the locked version and the digest of the tag's multi-platform
 manifest list. The daily update moves both in the same commit as the lock when the locked Playwright version moves, and
 leaves the line alone when the registry has no image yet or does not answer
 (`doc/decision/owner-answers-of-2026-12-15-the-backup-client-dead-issues-the-documentation-pass-the-watcher-fix-and-a-cpu-sign.md`,
 section "The daily update moves the Playwright image").

 What this module never writes: the bun arguments, which `playwright-dockerfile-bun-pin.ts` owns, or any other line of
 the file.

 @module
 */

import { PLAYWRIGHT_DOCKERFILE_PATH, } from './playwright-dockerfile-bun-pin.ts';

//region Names and shapes

/**
 Repo-relative path of the pnpm lock whose resolved `@playwright/test` version the image follows.
 */
export const PNPM_LOCK_PATH = 'pnpm-lock.yaml';

/**
 Prefix of the base image line, including the `v` that starts the version tag.
 */
export const PLAYWRIGHT_BASE_IMAGE_PREFIX = 'FROM mcr.microsoft.com/playwright:v';

/**
 Suffix of the base image tag after the version, naming the Ubuntu release the image is built on.
 */
export const PLAYWRIGHT_IMAGE_TAG_SUFFIX = '-noble';

/**
 Prefix of the resolved package key `pnpm-lock.yaml` records the locked Playwright release under.
 */
const PLAYWRIGHT_LOCK_KEY_PREFIX = "'@playwright/test@";

/**
 Prefix of a SHA-256 digest, as a Docker image reference carries it.
 */
const SHA256_PREFIX = 'sha256:';

/**
 Count of lowercase hex digits in a SHA-256 digest.
 */
const SHA256_HEX_LENGTH = 64;

/**
 Lowercase hex digits a SHA-256 digest is made of.
 */
const HEX_DIGITS = '0123456789abcdef';

/**
 The Playwright version, tag and digest one `FROM` line carries.

 @example
 ```ts
 const pin = { version: '1.66.0', tag: 'v1.66.0-noble', digest: 'sha256:...', };
 ```
 */
export type PlaywrightImagePin = {
  /**
   The version, such as `1.66.0`.
   */
  readonly version: string;
  /**
   The image tag, `v` before the version and `-noble` after it.
   */
  readonly tag: string;
  /**
   The digest, `sha256:` followed by 64 lowercase hex digits.
   */
  readonly digest: string;
};

//endregion Names and shapes

//region Reading the lock and the file

/**
 Reads the Playwright version `pnpm-lock.yaml` resolves for the workspace.

 @param lockText - the whole text of `pnpm-lock.yaml`

 @returns the resolved version, such as `1.66.0`

 @throws {@link Error} When the lock holds no resolved `@playwright/test` entry

 @example
 ```ts
 const version = playwrightVersionFromPnpmLock(lockText);
 ```
 */
export function playwrightVersionFromPnpmLock(lockText: string,): string {
  for (const line of lockText.split('\n',)) {
    /**
     The line without indentation, where the package key starts.
     */
    const trimmed = line.trimStart();
    if (!trimmed.startsWith(PLAYWRIGHT_LOCK_KEY_PREFIX,)) continue;
    /**
     Position of the quote that closes the package key.
     */
    const end = trimmed.indexOf(
      "'",
      PLAYWRIGHT_LOCK_KEY_PREFIX.length,
    );
    if (end === (-1)) continue;
    /**
     The version between the prefix and the closing quote.
     */
    const version = trimmed.slice(
      PLAYWRIGHT_LOCK_KEY_PREFIX.length,
      end,
    );
    if (version !== '') return version;
  }
  throw new Error(
    `${PNPM_LOCK_PATH} holds no resolved ${PLAYWRIGHT_LOCK_KEY_PREFIX}<version>' entry, so nothing names the `
      + `Playwright version ${PLAYWRIGHT_DOCKERFILE_PATH}'s FROM line follows`,
  );
}

/**
 The tag of one Playwright version.

 @param version - version such as `1.66.0`

 @returns tag such as `v1.66.0-noble`

 @example
 ```ts
 const tag = playwrightBaseImageTag('1.66.0');
 ```
 */
export function playwrightBaseImageTag(version: string,): string {
  return `v${version}${PLAYWRIGHT_IMAGE_TAG_SUFFIX}`;
}

/**
 Whether a text is a SHA-256 digest written as `sha256:` and 64 lowercase hex digits.

 @param text - candidate digest

 @returns true when the text has that exact shape

 @example
 ```ts
 isSha256Digest(`sha256:${'0'.repeat(64)}`); // true
 ```
 */
function isSha256Digest(text: string,): boolean {
  if (!text.startsWith(SHA256_PREFIX,)) return false;
  /**
   Hex digits after the prefix.
   */
  const hex = text.slice(SHA256_PREFIX.length,);
  if (hex.length !== SHA256_HEX_LENGTH) return false;
  for (const character of hex) {
    if (!HEX_DIGITS.includes(character,)) return false;
  }
  return true;
}

/**
 The single base image line of the file, and its index.

 @param dockerfileText - the file's whole text

 @returns the line index and text

 @throws {@link Error} When the file holds no base image line or holds more than one

 @example
 ```ts
 const { index, line, } = baseImageLineOf(dockerfileText);
 ```
 */
function baseImageLineOf(dockerfileText: string,): {
  readonly index: number;
  readonly line: string;
} {
  /**
   The file's lines, which stay in file order.
   */
  const lines = dockerfileText.split('\n',);
  /**
   Positions of lines that start the Playwright base image.
   */
  const indexes: number[] = [];
  for (const [index, line,] of lines.entries()) {
    if (line.startsWith(PLAYWRIGHT_BASE_IMAGE_PREFIX,)) indexes.push(index,);
  }
  /**
   The one matching line index, when the file holds exactly one.
   */
  const [index,] = indexes;
  /**
   The line at that index.
   */
  const line = index === undefined ? undefined : lines[index];
  if ((indexes.length !== 1) || (index === undefined)
    || (line === undefined)) {
    /**
     The state of the file: absent, or the count a writer cannot choose among.
     */
    const state = indexes.length === 0
      ? `holds no \`${PLAYWRIGHT_BASE_IMAGE_PREFIX}<version>${PLAYWRIGHT_IMAGE_TAG_SUFFIX}@sha256:<digest>\` line`
      : `holds ${String(indexes.length,)} \`${PLAYWRIGHT_BASE_IMAGE_PREFIX}\` lines where one is all it may have`;
    throw new Error(
      `${PLAYWRIGHT_DOCKERFILE_PATH} ${state}, so the daily update cannot say which line names the Playwright base image; `
        + 'the file is left as it was',
    );
  }
  return {
    index,
    line,
  };
}

/**
 Reads the Playwright version, tag and digest the file's `FROM` line currently carries.

 @param dockerfileText - the file's whole text

 @returns the pin on the line

 @throws {@link Error} When the file has not exactly one well-formed Playwright base image line

 @example
 ```ts
 const pin = playwrightImagePinFromDockerfile(dockerfileText);
 ```
 */
export function playwrightImagePinFromDockerfile(dockerfileText: string,): PlaywrightImagePin {
  /**
   The only base image line and where it sits.
   */
  const { line, } = baseImageLineOf(dockerfileText,);
  /**
   The line after the prefix, such as `1.66.0-noble@sha256:...`.
   */
  const rest = line.slice(PLAYWRIGHT_BASE_IMAGE_PREFIX.length,);
  /**
   Position that separates the tag from the digest.
   */
  const at = rest.indexOf('@',);
  if (at === (-1)) {
    throw new Error(
      `${PLAYWRIGHT_DOCKERFILE_PATH}'s Playwright base image line \`${line}\` carries no @sha256:<digest>, so the `
        + 'daily update cannot check or replace it; the file is left as it was',
    );
  }
  /**
   The tag without the leading `v` the prefix already holds, such as `1.66.0-noble`.
   */
  const versionAndSuffix = rest.slice(
    0,
    at,
  );
  /**
   The digest after the `@`.
   */
  const digest = rest.slice(at + 1,);
  if (!versionAndSuffix.endsWith(PLAYWRIGHT_IMAGE_TAG_SUFFIX,)) {
    throw new Error(
      `${PLAYWRIGHT_DOCKERFILE_PATH}'s Playwright base image line \`${line}\` does not end its tag with `
        + `${PLAYWRIGHT_IMAGE_TAG_SUFFIX}, so the daily update cannot replace it; the file is left as it was`,
    );
  }
  /**
   The version before the tag suffix.
   */
  const version = versionAndSuffix.slice(
    0,
    -PLAYWRIGHT_IMAGE_TAG_SUFFIX.length,
  );
  if ((version === '') || (!isSha256Digest(digest,))) {
    throw new Error(
      `${PLAYWRIGHT_DOCKERFILE_PATH}'s Playwright base image line \`${line}\` does not carry a version and a `
        + 'sha256 digest, so the daily update cannot check or replace it; the file is left as it was',
    );
  }
  return {
    version,
    tag: playwrightBaseImageTag(version,),
    digest,
  };
}

//endregion Reading the lock and the file

//region Rendering the file

/**
 Renders the file with its `FROM` line carrying the given Playwright version and digest.

 Every line but the base image line is copied unchanged, so the bun arguments, build steps and comments stay byte for
 byte.

 @param dockerfileText - the file's whole text

 @param pin - version and digest the line must carry

 @returns the file's whole text with that one line rewritten, or unchanged when it already carries the pin

 @throws {@link Error} When the file has not exactly one well-formed Playwright base image line

 @example
 ```ts
 const text = playwrightDockerfileWithImagePin({ dockerfileText, pin, });
 ```
 */
export function playwrightDockerfileWithImagePin({
  dockerfileText,
  pin,
}: {
  readonly dockerfileText: string;
  readonly pin: PlaywrightImagePin;
},): string {
  /**
   The only base image line and where it sits.
   */
  const { index, } = baseImageLineOf(dockerfileText,);
  /**
   The pin the line carries now, which also validates its shape.
   */
  const current = playwrightImagePinFromDockerfile(dockerfileText,);
  if ((current.version === pin.version) && (current.digest === pin.digest)) return dockerfileText;
  /**
   The file's lines, with the one base image line replaced.
   */
  const lines = dockerfileText.split('\n',);
  lines[index] = `${PLAYWRIGHT_BASE_IMAGE_PREFIX}${pin.version}${PLAYWRIGHT_IMAGE_TAG_SUFFIX}@${pin.digest}`;
  return lines.join('\n',);
}

//endregion Rendering the file
