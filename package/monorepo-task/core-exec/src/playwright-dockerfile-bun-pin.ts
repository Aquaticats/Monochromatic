/**
 The three bun arguments `playwright.Dockerfile` restates `chromapm.lock.json`'s `bun` row in, and the rendering that
 keeps them equal to it.

 Why the file restates anything: it is at the repository root, so a Docker build of it has no `COPY` step that could read
 the lock, and it installs bun from the release archive the lock records rather than from the installer script `bun.sh`
 serves, so its version and the SHA-256 of each of the two archives it picks by machine have to be written in the file.
 `root-build-file-toolchain.unit.test.ts` is the check that fails when they stop matching the lock.

 Why this module writes them: the daily update moves the lock every night, and a file nobody rewrote would name last
 night's bun, which is the drift that check reports. The owner chose that each update which moves bun rewrites these three
 lines in the same commit as the lock (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
 section "The owner's answers on `playwright.Dockerfile`").

 What this module never writes: the `FROM` line. Its Playwright version follows `pnpm-lock.yaml` through
 `playwright-dockerfile-image-pin.ts`, which the daily update runs in the dependency group's commit in the same way.
 Every other line of the file than the three bun arguments stays byte for byte.

 @module
 */

import {
  type ToolchainLockRow,
  toolchainLockRow,
} from './toolchain-lock-tool-row.ts';
//region Names: the file, its arguments, and the row they restate

/**
 Repo-relative path of the file the Playwright image is built from, which the daily update rewrites.
 */
export const PLAYWRIGHT_DOCKERFILE_PATH = 'playwright.Dockerfile';

/**
 Tool id of the lock's row the file restates: the runtime the image installs and every browser test runs.
 */
export const BUN_TOOL_ID = 'bun';

/**
 The argument the file names the locked bun version in.
 */
export const BUN_VERSION_ARGUMENT = 'BUN_VERSION';

/**
 The argument the file names the SHA-256 of the linux x64 archive in, which its x86_64 branch checks its download
 against.
 */
export const BUN_SHA256_LINUX_X64_ARGUMENT = 'BUN_SHA256_LINUX_X64';

/**
 The argument the file names the SHA-256 of the linux arm64 archive in, which its aarch64 branch checks its download
 against.
 */
export const BUN_SHA256_LINUX_ARM64_ARGUMENT = 'BUN_SHA256_LINUX_ARM64';

/**
 The lock's own platform ids of the two archives an image on either machine branch fetches, each beside the file's
 argument for its digest.

 The musl rows are archives a glibc image cannot run, and the file carries no argument for them, so nothing here reads
 them.
 */
const DIGEST_ARGUMENTS: readonly {
  readonly argument: string;
  readonly artifact: string;
}[] = [
  {
    argument: BUN_SHA256_LINUX_X64_ARGUMENT,
    artifact: 'linux-x64',
  },
  {
    argument: BUN_SHA256_LINUX_ARM64_ARGUMENT,
    artifact: 'linux-arm64',
  },
];

//endregion

//region The values the lock gives the three arguments

/**
 One digest the file carries: the archive the lock records it for, the argument that carries it, and the digest itself.
 */
export type BunDigestPin = {
  /**
   The file's argument for it.
   */
  readonly argument: string;
  /**
   The lock's platform id of the archive, such as `linux-x64`.
   */
  readonly artifact: string;
  /**
   The archive's SHA-256, in lowercase hex, as the lock records it.
   */
  readonly sha256: string;
};

/**
 What the lock's `bun` row gives the file: the version it installs and the digest of each archive it may fetch.
 */
export type BunPin = {
  /**
   The version the image installs, which the row's own `version` field carries.
   */
  readonly version: string;
  /**
   The digest of each of the two archives the image's machine branches fetch, one per argument.
   */
  readonly digests: readonly BunDigestPin[];
};

/**
 The `ARG` line prefix that names an argument, which is what a line of the file is matched by.

 @param argument - the argument's name

 @returns the prefix a line carrying that argument starts with

 @example
 ```ts
 argumentAssignment('BUN_VERSION') === 'ARG BUN_VERSION=';
 ```
 */
function argumentAssignment(argument: string,): string {
  return `ARG ${argument}=`;
}

/**
 Reads the version and the two digests the lock's `bun` row gives the file.

 The digests are read from the row's `artifacts` and never typed here, so a lock that moves bun moves the image with it.

 @param lockText - the whole text of `chromapm.lock.json`

 @returns the version and the two digests, the x64 one first

 @throws {@link Error} When the lock holds no `tools.bun` row, or the row or one of its artifacts answers no value this
 file can carry

 @example
 ```ts
 const pin = bunPinFromLock(lockText);
 ```
 */
export function bunPinFromLock(lockText: string,): BunPin {
  /**
   The row the image's bun comes from.
   */
  const row = toolchainLockRow({
    lockText,
    tool: BUN_TOOL_ID,
    absent: `chromapm.lock.json holds no tools.${BUN_TOOL_ID} row, so nothing names the bun `
      + `${PLAYWRIGHT_DOCKERFILE_PATH} installs`,
  },);
  return {
    version: bunVersionOf({ row, },),
    digests: DIGEST_ARGUMENTS.map(function toDigest(entry,) {
      return bunDigestOf({
        row,
        ...entry,
      },);
    },),
  };
}

/**
 The version the row records.

 @param row - the lock's `bun` row

 @returns the version, such as `1.4.5`

 @throws {@link Error} When the row records no version, or records something that is not a non-empty string

 @example
 ```ts
 const version = bunVersionOf({ row });
 ```
 */
function bunVersionOf({
  row,
}: {
  readonly row: ToolchainLockRow;
},): string {
  /**
   What the row records as the version.
   */
  const { version, } = row;
  if (((typeof version) !== 'string') || (version === '')) {
    throw new Error(
      `chromapm.lock.json's tools.${BUN_TOOL_ID} row holds no version, so ${PLAYWRIGHT_DOCKERFILE_PATH}'s `
        + `ARG ${BUN_VERSION_ARGUMENT} has no value to carry`,
    );
  }
  return version;
}

/**
 The digest the row records for one archive.

 @param row - the lock's `bun` row

 @param argument - the file's argument that carries it, named in the sentence a missing digest prints

 @param artifact - the lock's platform id of the archive

 @returns the archive's platform id and SHA-256, under the argument that carries them

 @throws {@link Error} When the row records no such archive, or the archive holds no `sha256` string

 @example
 ```ts
 const digest = bunDigestOf({ row, argument: 'BUN_SHA256_LINUX_X64', artifact: 'linux-x64' });
 ```
 */
function bunDigestOf({
  row,
  argument,
  artifact,
}: {
  readonly row: ToolchainLockRow;
  readonly argument: string;
  readonly artifact: string;
},): BunDigestPin {
  /**
   The archive's row, which a lock resolved without that platform does not hold.
   */
  const archive = row.artifacts?.[artifact];
  if (archive === undefined) {
    throw new Error(
      `chromapm.lock.json's tools.${BUN_TOOL_ID} row records no ${artifact} artifact, so `
        + `${PLAYWRIGHT_DOCKERFILE_PATH}'s ARG ${argument} has no digest to carry`,
    );
  }
  /**
   What the archive's row records as its SHA-256.
   */
  const { sha256, } = archive;
  if (((typeof sha256) !== 'string') || (sha256 === '')) {
    throw new Error(
      `chromapm.lock.json's tools.${BUN_TOOL_ID} row's ${artifact} artifact holds no sha256, so `
        + `${PLAYWRIGHT_DOCKERFILE_PATH}'s ARG ${argument} has no digest to carry`,
    );
  }
  return {
    argument,
    artifact,
    sha256,
  };
}

//endregion

//region Rendering the file

/**
 One line the file must carry, as the lock asks for it.
 */
type WantedLine = {
  /**
   The argument's name, without the `ARG` keyword and without the `=`.
   */
  readonly argument: string;
  /**
   The value the lock gives it, which is the rest of the line.
   */
  readonly value: string;
  /**
   What the value is, in the words the refusal names it by.
   */
  readonly what: string;
};

/**
 The three lines the file must carry, in the order it names them.

 @param pin - what the lock gives the file

 @returns the version's line, then one line per digest

 @example
 ```ts
 const wanted = wantedLines(pin);
 ```
 */
function wantedLines(pin: BunPin,): readonly WantedLine[] {
  return [
    {
      argument: BUN_VERSION_ARGUMENT,
      value: pin.version,
      what: 'version',
    },
    ...pin.digests
      .map(function toDigestLine(digest,) {
        return {
          argument: digest.argument,
          value: digest.sha256,
          what: `${digest.artifact} archive digest`,
        };
      },),
  ];
}

/**
 The sentence a file whose line for one argument is absent, or present more than once, is refused with.

 Both states read the same way to a writer: it cannot say which line carries the lock's value, and a guess would either
 drop a line or leave a value the build reads twice.

 @param argument - the argument whose line is not exactly one

 @param what - what that argument carries, in the words of the lock row it restates

 @param count - how many lines of the file carry that argument, which is zero when the file holds none

 @returns the sentence, naming the file and the line

 @example
 ```ts
 const sentence = lineRefusal({ argument: 'BUN_VERSION', what: 'version', count: 0, });
 ```
 */
function lineRefusal({
  argument,
  what,
  count,
}: {
  readonly argument: string;
  readonly what: string;
  readonly count: number;
},): string {
  /**
   How the file's state is said: absence, or the count of lines a writer cannot choose among.
   */
  const state = count === 0
    ? `holds no \`${argumentAssignment(argument)}<value>\` line`
    : `holds ${String(count,)} \`${argumentAssignment(argument)}\` lines where one is all it may have`;
  return `${PLAYWRIGHT_DOCKERFILE_PATH} ${state}, so the daily update cannot say which line carries the lock's bun `
    + `${what}; the file is left as it was`;
}

/**
 Renders the file with the three bun arguments carrying what the lock gives them.

 Every line but those three is copied unchanged, so the `FROM` line, the build's own steps and the file's comments stay
 the caller's text byte for byte. The whole text is returned as a string first, so a refusal leaves the caller nothing to
 write.

 @param dockerfileText - the file's whole text

 @param pin - what the lock gives each argument, as {@link bunPinFromLock} reads it

 @returns the file's whole text with those three lines rewritten

 @throws {@link Error} When the file holds no line for one of them, or holds more than one, said by {@link lineRefusal}

 @example
 ```ts
 const text = playwrightDockerfileWithBunPin({ dockerfileText, pin: bunPinFromLock(lockText) });
 ```
 */
export function playwrightDockerfileWithBunPin({
  dockerfileText,
  pin,
}: {
  readonly dockerfileText: string;
  readonly pin: BunPin;
},): string {
  /**
   The file's lines, joined back unchanged apart from the arguments this writes.
   */
  const lines = dockerfileText.split('\n',);
  /**
   The three lines the lock wants.
   */
  const wanted = wantedLines(pin,);
  /**
   How many lines of the file carry each argument, by argument name.
   */
  const countOf = new Map<string, number>();
  for (const line of lines) {
    for (const { argument, } of wanted) {
      if (!line.startsWith(argumentAssignment(argument,),)) continue;
      /**
       How many lines carried that argument before this one.
       */
      const counted = countOf.get(argument,) ?? 0;
      countOf.set(
        argument,
        counted + 1,
      );
    }
  }
  for (const {
    argument,
    what,
  } of wanted) {
    /**
     How many lines carry that argument, which one line has to be.
     */
    const count = countOf.get(argument,) ?? 0;
    if (count !== 1) throw new Error(lineRefusal({
      argument,
      what,
      count,
    },),);
  }
  return lines.map(function toWrittenLine(line,) {
    /**
     The line the lock asks for, when this line carries one of the three arguments.
     */
    const asked = wanted.find(function isThatArgument(entry,) {
      return line.startsWith(argumentAssignment(entry.argument,),);
    },);
    return asked === undefined ? line : `${argumentAssignment(asked.argument,)}${asked.value}`;
  },)
    .join('\n',);
}

//endregion
