/**
 One batch of Compose cases: writes the case list, runs the Robolectric test that draws them, and reads one
 case's measurement back. The caller runs a fresh batch after a case that threw while composing.
 */

import {
  spawn,
} from 'node:child_process';
import {
  once,
} from 'node:events';
import {
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import {
  elementFromJson,
  type RawElement,
} from './compose_json.ts';
import type {
  ComposeCase,
  ComposeResult,
} from './compose.ts';

/**
 Package folder holding `renderer/`.
 */
const PACKAGE_ROOT = join(
  import.meta.dirname,
  '..',
);

/**
 Characters of Gradle output kept in a failure message.
 */
const GRADLE_OUTPUT_TAIL_LENGTH = 4_000;

/**
 Picks the output folder name of one case from its example and variant.

 @param example - example name

 @param variant - variant name

 @returns the folder name under `compose/`

 @example
 ```ts
 composeOutputName('right', 'text-100-light-ltr'); // 'right/text-100-light-ltr'
 ```
 */
export function composeOutputName({
  example,
  variant,
}: {
  readonly example: string;
  readonly variant: string;
},): string {
  return `${example}/${variant}`;
}

/**
 Writes one batch's case list and runs the Robolectric test that draws it.

 @param cases - cases this batch draws

 @param workDir - bench work folder holding the case list and outputs

 @param kotlinDir - Compose module source folder

 @param offline - whether Gradle must use only cached dependencies

 @param fontPath - Roboto Flex file both sides draw with

 @returns this Gradle run's wall time in milliseconds

 @throws Error when Gradle fails

 @example
 ```ts
 await drawComposeBatch({ cases, workDir, kotlinDir, offline: true, fontPath });
 ```
 */
export async function drawComposeBatch({
  cases,
  workDir,
  kotlinDir,
  offline,
  fontPath,
}: {
  readonly cases: readonly ComposeCase[];
  readonly workDir: string;
  readonly kotlinDir: string;
  readonly offline: boolean;
  readonly fontPath: string;
},): Promise<number> {
  /**
   Case list handed to the Robolectric test.
   */
  const casesJson = cases.map(function toJson(benchCase,) {
    return {
      id: composeOutputName({
        example: benchCase.example,
        variant: benchCase.variant
          .name,
      },),
      example: benchCase.example,
      variant: benchCase.variant
        .name,
      entry: benchCase.entry,
      textScale: benchCase.variant
        .textScale,
      dark: benchCase.variant
        .dark,
      rtl: benchCase.variant
        .rtl,
      width: benchCase.width,
      height: benchCase.height,
      font: fontPath,
      ...(benchCase.state === undefined ? {} : {
        stateKind: benchCase.state
          .kind,
        stateElement: benchCase.state
          .element,
      }),
    };
  },);
  await writeFile(
    join(
      workDir,
      'cases.json',
    ),
    JSON.stringify(casesJson,),
    'utf8',
  );
  /**
   Arguments to the Android app's Gradle wrapper for this batch.
   */
  const args = [
    ':app:testDebugUnitTest',
    '--tests',
    'dev.monochromatic.conformance.ComposeBenchTest',
    '--no-daemon',
    '--console=plain',
    `-PconformanceWorkDir=${workDir}`,
    `-PconformanceKotlinDir=${kotlinDir}`,
    ...(offline ? ['--offline',] : []),
  ];
  /**
   When the Gradle build started.
   */
  const startedAt = performance.now();
  // The Android app's wrapper jar is one of the repository's three allowed Java archives; its wrapper starts Gradle
  // with this folder as the project, so the bench keeps no fourth jar.
  /**
   The Gradle process drawing this batch.
   */
  const gradle = spawn(
    join(
      PACKAGE_ROOT,
      '..',
      '..',
      'music-player',
      'android-app',
      'gradlew',
    ),
    args,
    {
      cwd: join(
        PACKAGE_ROOT,
        'renderer',
      ),
      env: process.env,
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
    },
  );
  /**
   Collected Gradle output for error messages.
   */
  const output = { text: '', };
  /**
   Collects one stdout chunk of Gradle's output.

   @param chunk - one stdout chunk
   */
  function collectStdout(chunk: Buffer,): void {
    output.text += chunk.toString();
  }
  /**
   Collects one stderr chunk of Gradle's output.

   @param chunk - one stderr chunk
   */
  function collectStderr(chunk: Buffer,): void {
    output.text += chunk.toString();
  }
  gradle.stdout
    .on(
    'data',
    collectStdout,
    );
  gradle.stderr
    .on(
    'data',
    collectStderr,
    );
  /**
   Arguments of Node's ChildProcess close event.
   */
  const closed = await once(
    gradle,
    'close',
  );
  /* oxlint-disable typescript/no-unsafe-type-assertion, no-restricted-syntax/no-nullish-union -- Node's ChildProcess close event reports a null code when the process ended on a signal; once() returns any[]. */
  /**
   Exit status of the Gradle process, null when it ended on a signal.
   */
  const code = closed[0] as number | null;
  /* oxlint-enable typescript/no-unsafe-type-assertion, no-restricted-syntax/no-nullish-union */
  /**
   How long Gradle took.
   */
  const elapsedMs = performance.now() - startedAt;
  if (code !== 0) {
    throw new Error(`Gradle Compose renderer failed with status ${String(code)}:\n${output.text
      .slice(-GRADLE_OUTPUT_TAIL_LENGTH,)}`,);
  }
  return elapsedMs;
}

/**
 Reads one case's Compose measurement and picture path from the files the Robolectric test wrote.

 @param benchCase - case that was drawn

 @param workDir - bench work folder holding Compose's outputs

 @returns Compose's measurement, picture path and any draw error

 @example
 ```ts
 await readComposeResult({ benchCase, workDir });
 ```
 */
export async function readComposeResult({
  benchCase,
  workDir,
}: {
  readonly benchCase: ComposeCase;
  readonly workDir: string;
},): Promise<ComposeResult> {
  /**
   Output folder Compose wrote for this case.
   */
  const folder = join(
    workDir,
    'compose',
    composeOutputName({
      example: benchCase.example,
      variant: benchCase.variant
        .name,
    },),
  );
  /* oxlint-disable typescript/no-unsafe-type-assertion -- JSON.parse returns any; compose.json is written by the bench's own Kotlin test. */
  /**
   Compose's written measurement.
   */
  const raw = JSON.parse(await readFile(
    join(
      folder,
      'compose.json',
    ),
    'utf8',
  ),) as {
    readonly example: string;
    readonly variant: string;
    readonly width: number;
    readonly height: number;
    readonly elapsedMs: number;
    readonly elements: readonly RawElement[];
    readonly error?: string;
  };
  /* oxlint-enable typescript/no-unsafe-type-assertion */
  return {
    measurement: {
      example: raw.example,
      variant: raw.variant,
      width: raw.width,
      height: raw.height,
      elements: raw.elements
        .map(function fromRaw(element,) {
          return elementFromJson(element,);
        },),
      elapsedMs: raw.elapsedMs,
    },
    picturePath: join(
      folder,
      'compose.png',
    ),
    ...(((typeof raw.error) === 'string') ? { error: raw.error, } : {}),
  };
}
