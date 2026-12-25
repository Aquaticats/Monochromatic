/**
 Running programs, above all the `gradle` program of the version one of this repository's builds names.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import {
  glob,
  readFile,
} from 'node:fs/promises';
import { homedir, } from 'node:os';
import {
  basename,
  join,
} from 'node:path';

/**
 What a program did.
 */
export type ProgramRun = {
  /**
   Whether it exited with status zero.
   */
  readonly passed: boolean;
  /**
   Everything it printed, both streams.
   */
  readonly output: string;
};

/**
 Runs a program to its end.

 @param file - the program

 @param args - its arguments

 @param cwd - folder it runs in

 @param environment - variables added to this process's own

 @returns how it ended and what it printed

 @example
 ```ts
 await run({ file: 'javac', args: ['-version'], cwd: '.', environment: {}, });
 ```
 */
export async function run({
  file,
  args,
  cwd,
  environment,
}: {
  readonly file: string;
  readonly args: readonly string[];
  readonly cwd: string;
  readonly environment: Readonly<Record<string, string>>;
},): Promise<ProgramRun> {
  /**
   The running program.
   */
  const child = spawn(
    file,
    args,
    {
      cwd,
      env: {
        ...process.env,
        ...environment,
      },
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
    },
  );
  /**
   What it has printed so far.
   */
  const printed: string[] = [];
  /**
   Keeps one piece of what the program printed.

   @param piece - the piece
   */
  function keep(piece: Buffer,): void {
    printed.push(piece.toString('utf8',),);
  }
  child.stdout
    .on(
    'data',
    keep,
    );
  child.stderr
    .on(
    'data',
    keep,
    );
  /**
   What the program's end reports: the exit status first, `null` for a program a signal ended.
   */
  const ended: unknown[] = await once(
    child,
    'close',
  );
  return {
    passed: ended[0] === 0,
    output: printed.join('',),
  };
}

/**
 A program of the JDK the builds run on: the one `JAVA_HOME` names, which Gradle takes too, and otherwise the one on
 `PATH`.

 @param name - the program, as `javac`

 @returns what to start

 @example
 ```ts
 jdkProgram('jar',);
 ```
 */
export function jdkProgram(name: string,): string {
  /**
   The JDK's folder, when the environment names one.
   */
  const home = process.env
    .JAVA_HOME;
  return home === undefined ? name : join(
    home,
    'bin',
    name,
  );
}

/**
 Where Gradle keeps what it downloaded for this account.

 @returns the folder

 @example
 ```ts
 gradleUserHome();
 ```
 */
function gradleUserHome(): string {
  return process.env
    .GRADLE_USER_HOME
    ?? join(
      homedir(),
      '.gradle',
    );
}

/**
 The `gradle` program of the version a build's wrapper names, fetched by the wrapper when it is not yet there.

 @param build - folder of the build

 @returns the program's path

 @throws {@link Error} When the wrapper ran and left no such program

 @example
 ```ts
 await gradleProgramOf(BUILDS.kotlinLinter,);
 ```
 */
export async function gradleProgramOf(build: string,): Promise<string> {
  /**
   The wrapper's settings, whose address ends in the name of the distribution.
   */
  const properties = await readFile(
    join(
      build,
      'gradle',
      'wrapper',
      'gradle-wrapper.properties',
    ),
    'utf8',
  );
  /**
   The line naming the distribution.
   */
  const line = properties.split('\n',)
    .find(function namesTheDistribution(candidate: string,): boolean {
      return candidate.startsWith('distributionUrl=',);
    },)
    ?? '';
  /**
   The distribution's name, as `gradle-9.9.3-bin`.
   */
  const distribution = basename(
    line.trim(),
    '.zip',
  );
  /**
   Where the wrapper unpacks it, the folder of the address's digest left open.
   */
  const pattern = join(
    gradleUserHome(),
    'wrapper',
    'dists',
    distribution,
    '*',
    distribution.slice(
      0,
      distribution.lastIndexOf('-',),
    ),
    'bin',
    'gradle',
  );
  /**
   The programs found before and, when there is none, after the wrapper fetched one.
   */
  const found = await Array.fromAsync(glob(pattern,),);
  if (found.length === 0) {
    await run({
      file: join(
        build,
        'gradlew',
      ),
      args: ['--version',],
      cwd: build,
      environment: {},
    },);
    found.push(
      ...await Array.fromAsync(glob(pattern,),),
    );
  }
  /**
   The first of them; two folders of one distribution hold the same program.
   */
  const [program,] = found;
  if (program === undefined) throw new Error(`no Gradle at ${pattern}: the wrapper of ${build} did not fetch it`,);
  return program;
}
