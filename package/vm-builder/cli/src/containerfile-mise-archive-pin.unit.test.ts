/**
 Checks that the vm-builder Containerfile installs mise from a named release archive checked against its SHA-256,
 never by piping a downloaded installer into a shell.

 The image's mise line ran `curl -fsSL https://mise.jdx.dev/install.sh | sh`, so the image ran whatever that endpoint
 served at build time. The pin restates the upstream release version and archive digest in the file, the way
 `playwright.Dockerfile` restates the lock's bun row.
 */

import { readFile, } from 'node:fs/promises';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

//region Paths and detector

/**
 Text of the Containerfile beside this package.
 */
const containerfileText = await readFile(
  new URL('../Containerfile', import.meta.url,),
  'utf8',
);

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
 Value of one `ARG NAME=value` line of the Containerfile.

 @param text - Contents of the Containerfile

 @param name - Argument name

 @returns The value the file declares for that argument

 @throws {@link Error} When the file declares no such argument

 @example
 ```ts
 argumentValue(containerfileText, 'MISE_VERSION');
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

//endregion Paths and detector

await describe({
  name: 'vm-builder Containerfile mise installation',
  children: [
    it({
      name: 'recognizes a download piped into a shell and leaves a download piped into a checksum command alone',
      fn: async function detectorHasBothOutcomes() {
        expect(pipesIntoShell('RUN curl -fsSL https://example.test/install.sh | sh',),).toBe(true,);
        expect(pipesIntoShell('RUN curl -fsSL https://example.test/archive.tgz | sha256sum --check',),).toBe(false,);
      },
    },),
    it({
      name: 'never pipes a downloaded script into a shell',
      fn: async function noInstallerPipe() {
        expect(pipesIntoShell(containerfileText,),).toBe(false,);
      },
    },),
    it({
      name: 'pins mise by a named version and SHA-256 and fetches the matching release archive',
      fn: async function pinsMiseArchive() {
        /**
         Version declared for mise.
         */
        const miseVersion = argumentValue(
          containerfileText,
          'MISE_VERSION',
        );
        expect(miseVersion,).not.toBe('',);
        /**
         SHA-256 declared for the x64 Linux archive.
         */
        const miseSha256 = argumentValue(
          containerfileText,
          'MISE_SHA256_LINUX_X64',
        );
        expect(miseSha256,).toHaveLength(sha256HexLength,);
        for (const character of miseSha256) expect(lowercaseHexDigits.has(character,),).toBe(true,);
        expect(containerfileText,).toContain(['mise-v', '$', '{MISE_VERSION}', '-linux-x64.tar.gz',].join('',),);
        expect(containerfileText,).toContain(['$', '{MISE_SHA256_LINUX_X64}',].join('',),);
        expect(containerfileText,).not.toContain('mise.jdx.dev/install.sh',);
      },
    },),
  ],
},);
