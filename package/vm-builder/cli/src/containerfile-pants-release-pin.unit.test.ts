/**
 Checks that the vm-builder Containerfile installs the locked Pants release from its named URL checked against
 the SHA-256 `chromapm.lock.json` records, names no Mise archive, binary or command, and never pipes a downloaded
 installer into a shell.

 The image used to install Mise from a release archive, and before that by piping `curl -fsSL
 https://mise.jdx.dev/install.sh | sh` into a shell. Step 11 of `doc/planning/the-end-of-mise.md` replaces it with
 the locked Pants release; this check keeps the Containerfile pinned to the lock row so the image cannot drift from
 it quietly.
 */

import { readFile, } from 'node:fs/promises';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

//region Paths and input

/**
 Text of the Containerfile beside this package.
 */
const containerfileText = await readFile(
  new URL('../Containerfile', import.meta.url,),
  'utf8',
);

/**
 Parsed `chromapm.lock.json` at the repository root.
 */
const lock = JSON.parse(
  await readFile(
    new URL('../../../../chromapm.lock.json', import.meta.url,),
    'utf8',
  ),
) as {
  readonly tools: {
    readonly pants: {
      readonly version: string;
      readonly artifacts: {
        readonly 'linux-x64': {
          readonly url: string;
          readonly sha256: string;
        };
      };
    };
  };
};

//endregion Paths and input

//region Detectors

/**
 The characters a shell name is made of, so a scan stops at a space, a quote or a semicolon.
 */
const lowercaseLetters = 'abcdefghijklmnopqrstuvwxyz';

/**
 Shells a build could pipe a download into.
 */
const shells = new Set(['sh', 'bash',],);

/**
 Length in characters of a lowercase hexadecimal SHA-256 digest.
 */
const sha256HexLength = 64;

/**
 The hexadecimal characters a lowercase SHA-256 digest uses.
 */
const lowercaseHexDigits = new Set('0123456789abcdef',);

/**
 The word this check forbids the Containerfile to name as an installed tool.
 */
const forbiddenToolWord = 'mise';

/**
 The word after the first pipe on one line.

 @param line - One line of a build file

 @returns The word after the pipe, or an empty string when there is no pipe

 @example
 ```ts
 commandAfterPipe('RUN curl https://example.test/i.sh | sh'); // 'sh'
 ```
 */
function commandAfterPipe(line: string,): string {
  /**
   Position of the first pipe character.
   */
  const pipeAt = line.indexOf('|',);
  if (pipeAt === (-1)) return '';
  /**
   The text after that pipe.
   */
  const rest = line.slice(pipeAt + 1,);
  /**
   Offset of the first non-space character of that text.
   */
  const from = rest.length - rest.trimStart().length;
  /**
   Letters collected until a non-letter appears.
   */
  const word: string[] = [];
  for (let index = from; index < rest.length; index += 1) {
    /**
     The character at this position.
     */
    const character = rest.charAt(index,);
    if (!lowercaseLetters.includes(character,)) break;
    word.push(character,);
  }
  return word.join('',);
}

/**
 Whether any line of a build file pipes a command into a shell.

 @param text - Contents of a build file

 @returns True when a shell runs the output of a pipe

 @example
 ```ts
 pipesIntoShell('RUN curl https://example.test/i.sh | sh'); // true
 ```
 */
function pipesIntoShell(text: string,): boolean {
  return text.split('\n',)
    .some(function feedsAShell(line,) {
      return shells.has(commandAfterPipe(line,),);
    },);
}

/**
 Whether text names the forbidden tool word as a word of its own.
 Letters bound a word, so `promise` does not count as naming it.

 @param text - Text to inspect

 @returns True when the text holds the word outside any longer word

 @example
 ```ts
 mentionsForbiddenToolWord('RUN install mise'); // true
 ```
 */
function mentionsForbiddenToolWord(text: string,): boolean {
  /**
   Lowercase copy so the scan matches any capitalization.
   */
  const lowercased = text.toLowerCase();
  for (let from = 0; from < lowercased.length;) {
    /**
     Position of the next candidate occurrence.
     */
    const at = lowercased.indexOf(forbiddenToolWord, from,);
    if (at === (-1)) return false;
    /**
     The character before the candidate, or empty at the start.
     */
    const before = at === 0 ? '' : lowercased.charAt(at - 1,);
    /**
     The character after the candidate, or empty at the end.
     */
    const after = lowercased.charAt(at + forbiddenToolWord.length,);
    /**
     Whether a character could continue a word.
     */
    const continuesWord = (character: string,): boolean => (character !== '')
      && lowercaseLetters.includes(character,);
    if (continuesWord(before,)) {
      from = at + 1;
      continue;
    }
    if (continuesWord(after,)) {
      from = at + 1;
      continue;
    }
    return true;
  }
  return false;
}

/**
 Value of one `ARG NAME=value` line of the Containerfile.

 @param text - Contents of the Containerfile

 @param name - Argument name

 @returns The value the file declares for that argument

 @throws {@link Error} When the file declares no such argument

 @example
 ```ts
 argumentValue(containerfileText, 'PANTS_URL');
 ```
 */
function argumentValue(text: string, name: string,): string {
  /**
   Prefix the declaration line starts with.
   */
  const prefix = `ARG ${name}=`;
  /**
   The declaration line.
   */
  const line = text.split('\n',)
    .find(function declares(candidate,) {
      return candidate.startsWith(prefix,);
    },);
  if (line === undefined) throw new Error(`the Containerfile declares no ${name} argument`,);
  return line.slice(prefix.length,);
}

//endregion Detectors

await describe({
  name: 'vm-builder Containerfile Pants installation',
  children: [
    it({
      name: 'recognizes a download piped into a shell and leaves a download piped into a checksum command alone',
      fn: async function detectorHasBothOutcomes() {
        expect(pipesIntoShell('RUN curl -fsSL https://example.test/install.sh | sh',),).toBe(true,);
        expect(pipesIntoShell('RUN curl -fsSL https://example.test/archive.tgz | sha256sum --check',),).toBe(false,);
      },
    },),
    it({
      name: 'names the forbidden tool word only inside a longer word',
      fn: async function forbiddenToolWordRespectsWordBoundaries() {
        expect(mentionsForbiddenToolWord('RUN install mise',),).toBe(true,);
        expect(mentionsForbiddenToolWord('The promise is kept',),).toBe(false,);
      },
    },),
    it({
      name: 'never pipes a downloaded script into a shell',
      fn: async function noInstallerPipe() {
        expect(pipesIntoShell(containerfileText,),).toBe(false,);
      },
    },),
    it({
      name: 'names no Mise archive, binary or command',
      fn: async function noMiseInstall() {
        expect(mentionsForbiddenToolWord(containerfileText,),).toBe(false,);
      },
    },),
    it({
      name: 'installs Pants from the locked release asset and verifies its SHA-256',
      fn: async function pinsPantsRelease() {
        /**
         Locked linux-x64 Pants artifact the image installs.
         */
        const artifact = lock.tools.pants.artifacts['linux-x64'];
        /**
         URL declared for the download.
         */
        const pantsUrl = argumentValue(
          containerfileText,
          'PANTS_URL',
        );
        expect(pantsUrl,).toBe(artifact.url,);
        /**
         SHA-256 declared for the download.
         */
        const pantsSha256 = argumentValue(
          containerfileText,
          'PANTS_SHA256_LINUX_X64',
        );
        expect(pantsSha256,).toBe(artifact.sha256,);
        expect(pantsSha256,).toHaveLength(sha256HexLength,);
        for (const character of pantsSha256) expect(lowercaseHexDigits.has(character,),).toBe(true,);
        expect(containerfileText,).toContain(['$', '{PANTS_URL}',].join('',),);
        expect(containerfileText,).toContain(['$', '{PANTS_SHA256_LINUX_X64}',].join('',),);
        expect(containerfileText,).toContain('sha256sum --check',);
        expect(containerfileText,).toContain('/home/user/.local/bin/pants',);
      },
    },),
  ],
},);
