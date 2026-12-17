/**
 The build and Windows linker-check steps of `.github/actions/music-player-desktop/action.yml`.

 @module
 */

import {
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  requiredEnvironment,
  runProgram,
  runProgramOrEnd,
  say,
  StepExitError,
  withoutTrailingLineBreaks,
} from './github-actions-step-support.ts';
import { pythonSplitLines, } from './music-player-release-action-support.ts';

//region Reading and matching text the way the Python check did

/**
 The characters that separate words in the linker command's quoted-program expression.
 */
const COMMAND_WHITESPACE = ' \t\n\r\v\f';

/**
 The suffix a Windows executable name ends with.
 */
const WINDOWS_EXE_SUFFIX = '.exe';

/**
 How many bytes of the linker arguments the step prints.
 */
const LINKER_HEAD_BYTES = 400;

/**
 Whether a character separates words for the linker command's quoted-program expression.

 @param character - Character to test

 @returns True for ASCII whitespace

 @example
 ```ts
 const space = isCommandWhitespace(' ',); // true
 ```
 */
function isCommandWhitespace(character: string,): boolean {
  return COMMAND_WHITESPACE.includes(character,);
}

/**
 Finds the first double-quoted word at the start of the line or after whitespace, as the Python check's expression did.

 @param line - First non-blank line of the linker arguments

 @returns Whether one was found and the text between its quotes

 @example
 ```ts
 const found = firstQuotedWord('LINK.EXE "C:/link.exe" /OUT:x',);
 ```
 */
function firstQuotedWord(line: string,): {
  readonly found: boolean;
  readonly word: string
} {
  for (let index = 0; index < line.length; index += 1) {
    if (line[index] !== '"')
      continue;
    if ((index > 0) && (!isCommandWhitespace(line[index - 1] ?? '',)))
      continue;
    for (let inner = index + 1; inner < line.length; inner += 1) {
      if (line[inner] === '\\') {
        inner += 1;
        continue;
      }
      if (line[inner] === '"')
        return {
          found: true,
          word: line.slice(
            index + 1,
            inner,
          ),
        };
    }
  }
  return {
    found: false,
    word: '',
  };
}

/**
 Whether a file name is gcc with an optional `x86_64-w64-mingw32-` prefix and `.exe` suffix, as the GNU linker rule
 accepts.

 @param name - Lowercased file name of the linker program

 @returns True when the name matches the GNU gcc rule

 @example
 ```ts
 const gcc = isGnuGccName('x86_64-w64-mingw32-gcc.exe',); // true
 ```
 */
function isGnuGccName(name: string,): boolean {
  /**
   The name without a Windows executable suffix.
   */
  const base = name.endsWith(WINDOWS_EXE_SUFFIX,)
    ? name.slice(
      0,
      name.length - WINDOWS_EXE_SUFFIX.length,
    )
    : name;
  if (base === 'gcc')
    return true;
  /**
   The suffix that carries the target triple before the program name.
   */
  const suffix = '-w64-mingw32-gcc';
  if (!base.endsWith(suffix,))
    return false;
  /**
   The target prefix before that suffix.
   */
  const prefix = base.slice(
    0,
    -suffix.length,
  );
  if (prefix.length === 0)
    return false;
  for (const character of prefix) {
    /**
     Whether it is a lowercase letter, a digit or an underscore.
     */
    const allowed = (('a' <= character) && (character <= 'z'))
      || (('0' <= character) && (character <= '9'))
      || (character === '_');
    if (!allowed)
      return false;
  }
  return true;
}

//endregion Reading and matching text the way the Python check did

/**
 Prepares the isolated GNU release cargo home and returns the environment override that points cargo at it.

 @param app - The desktop crate folder the command runs in

 @returns The `CARGO_HOME` override

 @throws {@link StepExitError} With `cygpath`'s status when it failed

 @example
 ```ts
 const env = await gnuCargoHome({ app: 'package/music-player/desktop-app', },);
 ```
 */
async function gnuCargoHome({ app, }: { readonly app: string },): Promise<Readonly<Record<string, string>>> {
  /**
   The runner temporary folder.
   */
  const runnerTemp = requiredEnvironment('RUNNER_TEMP',);
  await runProgramOrEnd({
    file: 'mkdir',
    args: [
      '--parents',
      `${runnerTemp}/release-gnu-cargo`,
    ],
    cwd: app,
  },);
  /**
   What `cygpath --windows` prints for the isolated GNU registry.
   */
  const cargoHomeRun = await runProgram({
    file: 'cygpath',
    args: [
      '--windows',
      `${runnerTemp}/release-gnu-cargo`,
    ],
    captureStdout: true,
    cwd: app,
  },);
  if (cargoHomeRun.status !== 0)
    throw new StepExitError(cargoHomeRun.status,);
  return { CARGO_HOME: withoutTrailingLineBreaks(cargoHomeRun.stdout,), };
}

/**
 Builds the desktop release binary, isolating the GNU release registry from the test caches, the "Build the desktop
 binary" step.

 @throws {@link StepExitError} With the failing command's status

 @example
 ```ts
 await buildDesktopBinary();
 ```
 */
export async function buildDesktopBinary(): Promise<void> {
  /**
   The target triple this job builds.
   */
  const target = requiredEnvironment('TARGET',);
  /**
   The runner OS identifier.
   */
  const operatingSystem = requiredEnvironment('OS',);
  /**
   The desktop crate folder the old step ran in.
   */
  const app = join(
    process.cwd(),
    'package/music-player/desktop-app',
  );
  /**
   The environment override for this build, empty when the inherited environment applies.
   */
  const env = target === 'x86_64-pc-windows-gnu'
    ? await gnuCargoHome({ app, },)
    : {};
  if (operatingSystem === 'windows') {
    /**
     The runner temporary folder that receives the linker arguments.
     */
    const runnerTemp = requiredEnvironment('RUNNER_TEMP',);
    /**
     The cargo rustc run that prints the linker command.
     */
    const linkRun = await runProgram({
      file: 'cargo',
      args: [
        'rustc',
        '--release',
        '--locked',
        '--target',
        target,
        '--bin',
        'music-player',
        '--',
        '--print',
        'link-args',
      ],
      cwd: app,
      captureStdout: true,
      env,
    },);
    if (linkRun.status !== 0)
      throw new StepExitError(linkRun.status,);
    await writeFile(
      `${runnerTemp}/link-args.txt`,
      linkRun.stdout,
      'utf8',
    );
    return;
  }
  await runProgramOrEnd({
    file: 'cargo',
    args: [
      'build',
      '--release',
      '--locked',
      '--target',
      target,
    ],
    cwd: app,
    env,
  },);
}

/**
 Checks the linker program rustc ran on Windows, the "Check the linker rustc ran (Windows)" step.

 @throws {@link StepExitError} With the failing check or file read

 @example
 ```ts
 await checkWindowsLinker();
 ```
 */
export async function checkWindowsLinker(): Promise<void> {
  /**
   The target triple whose linker rule applies.
   */
  const target = requiredEnvironment('TARGET',);
  /**
   The runner temporary folder that holds `link-args.txt`.
   */
  const runnerTemp = requiredEnvironment('RUNNER_TEMP',);
  /**
   The whole linker argument output.
   */
  const text = await readFile(
    `${runnerTemp}/link-args.txt`,
    'utf8',
  );
  /**
   The first line with any non-whitespace character.
   */
  const firstLine = pythonSplitLines(text,)
    .find(function nonBlank(line: string,): boolean {
      return line.trim() !== '';
    },)
    ?? '';
  /**
   The first double-quoted word in that line, the linker program.
   */
  const found = firstQuotedWord(firstLine,);
  if (!found.found) {
    say('::error::No linker program found in the output of --print link-args.',);
    say(firstLine.slice(
      0,
      LINKER_HEAD_BYTES,
    ),);
    throw new StepExitError(1,);
  }
  /**
   The linker program path without its surrounding quotes.
   */
  const program = found.word;
  /**
   The last path separator in the program path, or -1.
   */
  const separator = Math.max(
    program.lastIndexOf('\\',),
    program.lastIndexOf('/',),
  );
  /**
   The program's file name in lowercase.
   */
  const name = program.slice(separator + 1,)
    .toLowerCase();
  say(`linker program: ${program}`,);
  if (name.includes('lld',)) {
    say(`::error::rustc linked with lld: ${program}`,);
    throw new StepExitError(1,);
  }
  if (target.endsWith('-pc-windows-msvc',)) {
    if (name !== 'link.exe') {
      say(`::error::The MSVC target was not linked by link.exe: ${program}`,);
      throw new StepExitError(1,);
    }
  }
  else if (target === 'x86_64-pc-windows-gnu') {
    if (!isGnuGccName(name,)) {
      say(`::error::The GNU target was not linked through gcc: ${program}`,);
      throw new StepExitError(1,);
    }
    if (!text.includes('-fuse-ld=bfd',)) {
      say('::error::The GNU target link line lacks -fuse-ld=bfd (GNU ld).',);
      throw new StepExitError(1,);
    }
    if (!text.includes('--subsystem,windows',)) {
      say('::error::The GNU target link line lacks --subsystem,windows.',);
      throw new StepExitError(1,);
    }
  }
  else {
    say(`::error::No linker rule for target ${target}`,);
    throw new StepExitError(1,);
  }
  say(`linker check passed for ${target}`,);
}
