/**
 Says what the Rust library in `dist/native` is built from, as one digest, so a library that is already there is built again
 only when something it is built from has changed.

 The checks at GitHub also name the kept library by this digest. They ask for it before any package is installed, so this file
 imports only `node:` modules.

 @module
 */

import { spawn, } from 'node:child_process';
import { createHash, } from 'node:crypto';
import { once, } from 'node:events';
import {
  readdir,
  readFile,
} from 'node:fs/promises';
import {
  join,
  relative,
  sep,
} from 'node:path';
import { text, } from 'node:stream/consumers';

/**
 The crates the library is compiled from, beside this package. `what-the-library-is-built-from.unit.test.ts` fails when one of
 them uses a crate of this repository that is missing here.
 */
export const LIBRARY_CRATES: readonly string[] = [
  'c-library',
  'core-rust',
];

/**
 Cargo's own output folder inside a crate, which is no source.
 */
const CARGO_OUTPUT_FOLDER = 'target';

/**
 Every variable of the environment whose name starts like this changes what Cargo builds.
 */
const CARGO_SETTING_LEADS: readonly string[] = [
  'CARGO_BUILD_',
  'CARGO_ENCODED_RUSTFLAGS',
  'CARGO_PROFILE_',
  'CARGO_TARGET_',
  'RUSTC',
  'RUSTFLAGS',
];

/**
 The one such variable that only says where Cargo puts its files.
 */
const CARGO_FOLDER_SETTING = 'CARGO_TARGET_DIR';

/**
 The Rust compiler's whole answer to the question for its version.

 @param environment - environment the compiler is looked up in

 @returns what it printed

 @throws when there is none or it fails
 */
async function rustcVersion(environment: Readonly<NodeJS.ProcessEnv>,): Promise<string> {
  /**
   The running compiler.
   */
  const child = spawn(
    'rustc',
    [
      '--version',
      '--verbose',
    ],
    {
      env: environment,
      stdio: [
        'ignore',
        'pipe',
        'inherit',
      ],
    },
  );
  /**
   Its answer and its end.
   */
  const [printed,] = await Promise.all([
    text(child.stdout,),
    once(
      child,
      'close',
    ),
  ],);
  if (child.exitCode !== 0)
    throw new Error('rustc --version --verbose failed; its own words are on standard error',);
  return printed;
}

/**
 Every source file of one crate, in a fixed order.

 @param crate - folder of the crate

 @returns the files' full paths
 */
async function sourceFilesOf(crate: string,): Promise<readonly string[]> {
  /**
   Everything below the crate's folder.
   */
  const entries = await readdir(
    crate,
    {
      recursive: true,
      withFileTypes: true,
    },
  );
  return entries
    .filter(function isSource(entry,): boolean {
      return entry.isFile()
        && (!relative(
          crate,
          entry.parentPath,
        )
          .split(sep,)
          .includes(CARGO_OUTPUT_FOLDER,));
    },)
    .map(function pathOf(entry,): string {
      return join(
        entry.parentPath,
        entry.name,
      );
    },)
    .toSorted();
}

/**
 What a library is built from.
 */
export type LibraryInputs = {
  /**
   SHA-256 digest of all of it, in lowercase hexadecimal.
   */
  readonly digest: string;
  /**
   Release of the Rust compiler, such as `1.103.0-nightly`.
   */
  readonly compiler: string;
};

/**
 How `rustc --version --verbose` starts the line that holds the release.
 */
const RELEASE_LEAD = 'release: ';

/**
 Everything the library is built from: the crates' files, the repository's Cargo settings, the compiler, and the
 environment's settings for Cargo.

 @param packageFolder - root folder of this package

 @param crates - folders of the crates, by default the ones beside this package

 @param environment - environment the build runs in

 @returns digest and compiler

 @throws when there is no Rust compiler to ask for its version

 @example
 ```ts
 await whatTheLibraryIsBuiltFrom({ packageFolder: '/repository/package/desktop-notification/core' });
 ```
 */
export async function whatTheLibraryIsBuiltFrom({
  packageFolder,
  crates = LIBRARY_CRATES.map(function folderOf(name,): string {
    return join(
      packageFolder,
      '..',
      name,
    );
  },),
  environment = process.env,
}: {
  readonly packageFolder: string;
  readonly crates?: readonly string[];
  readonly environment?: Readonly<NodeJS.ProcessEnv>;
},): Promise<LibraryInputs> {
  /**
   Root folder of the repository.
   */
  const repository = join(
    packageFolder,
    '..',
    '..',
    '..',
  );
  /**
   Every file that goes in.
   */
  const files = [
    ...(await Promise.all(crates.map(sourceFilesOf,),)).flat(),
    join(
      repository,
      '.cargo',
      'config.toml',
    ),
  ];
  /**
   Each file's content and the compiler's version.
   */
  const [contents, compiler,] = await Promise.all([
    Promise.all(files.map(async function contentOf(file,): Promise<Buffer> {
      return await readFile(file,);
    },),),
    rustcVersion(environment,),
  ],);
  /**
   The environment's settings for Cargo.
   */
  const settings = Object.keys(environment,)
    .filter(function isCargoSetting(name,): boolean {
      return (name !== CARGO_FOLDER_SETTING) && CARGO_SETTING_LEADS.some(function startsLike(lead,): boolean {
        return name.startsWith(lead,);
      },);
    },)
    .toSorted()
    .map(function withValue(name,): readonly string[] {
      return [
        name,
        environment[name] ?? '',
      ];
    },);
  /**
   The digest while it is being fed. Every piece goes in with its length, so two pieces never run into one another.
   */
  const digest = createHash('sha256',);
  for (const [index, file,] of files.entries()) {
    /**
     What is in this file.
     */
    const content = contents[index] ?? Buffer.alloc(0,);
    /**
     Its place in the repository, the same on every computer.
     */
    const place = relative(
      repository,
      file,
    )
      .split(sep,)
      .join('/',);
    digest.update(JSON.stringify([
      place,
      content.length,
    ],),);
    digest.update(content,);
  }
  digest.update(JSON.stringify([
    compiler,
    settings,
  ],),);
  /**
   The line of the compiler's answer that names its release.
   */
  const release = compiler
    .split('\n',)
    .find(function isRelease(line,): boolean {
      return line.startsWith(RELEASE_LEAD,);
    },);
  if (release === undefined)
    throw new Error(`rustc --version --verbose printed no line that starts with "${RELEASE_LEAD}": ${compiler}`,);
  return {
    digest: digest.digest('hex',),
    compiler: release.slice(RELEASE_LEAD.length,)
      .trim(),
  };
}

/**
 An environment that holds only some of another one's variables.

 @param environment - the whole environment

 @param names - variables to keep

 @returns those of them that are set

 @example
 ```ts
 environmentWithOnly({ environment: process.env, names: ['HOME', 'PATH'] });
 ```
 */
export function environmentWithOnly({
  environment,
  names,
}: {
  readonly environment: Readonly<NodeJS.ProcessEnv>;
  readonly names: readonly string[];
},): Readonly<Record<string, string>> {
  return Object.fromEntries(names.flatMap(function entryOf(name,): readonly (readonly [
    string,
    string,
  ])[] {
    /**
     Its value, when it is set.
     */
    const value = environment[name];
    return value === undefined ? [] : [[
      name,
      value,
    ],];
  },),);
}

/**
 The variables the Pants task `build.native` gets, as `BUILD` lists them. The library is built with these and no others, so
 a setting only another program can see must not change its name.
 */
export const VARIABLES_OF_THE_BUILD_TASK: readonly string[] = [
  'CARGO_HOME',
  'HOME',
  'PATH',
  'RUSTUP_HOME',
];
