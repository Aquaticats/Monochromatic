/**
 The Compose side of the bench: one Gradle build and one Robolectric test draw every requested case, write
 every picture and every element measurement, and the command reads them back. Gradle runs once for all cases,
 however many examples the corpus holds.
 */

import {
  spawn,
} from 'node:child_process';
import {
  cp,
  mkdir,
  readFile,
  readdir,
  writeFile,
} from 'node:fs/promises';
import { once, } from 'node:events';
import {
  basename,
  dirname,
  join,
} from 'node:path';
import { fileURLToPath, } from 'node:url';

import type {
  ElementMeasurement,
  SideMeasurement,
} from './measurement.ts';
import type {
  Variant,
} from './variants.ts';

/** Package folder holding `renderer/` and the examples. */
const PACKAGE_ROOT = dirname(dirname(fileURLToPath(import.meta.url,),),);

/** One case requested from the Compose renderer. */
export type ComposeCase = {
  /** Example folder name. */
  readonly example: string;
  /** Variant to draw. */
  readonly variant: Variant;
  /** Registry entry name that draws this example. */
  readonly entry: string;
  /** Width of the window in logical pixels. */
  readonly width: number;
  /** Height of the window in logical pixels. */
  readonly height: number;
  /** Compose file holding this example's screen. */
  readonly kotlinFile: string;
  /** Generator input when the example's Compose window is generated rather than hand-written. */
  readonly generated?: {
    readonly slintFile: string;
    readonly component: string;
    readonly packageName: string;
  };
  /** State the example asks for, if any. */
  readonly state?: { readonly kind: 'pressed' | 'hovered' | 'focused'; readonly element: string };
};

/**
 What one Compose drawing left: its measurement and its picture's path.
 */
export type ComposeResult = {
  /** The element measurement in logical pixels. */
  readonly measurement: SideMeasurement;
  /** Where the picture was written. */
  readonly picturePath: string;
};

/**
 Picks the Kotlin property name of one case's output folder from its example and variant.

 @param example - example name

 @param variant - variant name

 @returns the folder name under `compose/`

 @example
 ```ts
 composeOutputName('right', 'text-100-light-ltr'); // 'right/text-100-light-ltr'
 ```
 */
function composeOutputName(example: string, variant: string,): string {
  return `${example}/${variant}`;
}

/**
 Runs the compose-from-slint generator for one generated example and checks it succeeded.

 @param input - generator path, Slint file, component, Kotlin package and output folder

 @throws Error when the generator refuses the file or cannot start

 @example
 ```ts
 await runGenerator({ generator: 'compose-from-slint', slintFile, component: 'OpenPill', packageName: 'examples.open_pill', output });
 ```
 */
async function runGenerator({
  generator,
  slintFile,
  component,
  packageName,
  output,
}: {
  readonly generator: string;
  readonly slintFile: string;
  readonly component: string;
  readonly packageName: string;
  readonly output: string;
},): Promise<void> {
  const child = spawn(generator, [
    '--slint-file', slintFile,
    '--component', component,
    '--kotlin-package', packageName,
    '--output-folder', output,
  ], {
    stdio: ['ignore', 'pipe', 'pipe',],
  },);
  let outputText = '';
  child.stdout.on('data', (chunk: Buffer,) => {
    outputText += chunk.toString();
  },);
  child.stderr.on('data', (chunk: Buffer,) => {
    outputText += chunk.toString();
  },);
  const [code,] = await once(child, 'close',) as [number | null];
  if (code !== 0) {
    throw new Error(`compose-from-slint refused ${slintFile} with status ${String(code)}:\n${outputText.slice(-4000,)}`,);
  }
}

/**
 Copies every generated `.kt` file below one folder to another, keeping subfolders.

 @param from - generated output folder

 @param to - destination under the Kotlin source folder

 @example
 ```ts
 await copyKotlinSources(output, join(kotlinDir, 'generated', '0'));
 ```
 */
async function copyKotlinSources(from: string, to: string,): Promise<void> {
  await mkdir(to, { recursive: true, },);
  const entries = await readdir(from, { withFileTypes: true, },);
  for (const entry of entries) {
    const source = join(from, entry.name,);
    const target = join(to, entry.name,);
    if (entry.isDirectory()) {
      await copyKotlinSources(source, target,);
    } else if (entry.name.endsWith('.kt',)) {
      await cp(source, target,);
    }
  }
}

/**
 Runs one Gradle build and one Robolectric test that draws every case.

 @param input - cases, work directory and whether Gradle must use only cached dependencies

 @returns results keyed by `${example}/${variant}`, and the Gradle wall time

 @throws Error when Gradle fails

 @example
 ```ts
 await runCompose({ cases, workDir, offline: true });
 ```
 */
export async function runCompose({
  cases,
  workDir,
  offline,
  fontPath,
  generator,
}: {
  readonly cases: readonly ComposeCase[];
  readonly workDir: string;
  readonly offline: boolean;
  readonly fontPath: string;
  readonly generator: string;
},): Promise<{ readonly results: Map<string, ComposeResult>; readonly gradleMs: number }> {
  const kotlinDir = join(workDir, 'kotlin',);
  await mkdir(kotlinDir, { recursive: true, },);
  /** Kotlin files copied once per example. */
  const copied = new Set<string>();
  /** Registry entries already named, so one branch per entry. */
  const entries = new Set<string>();
  /** Generated source folders already produced, keyed by generator inputs. */
  const generated = new Map<string, string>();
  for (const benchCase of cases) {
    entries.add(benchCase.entry,);
    if (benchCase.generated !== undefined) {
      const request = benchCase.generated;
      const key = `${request.slintFile}|${request.component}|${request.packageName}`;
      if (!generated.has(key,)) {
        const output = join(workDir, 'generated', String(generated.size),);
        await mkdir(output, { recursive: true, },);
        await runGenerator({
          generator,
          slintFile: request.slintFile,
          component: request.component,
          packageName: request.packageName,
          output,
        },);
        const copyInto = join(kotlinDir, 'generated', String(generated.size),);
        await copyKotlinSources(output, copyInto,);
        generated.set(key, copyInto,);
      }
    }
    if (copied.has(benchCase.example,)) continue;
    copied.add(benchCase.example,);
    await cp(benchCase.kotlinFile, join(kotlinDir, `${benchCase.example}.kt`,),);
  }
  /** Generated registry: one branch calling each example's fully named Compose function. */
  const branches = [...entries,].map(function branchOf(entry,) {
    return `        "${entry}" -> ${entry}(dark, rtl, textScale)`;
  },).join('\n',);
  await writeFile(
    join(kotlinDir, 'GeneratedExamples.kt',),
    `// Generated by compose-from-slint conformance: calls each example's Compose screen.\npackage dev.monochromatic.conformance\n\nimport androidx.compose.runtime.Composable\n\n@Composable\nfun drawExample(entry: String, dark: Boolean, rtl: Boolean, textScale: Float) {\n    when (entry) {\n${branches}\n        else -> error("no Compose example is registered for \$entry")\n    }\n}\n`,
    'utf8',
  );
  const casesJson = cases.map(function toJson(benchCase,) {
    return {
      id: composeOutputName(benchCase.example, benchCase.variant.name,),
      example: benchCase.example,
      variant: benchCase.variant.name,
      entry: benchCase.entry,
      textScale: benchCase.variant.textScale,
      dark: benchCase.variant.dark,
      rtl: benchCase.variant.rtl,
      width: benchCase.width,
      height: benchCase.height,
      font: fontPath,
      ...(benchCase.state === undefined ? {} : {
        stateKind: benchCase.state.kind,
        stateElement: benchCase.state.element,
      }),
    };
  },);
  await writeFile(join(workDir, 'cases.json',), JSON.stringify(casesJson,), 'utf8',);
  const renderer = join(PACKAGE_ROOT, 'renderer',);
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
  const startedAt = performance.now();
  // The Android app's wrapper jar is one of the repository's three allowed Java archives; its wrapper starts Gradle
  // with this folder as the project, so the bench keeps no fourth jar.
  const gradlew = join(PACKAGE_ROOT, '..', '..', 'music-player', 'android-app', 'gradlew',);
  const gradle = spawn(gradlew, args, {
    cwd: renderer,
    env: process.env,
    stdio: ['ignore', 'pipe', 'pipe',],
  },);
  let output = '';
  gradle.stdout.on('data', (chunk: Buffer,) => {
    output += chunk.toString();
  },);
  gradle.stderr.on('data', (chunk: Buffer,) => {
    output += chunk.toString();
  },);
  const [code,] = await once(gradle, 'close',) as [number | null];
  const gradleMs = performance.now() - startedAt;
  if (code !== 0) {
    throw new Error(`Gradle Compose renderer failed with status ${String(code)}:\n${output.slice(-4000,)}`,);
  }
  /** Results keyed by example and variant, ready for comparison. */
  const results = new Map<string, ComposeResult>();
  for (const benchCase of cases) {
    const folder = join(workDir, 'compose', composeOutputName(benchCase.example, benchCase.variant.name,),);
    const raw = JSON.parse(await readFile(join(folder, 'compose.json',), 'utf8',),) as {
      readonly example: string;
      readonly variant: string;
      readonly width: number;
      readonly height: number;
      readonly elapsedMs: number;
      readonly elements: readonly ElementMeasurement[];
    };
    results.set(composeOutputName(benchCase.example, benchCase.variant.name,), {
      measurement: {
        example: raw.example,
        variant: raw.variant,
        width: raw.width,
        height: raw.height,
        elements: raw.elements,
        elapsedMs: raw.elapsedMs,
      },
      picturePath: join(folder, 'compose.png',),
    },);
  }
  return { results, gradleMs, };
}

/**
 The basename without its extension, for a default case name.

 @param path - a file path

 @returns the file stem

 @example
 ```ts
 fileStem('/a/right.slint'); // 'right'
 ```
 */
export function fileStem(path: string,): string {
  return basename(path,).replace(/\.[^.]+$/u, '',);
}
