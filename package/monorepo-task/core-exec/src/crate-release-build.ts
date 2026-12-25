/**
 The compile step of the build job of `.github/workflows/cargo-publish.yml`, and the two checks of a binary that the
 smoke run cannot make: that a musl binary needs no loader and no shared library, and that a Windows binary needs no
 Visual C++ runtime.

 Imports only `node:` modules and sibling files that do, because a step runs on the runner's own Node.

 @module
 */

import { readFile, } from 'node:fs/promises';

import {
  failWith,
  pathFacts,
  runProgram,
  runProgramOrEnd,
  say,
  StepExitError,
} from './github-actions-step-support.ts';
import {
  binsOf,
  builtProgram,
} from './crate-release-paths.ts';
import {
  type Leg,
  legFlag,
  legText,
} from './crate-release-leg.ts';

/**
 Variables that name the C compiler of the two musl targets to the crates that compile C (`cc-rs`, `cmake-rs`). A GNU
 build never reads a musl-only variable.
 */
const MUSL_COMPILER_VARIABLES = {
  CC_x86_64_unknown_linux_musl: 'musl-gcc',
  CC_aarch64_unknown_linux_musl: 'musl-gcc',
} as const;

/**
 What every DLL name of the Visual C++ runtime starts with, which a program's import table holds in plain ASCII:
 `vcruntime140.dll`, `vcruntime140_1.dll`.
 */
const RUNTIME_NAME_START = 'vcruntime';

/**
 How such a DLL name ends.
 */
const RUNTIME_NAME_END = '.dll';

/**
 The characters that may stand between the two: the runtime's version number and its parts.
 */
const RUNTIME_NAME_MIDDLE = '0123456789_';

/**
 Whether a text holds the name of a Visual C++ runtime DLL, in one pass over the text.

 @param text - Text in lower case

 @returns True when some place holds the start, then version characters only, then the end

 @example
 ```ts
 namesVisualCppRuntime('mz vcruntime140.dll',);
 ```
 */
function namesVisualCppRuntime(text: string,): boolean {
  for (let at = text.indexOf(RUNTIME_NAME_START,); at !== (-1); at = text.indexOf(
    RUNTIME_NAME_START,
    at + RUNTIME_NAME_START.length,
  )) {
    /**
     Index after the version characters that follow the start.
     */
    let end = at + RUNTIME_NAME_START.length;
    while ((end < text.length) && RUNTIME_NAME_MIDDLE.includes(text.charAt(end,),))
      end += 1;
    if (text.startsWith(
      RUNTIME_NAME_END,
      end,
    ))
      return true;
  }
  return false;
}

/**
 Builds the release binaries of one crate for one target, in the crate's folder: exactly the ones the entry names.

 @param leg - The matrix entry

 @throws {@link StepExitError} With `cargo`'s own status

 @example
 ```ts
 await buildBinaries(leg,);
 ```
 */
export async function buildBinaries(leg: Leg,): Promise<void> {
  await runProgramOrEnd({
    file: 'cargo',
    args: [
      'build',
      '--release',
      // The dependency versions the published crate's Cargo.lock records.
      ...(legFlag({
        leg,
        key: 'lockedBuild',
      },) ? ['--locked',] : []),
      '--target',
      legText({
        leg,
        key: 'target',
      },),
      ...binsOf(leg,)
        .flatMap(function namedForCargo(bin,) {
          return [
            '--bin',
            bin,
          ];
        },),
    ],
    cwd: legText({
      leg,
      key: 'directory',
    },),
    ...(legFlag({
      leg,
      key: 'muslCompiler',
    },) ? { env: MUSL_COMPILER_VARIABLES, } : {}),
  },);
}

/**
 Proves one built binary is statically linked: no program interpreter and no shared library.

 @param program - Path of the binary

 @throws {@link StepExitError} With the status of `file` or `readelf`, and 1 when the binary is not static

 @example
 ```ts
 await checkOneIsStatic('package/a/target/x86_64-unknown-linux-musl/release/a',);
 ```
 */
async function checkOneIsStatic(program: string,): Promise<void> {
  await runProgramOrEnd({
    file: 'file',
    args: [program,],
    cwd: process.cwd(),
  },);
  /**
   What `readelf` printed for the program headers and for the dynamic section.
   */
  const [headers, dynamic,] = await Promise.all([
    '--program-headers',
    '--dynamic',
  ].map(async function read(option,) {
    /**
     One `readelf` run; it exits 0 and says so in words when there is no dynamic section at all.
     */
    const run = await runProgram({
      file: 'readelf',
      args: [
        option,
        program,
      ],
      cwd: process.cwd(),
      captureStdout: true,
    },);
    if (run.status !== 0)
      throw new StepExitError(run.status,);
    return run.stdout;
  },),);
  if (headers?.includes('program interpreter',) !== false)
    failWith({
      message: `::error::${program} names a program interpreter, so the archive is not static`,
      status: 1,
    },);
  if (dynamic?.includes('NEEDED',) !== false)
    failWith({
      message: `::error::${program} needs a shared library, so the archive is not static`,
      status: 1,
    },);
  say(`${program} names no interpreter and needs no shared library`,);
}

/**
 Proves every built binary is statically linked. A dynamically linked one would still pass the smoke run on the Ubuntu
 runner that built it, and fail on an Alpine host.

 @param leg - The matrix entry, whose target is a musl one

 @throws {@link StepExitError} As the check of one binary

 @example
 ```ts
 await checkStaticallyLinked(leg,);
 ```
 */
export async function checkStaticallyLinked(leg: Leg,): Promise<void> {
  for (const bin of binsOf(leg,))
    // oxlint-disable-next-line eslint/no-await-in-loop -- the lines of one binary print together, in the entry's order.
    await checkOneIsStatic(builtProgram({
      leg,
      bin,
    },),);
}

/**
 Proves one Windows binary imports no Visual C++ runtime.

 @param program - Path of the binary

 @throws {@link StepExitError} With status 1 when the binary is missing or imports the runtime

 @example
 ```ts
 await checkOneImportsNoRuntime('package/a/target/x86_64-pc-windows-msvc/release/a.exe',);
 ```
 */
async function checkOneImportsNoRuntime(program: string,): Promise<void> {
  if (!(await pathFacts(program,)).isFile)
    failWith({
      message: `::error::${program} is not there, so what it imports cannot be read. The build step makes it.`,
      status: 1,
    },);
  /**
   The file's bytes as one character each, in lower case, since the loader matches a DLL name whatever its case.
   */
  const bytes = (await readFile(
    program,
    'latin1',
  )).toLowerCase();
  if (namesVisualCppRuntime(bytes,))
    failWith({
      message: `::error::${program} imports the Visual C++ runtime, so it needs the redistributable`,
      status: 1,
    },);
  say(`${program} imports no Visual C++ runtime`,);
}

/**
 Proves no built binary imports the Visual C++ runtime, which a Windows machine without Microsoft's redistributable
 lacks. The build runners have it, so the smoke run cannot catch that.

 @param leg - The matrix entry, whose target is a Windows one

 @throws {@link StepExitError} As the check of one binary

 @example
 ```ts
 await checkNoVisualCppRuntime(leg,);
 ```
 */
export async function checkNoVisualCppRuntime(leg: Leg,): Promise<void> {
  for (const bin of binsOf(leg,))
    // oxlint-disable-next-line eslint/no-await-in-loop -- the first binary that imports it is the one reported.
    await checkOneImportsNoRuntime(builtProgram({
      leg,
      bin,
    },),);
}
