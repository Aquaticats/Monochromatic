#!/usr/bin/env node

/**
 Writes the file of library checksums of each Gradle build anew: `gradle/verification-metadata.xml`, which Gradle checks
 every download and every cached library against.

 Run it after changing a library or a plugin version, or Gradle itself. With `--moved` it writes only the builds whose
 declarations are not those their file was written from, which is what the daily update runs on a rented machine. With
 `--list-moved` it names those builds and writes nothing: a line each, the build's name, a tab and its folder.

 Takes `JAVA_HOME`, `ANDROID_HOME` and `RUSTUP_TOOLCHAIN` from the environment, and otherwise from
 `.cache/chromapm.env.json`, where `chromapm install` declares the locked ones. Fetches what Gradle has not got yet, so it
 needs the network. Imports only `node:` modules and sibling files that do.

 @example
 ```bash
 pants --no-pantsd export-codegen //package/gradle/write-library-checksums:write
 ```
 */

import { readFile, } from 'node:fs/promises';
import {
  delimiter,
  join,
} from 'node:path';

import {
  declarationsMoved,
  movedBuildsOf,
} from './declarations-moved.ts';
import {
  CHECKSUMMED_BUILDS,
  type ChecksummedBuild,
} from './gradle-builds.ts';
import { writeChecksums, } from './write-checksums.ts';

/**
 The repository this file is in.
 */
const REPOSITORY = join(
  import.meta.dirname,
  '..',
  '..',
  '..',
  '..',
);

/**
 The variables the builds need of the locked tools.
 */
const TOOL_VARIABLES = [
  'JAVA_HOME',
  'ANDROID_HOME',
  'RUSTUP_TOOLCHAIN',
] as const;

/**
 What `chromapm install` declares of the locked tools, or nothing where it has not run.

 @returns the declaration's values by name

 @example
 ```ts
 await declaredToolVariables();
 ```
 */
async function declaredToolVariables(): Promise<Readonly<Record<string, unknown>>> {
  try {
    /**
     The declaration as a value.
     */
    const declaration: unknown = JSON.parse(await readFile(
      join(
        REPOSITORY,
        '.cache',
        'chromapm.env.json',
      ),
      'utf8',
    ),);
    return ((typeof declaration) === 'object') && (declaration !== null) ? { ...declaration, } : {};
  }
  catch (error) {
    if (Error.isError(error,) && ('code' in error)
      && (error.code === 'ENOENT'))
      return {};
    throw error;
  }
}

/**
 The environment the builds run in: what is set already, then the locked tools.

 @returns the variables to add

 @example
 ```ts
 await buildEnvironment();
 ```
 */
async function buildEnvironment(): Promise<Readonly<Record<string, string>>> {
  /**
   The locked tools.
   */
  const declared = await declaredToolVariables();
  /**
   The path this process has.
   */
  const inherited = process
    .env
    .PATH
    ?? '';
  return Object.fromEntries([
    ...TOOL_VARIABLES.flatMap(function variableOf(name: string,): (readonly [
      string,
      string
    ])[] {
      /**
       What is set, or else declared.
       */
      const value = process.env[name] ?? declared[name];
      return (typeof value) === 'string' ? [[
        name,
        value,
      ],] : [];
    },),
    // Gradle runs cargo for the app's generated bindings, so the locked tools stand first on the path.
    [
      'PATH',
      `${join(
        REPOSITORY,
        '.cache',
        'chromapm-bin',
      )}${delimiter}${inherited}`,
    ],
  ],);
}

/**
 Writes the checksum files of the builds asked for.

 @param args - the command line's words

 @throws {@link Error} For a word it does not know, and as {@link writeChecksums} does

 @example
 ```ts
 await writeAll(['--moved'],);
 ```
 */
async function writeAll(args: readonly string[],): Promise<void> {
  if (args.includes('--list-moved',)) {
    for (const build of await movedBuildsOf({
      repository: REPOSITORY,
      builds: CHECKSUMMED_BUILDS,
    },)) {
      process.stdout
        .write(`${build.name}\t${build.folder}\n`,);
    }
    return;
  }
  /**
   The words that are neither the switch nor a build's name.
   */
  const unknown = args.filter(function isUnknown(word: string,): boolean {
    return (word !== '--moved') && (!CHECKSUMMED_BUILDS.some(function isNamed(build: ChecksummedBuild,): boolean {
      return build.name === word;
    },));
  },);
  if (unknown.length > 0) throw new Error(`not a build of this program or --moved: ${unknown.join(' ',)}`,);
  /**
   The builds named, or all of them.
   */
  const named = CHECKSUMMED_BUILDS.filter(function isAskedFor(build: ChecksummedBuild,): boolean {
    return args.every(function isSwitch(word: string,): boolean {
      return word === '--moved';
    },) || args.includes(build.name,);
  },);
  /**
   What the builds run under.
   */
  const environment = await buildEnvironment();
  /* oxlint-disable eslint/no-await-in-loop -- one Gradle at a time: each takes most of the machine and they share its caches */
  for (const build of named) {
    /**
     The build's folder.
     */
    const folder = join(
      REPOSITORY,
      build.folder,
    );
    if (args.includes('--moved',) && (!(await declarationsMoved({
      build: folder,
      declarations: build.declarations,
    },)))) {
      process.stdout
        .write(`${build.name}: no library declaration changed since its checksum file was written\n`,);
      continue;
    }
    /**
     What was written.
     */
    const written = await writeChecksums({
      build: folder,
      gradle: join(
        folder,
        'gradlew',
      ),
      words: build.words,
      declarations: build.declarations,
      environment,
    },);
    process.stdout
      .write(`${build.name}: wrote checksums of ${String(written.files,)} library files\n`,);
  }
  /* oxlint-enable eslint/no-await-in-loop */
}

await writeAll(process.argv
  .slice(2,),);
