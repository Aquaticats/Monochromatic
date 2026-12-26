/**
 Fetching one Cargo package's dependencies, locked or not, which a job does before the step that compiles the package,
 so a registry that cannot be reached reads as that and not as a broken build.

 Imports only `node:` modules and sibling files that do, because the jobs run it with the runner's own Node.

 @module
 */

//region What runs a program

/**
 What one program a Rust package step starts answered.
 */
export type CargoProgramAnswer = {
  /**
   The exit status the program ended with.
   */
  readonly status: number;
  /**
   Everything the program wrote to standard output.
   */
  readonly stdout: string;
  /**
   Everything the program wrote to standard error.
   */
  readonly stderr: string;
};

/**
 What runs one program for a Rust package step.

 Injection is how the tests reach a step without a checkout or a Cargo cache.
 */
export type CargoProgramRunner = (request: {
  readonly file: string;
  readonly args: readonly string[];
  readonly cwd: string;
  readonly environment?: Readonly<Record<string, string>>;
}) => Promise<CargoProgramAnswer>;

//endregion What runs a program

//region Fetching

/**
 The Cargo program, whose rustup proxy the job gives the locked toolchain.
 */
export const CARGO_PROGRAM = 'cargo';

/**
 One package's Cargo dependencies fetched into the registry cache, locked to its manifest when asked.

 @param folder - the package folder, from the checkout root

 @param cwd - the checkout root

 @param run - what runs Cargo

 @param locked - whether Cargo refuses to change the manifest's `Cargo.lock`

 @param environment - build variables the fetch runs with, beside the ones the job has

 @returns Cargo's answer

 @example
 ```ts
 const answer = await fetchPackage({ folder: 'package/wg/cli-quicker-exempt', cwd, locked: true, run });
 ```
 */
export function fetchPackage({
  folder,
  cwd,
  run,
  locked,
  environment,
}: {
  readonly folder: string;
  readonly cwd: string;
  readonly run: CargoProgramRunner;
  readonly locked: boolean;
  readonly environment?: Readonly<Record<string, string>>;
},): Promise<CargoProgramAnswer> {
  return run({
    file: CARGO_PROGRAM,
    args: [
      'fetch',
      ...locked ? ['--locked',] : [],
      '--manifest-path',
      `${folder}/Cargo.toml`,
    ],
    cwd,
    ...(environment === undefined ? {} : { environment, }),
  },);
}

/**
 {@inheritDoc fetchPackage}

 @returns Cargo's answer
 */
export function fetchLockedPackage({
  folder,
  cwd,
  run,
  environment,
}: {
  readonly folder: string;
  readonly cwd: string;
  readonly run: CargoProgramRunner;
  readonly environment?: Readonly<Record<string, string>>;
},): Promise<CargoProgramAnswer> {
  return fetchPackage({
    folder,
    cwd,
    run,
    locked: true,
    ...(environment === undefined ? {} : { environment, }),
  },);
}

//endregion Fetching
