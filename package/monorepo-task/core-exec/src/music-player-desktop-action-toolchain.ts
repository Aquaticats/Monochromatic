/**
 The toolchain, MinGW and system-library steps of `.github/actions/music-player-desktop/action.yml`.

 @module
 */

import {
  constants as fileConstants,
} from 'node:fs';
import {
  access,
  stat,
} from 'node:fs/promises';
import {
  delimiter,
  join,
} from 'node:path';

import {
  appendToRunnerFile,
  jsonAt,
  rawJsonText,
  readJsonFile,
  requiredEnvironment,
  runProgram,
  runProgramOrEnd,
  say,
  StepExitError,
  withoutTrailingLineBreaks,
} from './github-actions-step-support.ts';
import {
  runInOrder,
  rustcHost,
  validRustVersionPin,
} from './music-player-release-action-support.ts';

//region Shared program helpers

/**
 Runs one program and ends the step with its status when it fails.

 @param file - Program name or path

 @param args - Arguments passed without a shell

 @param cwd - Folder the program runs in

 @param env - Optional environment variables added to this process's own

 @throws {@link StepExitError} With the program's status

 @example
 ```ts
 await programOrEnd({ file: 'rustup', args: ['--version',], cwd: process.cwd(), },);
 ```
 */
async function programOrEnd(
  {
    file,
    args,
    cwd = process.cwd(),
    env,
  }: {
    readonly file: string;
    readonly args: readonly string[];
    readonly cwd?: string;
    readonly env?: Readonly<Record<string, string>>;
  },
): Promise<void> {
  await runProgramOrEnd({
    file,
    args,
    cwd,
    ...(env === undefined ? {} : { env, }),
  },);
}

/**
 Finds a program on a PATH value, the way bash's `command -v` does.

 @param name - Program name to find

 @param pathValue - The PATH value to search

 @returns The full path, or an empty string when no candidate is an executable file

 @example
 ```ts
 const gcc = await findExecutable({ name: 'gcc', pathValue: process.env.PATH ?? '', },);
 ```
 */
async function findExecutable(
  {
    name,
    pathValue,
  }: {
    readonly name: string;
    readonly pathValue: string;
  },
): Promise<string> {
  /**
   Names bash would try, including the Windows executable extensions.
   */
  const candidates = process.platform === 'win32'
    ? [
      name,
      `${name}.exe`,
      `${name}.cmd`,
      `${name}.bat`,
    ]
    : [name,];
  /**
   Every candidate path in PATH order.
   */
  const paths = pathValue.split(delimiter,)
    .filter(function notEmpty(word: string,): boolean {
      return word !== '';
    },)
    .flatMap(function inFolder(folder: string,): readonly string[] {
      return candidates.map(function inCandidate(candidate: string,): string {
        return join(
          folder,
          candidate,
        );
      },);
    },);
  /**
   Whether each candidate is an executable file.
   */
  const executable = await Promise.all(paths.map(async function isExecutablePath(candidatePath: string,): Promise<boolean> {
    try {
      /**
       What the path is, following links.
       */
      const facts = await stat(candidatePath,);
      if (!facts.isFile())
        return false;
      await access(
        candidatePath,
        fileConstants.X_OK,
      );
      return true;
    }
    catch (error) {
      // A candidate that is absent or not executable is not what command -v answers.
      if (!(Error.isError(error,)))
        throw error;
      return false;
    }
  },),);
  /**
   Index of the first executable candidate in PATH order.
   */
  const index = executable.indexOf(true,);
  if (index === (-1))
    return '';
  return paths[index] ?? '';
}

/**
 Prints the first line of captured output the way `PROGRAM | head -n 1` prints it.

 @param output - Captured standard output

 @example
 ```ts
 printFirstLine('gcc (GCC) 1.0\nrest\n',);
 ```
 */
function printFirstLine(output: string,): void {
  /**
   Where the first newline ends the first line.
   */
  const end = output.indexOf('\n',);
  if (end === (-1)) {
    if (output !== '')
      process.stdout
        .write(output,);
    return;
  }
  process.stdout
    .write(output.slice(
      0,
      end + 1,
    ),);
}

//endregion Shared program helpers

/**
 Installs and verifies the Rust toolchain pinned in `chromapm.lock.json`, the "Install the Rust toolchain pinned in
 chromapm.lock.json" step.

 @throws {@link StepExitError} With the failing command's status or 1 for a bad pin or host

 @example
 ```ts
 await installDesktopRustToolchain();
 ```
 */
export async function installDesktopRustToolchain(): Promise<void> {
  /**
   The target triple this job builds.
   */
  const target = requiredEnvironment('TARGET',);
  /**
   The parsed lock file.
   */
  const lock = await readJsonFile('chromapm.lock.json',);
  /**
   The Rust version row the lock records.
   */
  const toolchain = rawJsonText(jsonAt({
    value: lock,
    keys: [
      'tools',
      'rust',
      'version',
    ],
  },),);
  await appendToRunnerFile({
    variable: 'GITHUB_OUTPUT',
    text: `version=${toolchain}\n`,
  },);
  if (!validRustVersionPin(toolchain,)) {
    say(`::error::Unexpected Rust version in chromapm.lock.json: '${toolchain}'`,);
    throw new StepExitError(1,);
  }
  /**
   The toolchain with the GNU host suffix when this job builds the GNU target.
   */
  const installed = target === 'x86_64-pc-windows-gnu'
    ? `${toolchain}-x86_64-pc-windows-gnu`
    : toolchain;
  /**
   Whether this job lints the crate's own code for the target: the macOS leg of the tests workflow runs Clippy there,
   because Clippy for macOS needs Apple's compiler for the bundled C, so the minimal profile alone has none.
   */
  const lintsOnThisMachine = target.endsWith('-apple-darwin',);
  await programOrEnd({
    file: 'rustup',
    args: [
      'toolchain',
      'install',
      installed,
      '--profile',
      'minimal',
      ...(lintsOnThisMachine ? ['--component', 'clippy',] : []),
      '--target',
      target,
      '--no-self-update',
    ],
  },);
  await appendToRunnerFile({
    variable: 'GITHUB_ENV',
    text: `RUSTUP_TOOLCHAIN=${installed}\n`,
  },);
  await programOrEnd({
    file: 'rustc',
    args: [
      `+${installed}`,
      '-Vv',
    ],
  },);
  /**
   What `rustc -vV` printed for the host check.
   */
  const verbose = await runProgram({
    file: 'rustc',
    args: [
      `+${installed}`,
      '-vV',
    ],
    captureStdout: true,
    cwd: process.cwd(),
  },);
  if (verbose.status !== 0)
    throw new StepExitError(verbose.status,);
  /**
   The host triple the installed compiler reports.
   */
  const host = rustcHost(verbose.stdout,);
  if (host !== target) {
    say(`::error::Runner host is ${host} but this job builds ${target} natively.`,);
    throw new StepExitError(1,);
  }
}

/**
 Installs MinGW-w64 packages with the preinstalled MSYS2 and prints the package cache size, the "Install MinGW-w64 with
 the preinstalled MSYS2" step.

 @throws {@link StepExitError} With the failing command's status

 @example
 ```ts
 await installMsys2MinGW();
 ```
 */
export async function installMsys2MinGW(): Promise<void> {
  /**
   What `cygpath --windows` prints for the MSYS2 bash path.
   */
  const bashPathRun = await runProgram({
    file: 'cygpath',
    args: [
      '--windows',
      '/c/msys64/usr/bin/bash.exe',
    ],
    captureStdout: true,
    cwd: process.cwd(),
  },);
  if (bashPathRun.status !== 0)
    throw new StepExitError(bashPathRun.status,);
  /**
   The Windows path of MSYS2's bash.
   */
  const bash = withoutTrailingLineBreaks(bashPathRun.stdout,);
  await programOrEnd({
    file: bash,
    args: [
      '-lc',
      `pacman --sync --refresh --noconfirm --needed "\${MINGW_PACKAGE_PREFIX}-gcc"`,
    ],
  },);
  await programOrEnd({
    file: bash,
    args: [
      '-lc',
      'pacman --sync --clean --noconfirm',
    ],
  },);
  await programOrEnd({
    file: 'du',
    args: [
      '-sh',
      '/c/msys64/var/cache/pacman/pkg',
    ],
  },);
}

/**
 Puts the MinGW-w64 tools first on PATH, prints each tool and checks gcc targets x86_64-w64-mingw32, the "Put the
 MinGW-w64 tools first on PATH and print them" step.

 @throws {@link StepExitError} With the failing command's status or 1 when a tool or target differs

 @example
 ```ts
 await putMinGwToolsOnPath();
 ```
 */
export async function putMinGwToolsOnPath(): Promise<void> {
  await appendToRunnerFile({
    variable: 'GITHUB_PATH',
    text: 'C:\\msys64\\ucrt64\\bin\n',
  },);
  /**
   What `cygpath --windows` prints for the MinGW bin folder.
   */
  const binRun = await runProgram({
    file: 'cygpath',
    args: [
      '--windows',
      '/c/msys64/ucrt64/bin',
    ],
    captureStdout: true,
    cwd: process.cwd(),
  },);
  if (binRun.status !== 0)
    throw new StepExitError(binRun.status,);
  /**
   The Windows path of the MinGW bin folder.
   */
  const bin = withoutTrailingLineBreaks(binRun.stdout,);
  /**
   The step's PATH with that folder first.
   */
  const path = `${bin}${delimiter}${process.env
    .PATH
    ?? ''}`;
  /**
   The tools the step prints.
   */
  const tools = [
    'gcc',
    'ld',
    'dlltool',
    'windres',
    'ar',
    'cmake',
    'ninja',
  ];
  /**
   Each tool's path on the step's PATH.
   */
  const foundPaths = await Promise.all(tools.map(async function findTool(tool: string,): Promise<string> {
    return await findExecutable({
      name: tool,
      pathValue: path,
    },);
  },),);
  for (const [index, tool,] of tools.entries()) {
    process.stdout
      .write(`${tool}: `,);
    /**
     The path `command -v` would print for this tool.
     */
    const found = foundPaths[index] ?? '';
    if (found === '')
      throw new StepExitError(1,);
    say(found,);
  }
  /**
   The version commands in the order the shell ran them.
   */
  const versionCommands: readonly (readonly [
    string,
    readonly string[]
  ])[] = [
    [
      'gcc',
      ['--version',],
    ],
    [
      'ld',
      ['--version',],
    ],
  ];
  await runInOrder(versionCommands.map(function versionStep([tool, args,]: readonly [
    string,
    readonly string[]
  ],) {
    return async function printVersion(): Promise<void> {
      /**
       The version command's captured output, whose first line is printed.
       */
      const result = await runProgram({
        file: tool,
        args: [...args,],
        captureStdout: true,
        cwd: process.cwd(),
        env: { PATH: path, },
      },);
      if (result.status !== 0)
        throw new StepExitError(result.status,);
      printFirstLine(result.stdout,);
    };
  },),);
  /**
   What `gcc -dumpmachine` prints.
   */
  const machineRun = await runProgram({
    file: 'gcc',
    args: ['-dumpmachine',],
    captureStdout: true,
    cwd: process.cwd(),
    env: { PATH: path, },
  },);
  if (machineRun.status !== 0)
    throw new StepExitError(machineRun.status,);
  /**
   The machine triple without its trailing newlines.
   */
  const machine = withoutTrailingLineBreaks(machineRun.stdout,);
  say(machine,);
  if (machine !== 'x86_64-w64-mingw32') {
    say(`::error::gcc targets '${machine}', expected x86_64-w64-mingw32.`,);
    throw new StepExitError(1,);
  }
}
