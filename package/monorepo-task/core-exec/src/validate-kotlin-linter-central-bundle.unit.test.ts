/**
 Exercises `validate-kotlin-linter-central-bundle.ts`, the step of `.github/workflows/kotlin-linter-publish.yml` that
 checks the signed bundle before the upload, as the workflow runs it.

 The release is made up: its files hold stand-in bytes and its signatures are not signatures, which the step does not
 verify. The archives and the listing are the installed JDK's `jar`, and the checksums are computed from the bytes.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { createHash, } from 'node:crypto';
import {
  mkdir,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { bundlePathOf, } from '../dist/final/node/testing-publish-and-cache-steps.mjs';
import { createStepFixture, } from './github-actions-step-fixture.ts';
import type { StepRun, } from './github-actions-step-fixture-types.ts';
import { runStepProgram, } from './recording-stand-in-programs-fixture.ts';

/**
 The release's version.
 */
const VERSION = '1.2.3';

/**
 Where the release sits in the staging folder and inside the bundle.
 */
const COORDINATES = `cat/aquati/monochromatic/detekt-rules/${VERSION}`;

/**
 What every artifact's name starts with.
 */
const STEM = `detekt-rules-${VERSION}`;

/**
 A POM with everything the step asks for.
 */
const POM = [
  '<project>',
  '<groupId>cat.aquati.monochromatic</groupId>',
  '<artifactId>detekt-rules</artifactId>',
  `<version>${VERSION}</version>`,
  '<name>Monochromatic detekt rules</name>',
  '<licenses></licenses>',
  '<developers></developers>',
  '<scm></scm>',
  '</project>',
].join('\n',);

/**
 The checksum files beside each artifact.
 */
const ALGORITHMS = [
  'md5',
  'sha1',
  'sha256',
  'sha512',
] as const;

/**
 What differs from a release that passes.
 */
type Fault = {
  readonly pom?: string;
  readonly documentationFile?: string;
  readonly removedBeforeBundling?: string;
  readonly addedBeforeBundling?: string;
  readonly rewrittenAfterBundling?: Readonly<Record<string, string>>;
  readonly version?: string;
};

/**
 Makes a release, bundles it and runs the step.

 @param fault - What to make wrong

 @returns What the step left

 @example
 ```ts
 const run = await validate({});
 ```
 */
async function validate(fault: Fault,): Promise<StepRun> {
  await using fixture = await createStepFixture();
  const staging = join(
    fixture.checkout,
    'package/linter/kotlin/build/central-staging',
  );
  const release = join(
    staging,
    COORDINATES,
  );
  await mkdir(
    release,
    { recursive: true, },
  );
  const documentation = join(
    fixture.root,
    'documentation',
  );
  await mkdir(
    documentation,
    { recursive: true, },
  );
  await writeFile(
    join(
      documentation,
      fault.documentationFile ?? 'README.md',
    ),
    '# rules\n',
  );
  await fixture.run({
    command: ['jar', '--create', '--file', join(release, `${STEM}-javadoc.jar`,), '-C', documentation, '.',],
    env: {},
  },);
  const texts: Readonly<Record<string, string>> = {
    [`${STEM}.jar`]: 'stand-in jar',
    [`${STEM}-sources.jar`]: 'stand-in sources',
    [`${STEM}.module`]: '{}',
    [`${STEM}.pom`]: fault.pom ?? POM,
  };
  await Promise.all(Object.entries(texts,)
    .map(async ([name, text,],) => {
      await writeFile(
        join(
          release,
          name,
        ),
        text,
      );
    },),);
  for (const name of [...Object.keys(texts,), `${STEM}-javadoc.jar`,]) {
    const path = join(
      release,
      name,
    );
    // oxlint-disable-next-line eslint/no-await-in-loop -- one artifact's signature and checksums after another's.
    const bytes = await readFile(path,);
    // oxlint-disable-next-line eslint/no-await-in-loop -- as above.
    await Promise.all([
      writeFile(
        `${path}.asc`,
        'stand-in signature',
      ),
      ...ALGORITHMS.map(async (algorithm,) => {
        await writeFile(
          `${path}.${algorithm}`,
          createHash(algorithm,)
            .update(bytes,)
            .digest('hex',),
        );
      },),
    ],);
  }
  if (fault.removedBeforeBundling !== undefined) {
    await rm(join(
      release,
      fault.removedBeforeBundling,
    ),);
  }
  if (fault.addedBeforeBundling !== undefined) {
    await writeFile(
      join(
        release,
        fault.addedBeforeBundling,
      ),
      'added',
    );
  }
  const bundle = join(
    fixture.checkout,
    bundlePathOf(VERSION,),
  );
  await mkdir(
    join(
      bundle,
      '..',
    ),
    { recursive: true, },
  );
  await fixture.run({
    command: ['jar', '--create', '--no-manifest', '--file', bundle, '-C', staging, '.',],
    env: {},
  },);
  await Promise.all(Object.entries(fault.rewrittenAfterBundling ?? {},)
    .map(async ([name, text,],) => {
      await writeFile(
        join(
          release,
          name,
        ),
        text,
      );
    },),);
  return await runStepProgram({
    fixture,
    program: 'validate-kotlin-linter-central-bundle.ts',
    env: { VERSION: fault.version ?? VERSION, },
  },);
}

await describe({
  name: 'validate-kotlin-linter-central-bundle.ts',
  // Each case starts the JDK several times, so few run at once.
  concurrency: 3,
  children: [
    it({
      name: 'passes a bundle that holds every artifact, signature and checksum',
      timeout: 120_000,
      fn: async () => {
        const run = await validate({},);
        expect(run.stderr,).toBe('',);
        expect(run.status,).toBe(0,);
        expect(run.stdout,).toContain(`Validated ${bundlePathOf(VERSION,)}`,);
      },
    },),
    ...([
      ['a signature is not in the bundle', { removedBeforeBundling: `${STEM}.jar.asc`, }, `missing artifact or signature: ${COORDINATES}/${STEM}.jar`,],
      ['an artifact is not in the bundle', { removedBeforeBundling: `${STEM}.module`, rewrittenAfterBundling: { [`${STEM}.module`]: '{}', }, }, `missing artifact or signature: ${COORDINATES}/${STEM}.module`,],
      ['a checksum file is not in the bundle', { removedBeforeBundling: `${STEM}.pom.sha1`, rewrittenAfterBundling: { [`${STEM}.pom.sha1`]: createHash('sha1',).update(POM,).digest('hex',), }, }, `Invalid or missing sha1 checksum: ${COORDINATES}/${STEM}.pom`,],
      ['a checksum does not match', { rewrittenAfterBundling: { [`${STEM}-sources.jar.sha256`]: 'not-the-checksum', }, }, `Invalid or missing sha256 checksum: ${COORDINATES}/${STEM}-sources.jar`,],
      ['the bundle holds repository metadata', { addedBeforeBundling: 'maven-metadata.xml', }, 'maven-metadata',],
      ['the bundle holds a checksum of a signature', { addedBeforeBundling: `${STEM}.jar.asc.md5`, }, 'unnecessary signature checksum files',],
      ['the documentation JAR has no README', { documentationFile: 'index.html', }, 'does not contain README.md',],
      ['the POM has no scm section', { pom: POM.replace('<scm></scm>', '',), }, 'POM is missing <scm>',],
      ['the version is empty', { version: '', }, 'VERSION is empty',],
      ['there is no bundle of that version', { version: '9.9.9', }, '',],
    ] as const).map(function refuses([reason, fault, words,],) {
      return it({
        name: `fails when ${reason}`,
        timeout: 120_000,
        fn: async () => {
          const run = await validate(fault,);
          expect(run.status,).not.toBe(0,);
          expect(run.stderr + run.stdout,).toContain(words,);
          expect(run.stdout,).not.toContain('Validated',);
        },
      },);
    },),
  ],
},);
