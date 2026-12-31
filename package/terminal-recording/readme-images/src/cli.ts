/**
 Command-line entry: render four README pictures from one recording and
 print the README snippet.
 
 @module
 */

import {
  buildReadmeImages,
} from './build-images.ts';
import {
  findRepositoryRoot,
} from './cast-input.ts';
import type {
  ProgramRunner,
} from './asg.ts';
import {
  ReadmeImagesError,
} from './errors.ts';
import {
  updatePackageReadme,
} from './update-package-readme.ts';

/**
 Number of positional arguments the command requires: cast path, description
 and still-frame time.
 */
const REQUIRED_ARGUMENT_COUNT = 3;

/**
 Option that names a package whose README is brought up to date.
 */
const PACKAGE_OPTION = '--package';

/**
 Number of arguments with that option: the option and the folder.
 */
const PACKAGE_ARGUMENT_COUNT = 2;

/**
 Exit status of a failed command or a usage mistake.
 */
const FAILURE_EXIT = 1;

/**
 Exit status of a successful command.
 */
const SUCCESS_EXIT = 0;

/**
 Help text printed for `--help`.
 */
export const USAGE: string = [
  'Usage: readme-images <cast> <description> <still-time>',
  '       readme-images --package <folder>',
  '',
  'Renders <stem>-animated-light.svg, <stem>-animated-dark.svg,',
  '<stem>-still-light.svg and <stem>-still-dark.svg beside a cast under',
  'package/.../asset/readme/, then prints the README <picture> snippet.',
  '',
  '  cast         repository path package/.../asset/readme/<name>.cast',
  '  description  short text saying what the recording shows',
  '  still-time   still frame time in seconds, such as 2.5, or end for the last screen',
  '',
  'With --package it draws every recording <name>-in-<shell>.cast of a package and',
  'puts it into the README of the package: the zsh picture directly, the other',
  'shells in a collapsed section under it. The descriptions stay as they are.',
  '',
].join('\n',);

/**
 Writes text to one output stream.
 */
export type TextWriter = (text: string,) => void;

/**
 Runs the command with explicit streams and environment for tests.
 
 @param argv - arguments after the script path
 
 @param stdout - writer for the printed README snippet
 
 @param stderr - writer for usage and error text
 
 @param repositoryRoot - repository root, found from the working directory when absent
 
 @param cwd - working directory used for other relative paths
 
 @param image - container image holding asg
 
 @param runProgram - process runner, replaced by tests
 
 @returns process exit status
 
 @throws when a failure is not a {@link ReadmeImagesError}
 
 @example
 ```ts
 await main({ argv: ['package/a/asset/readme/a.cast', 'Demo', '1'], stdout: process.stdout.write.bind(process.stdout), stderr: process.stderr.write.bind(process.stderr) });
 ```
 */
export async function main({
  argv,
  stdout,
  stderr,
  repositoryRoot,
  cwd = process.cwd(),
  image,
  runProgram,
}: {
  readonly argv: readonly string[];
  readonly stdout: TextWriter;
  readonly stderr: TextWriter;
  readonly repositoryRoot?: string;
  readonly cwd?: string;
  readonly image?: string;
  readonly runProgram?: ProgramRunner;
},): Promise<number> {
  if (argv.includes('--help',) || argv.includes('-h',)) {
    stdout(USAGE,);
    return SUCCESS_EXIT;
  }
  if (argv[0] === PACKAGE_OPTION) {
    /**
     Package folder whose README is updated.
     */
    const [, packagePath,] = argv;
    if ((packagePath === undefined) || (argv.length !== PACKAGE_ARGUMENT_COUNT)) {
      stderr(`${USAGE}\n`,);
      return FAILURE_EXIT;
    }
    try {
      /**
       Scenarios put into the README.
       */
      const stems = await updatePackageReadme({
        repositoryRoot: repositoryRoot ?? await findRepositoryRoot({ startDirectory: cwd, },),
        packagePath,
      },);
      stdout(`${packagePath}: ${stems.join(', ',)}\n`,);
      return SUCCESS_EXIT;
    }
    catch (error) {
      if (error instanceof ReadmeImagesError) {
        stderr(`${error.message}\n`,);
        return FAILURE_EXIT;
      }
      throw error;
    }
  }
  if (argv.length !== REQUIRED_ARGUMENT_COUNT) {
    stderr(`${USAGE}\n`,);
    return FAILURE_EXIT;
  }
  /**
   Cast path, description and still time arguments.
   */
  const [inputPath, description, stillTime,] = argv;
  if ((inputPath === undefined) || (description === undefined)
    || (stillTime === undefined)) {
    stderr(`${USAGE}\n`,);
    return FAILURE_EXIT;
  }
  try {
    /**
     Repository root used to resolve the cast path.
     */
    const root = repositoryRoot ?? await findRepositoryRoot({ startDirectory: cwd, },);
    /**
     Result of rendering the four pictures.
     */
    const built = await buildReadmeImages({
      inputPath,
      description,
      stillTime,
      repositoryRoot: root,
      cwd,
      ...((image === undefined) ? {} : { image, }),
      ...((runProgram === undefined) ? {} : { runProgram, }),
    },);
    stdout(`${built.snippet}\n`,);
    return SUCCESS_EXIT;
  }
  catch (error) {
    if (error instanceof ReadmeImagesError) {
      stderr(`${error.message}\n`,);
      return FAILURE_EXIT;
    }
    throw error;
  }
}
