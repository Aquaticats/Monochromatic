#!/usr/bin/env node

/**
 The "Validate Central bundle" step of `.github/workflows/kotlin-linter-publish.yml`: checks the signed bundle that the
 upload step sends, before anything is uploaded.

 Reads `VERSION`. Fails unless the bundle lists every artifact with its signature and its four checksum files, each
 checksum file in the staging folder matches its artifact, the bundle holds no repository metadata and no checksum of a
 signature, the documentation JAR holds `README.md` and the POM holds the coordinates and what Maven Central requires.
 `jar` of the installed JDK lists the archives.

 @example
 ```bash
 VERSION=1.2.3 node package/monorepo-task/core-exec/src/validate-kotlin-linter-central-bundle.ts
 ```
 */

import { createHash, } from 'node:crypto';
import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  failWith,
  requiredEnvironment,
  runProgram,
  runStep,
  say,
  StepExitError,
} from './github-actions-step-support.ts';
import {
  ARTIFACT_ID,
  BUILD_DIRECTORY,
  bundlePathOf,
  GROUP_ID,
} from './kotlin-linter-release-rules.ts';

/**
 The checksum files Maven Central requires beside each artifact.
 */
const CHECKSUM_ALGORITHMS: readonly string[] = [
  'md5',
  'sha1',
  'sha256',
  'sha512',
];

/**
 The names every release holds, after `detekt-rules-<version>`.
 */
const ARTIFACT_SUFFIXES: readonly string[] = [
  '.jar',
  '-sources.jar',
  '-javadoc.jar',
  '.module',
  '.pom',
];

/**
 The names of the entries of an archive, as `jar` lists them.

 @param path - Archive to list

 @returns The entry names

 @throws {@link StepExitError} With `jar`'s status when it cannot list the archive

 @example
 ```ts
 const entries = await entriesOf('bundle.zip');
 ```
 */
async function entriesOf(path: string,): Promise<readonly string[]> {
  /**
   What `jar` printed.
   */
  const listed = await runProgram({
    file: 'jar',
    args: [
      '--list',
      '--file',
      path,
    ],
    cwd: process.cwd(),
    captureStdout: true,
  },);
  if (listed.status !== 0)
    throw new StepExitError(listed.status,);
  return listed.stdout
    .split('\n',)
    .filter(function isEntry(entry: string,): boolean {
      return entry !== '';
    },);
}

/**
 Checks one artifact: it and its signature are in the bundle, and each checksum file matches it and is in the bundle.

 @param name - Artifact file name

 @param directory - Staging folder that holds the artifact and its checksum files

 @param coordinates - Path of the release inside the bundle

 @param entries - Entries of the bundle

 @throws {@link StepExitError} With status 1 and the line naming what is missing or wrong

 @example
 ```ts
 await checkArtifact({ name: 'detekt-rules-1.2.3.jar', directory, coordinates, entries, });
 ```
 */
async function checkArtifact(
  {
    name,
    directory,
    coordinates,
    entries,
  }: {
    readonly name: string;
    readonly directory: string;
    readonly coordinates: string;
    readonly entries: readonly string[];
  },
): Promise<void> {
  /**
   Path of the staged artifact.
   */
  const path = join(
    directory,
    name,
  );
  /**
   Its bytes.
   */
  const bytes = await readFile(path,);
  /**
   Its path inside the bundle.
   */
  const entry = `${coordinates}/${name}`;
  if ((!entries.includes(entry,)) || (!entries.includes(`${entry}.asc`,)))
    failWith({
      message: `::error::Bundle is missing artifact or signature: ${entry}`,
      status: 1,
    },);
  await Promise.all(CHECKSUM_ALGORITHMS.map(async function checkSum(algorithm: string,): Promise<void> {
    /**
     The checksum the staging folder holds.
     */
    const expected = (await readFile(
      `${path}.${algorithm}`,
      'utf8',
    ))
      .trim();
    /**
     The checksum of the artifact's bytes.
     */
    const actual = createHash(algorithm,)
      .update(bytes,)
      .digest('hex',);
    if ((expected !== actual) || (!entries.includes(`${entry}.${algorithm}`,)))
      failWith({
        message: `::error::Invalid or missing ${algorithm} checksum: ${entry}`,
        status: 1,
      },);
  },),);
}

/**
 Validates the bundle of one version.

 @throws {@link StepExitError} With status 1 and the line naming the first thing that is wrong

 @example
 ```ts
 await validate();
 ```
 */
async function validate(): Promise<void> {
  /**
   The version the detect step read.
   */
  const version = requiredEnvironment('VERSION',);
  if (version === '')
    failWith({
      message: '::error::VERSION is empty; the detect job must give the version the bundle is named after.',
      status: 1,
    },);
  /**
   Path of the release inside the bundle and the staging folder.
   */
  const coordinates = [
    ...GROUP_ID.split('.',),
    ARTIFACT_ID,
    version,
  ].join('/',);
  /**
   Where the artifacts are staged.
   */
  const directory = join(
    BUILD_DIRECTORY,
    'central-staging',
    coordinates,
  );
  /**
   The bundle the upload step sends.
   */
  const bundlePath = bundlePathOf(version,);
  /**
   What the bundle holds.
   */
  const entries = await entriesOf(bundlePath,);
  for (const suffix of ARTIFACT_SUFFIXES) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- the first artifact that is wrong is the one reported.
    await checkArtifact({
      name: `${ARTIFACT_ID}-${version}${suffix}`,
      directory,
      coordinates,
      entries,
    },);
  }
  if (entries.some(function isMetadata(entry: string,): boolean {
    return entry.includes('maven-metadata',);
  },)) {
    failWith({
      message: '::error::Bundle contains repository maven-metadata files',
      status: 1,
    },);
  }
  if (entries.some(function isSignatureChecksum(entry: string,): boolean {
    return entry.includes('.asc.',);
  },)) {
    failWith({
      message: '::error::Bundle contains unnecessary signature checksum files',
      status: 1,
    },);
  }
  /**
   What the documentation JAR holds.
   */
  const documentation = await entriesOf(join(
    directory,
    `${ARTIFACT_ID}-${version}-javadoc.jar`,
  ),);
  if (!documentation.includes('README.md',))
    failWith({
      message: '::error::Documentation JAR does not contain README.md',
      status: 1,
    },);
  /**
   The POM's text.
   */
  const pom = await readFile(
    join(
      directory,
      `${ARTIFACT_ID}-${version}.pom`,
    ),
    'utf8',
  );
  for (const required of [
    `<groupId>${GROUP_ID}</groupId>`,
    `<artifactId>${ARTIFACT_ID}</artifactId>`,
    `<version>${version}</version>`,
    '<name>Monochromatic detekt rules</name>',
    '<licenses>',
    '<developers>',
    '<scm>',
  ]) {
    if (!pom.includes(required,))
      failWith({
        message: `::error::POM is missing ${required}`,
        status: 1,
      },);
  }
  say(`Validated ${bundlePath}`,);
}

await runStep(validate,);
