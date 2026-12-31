#!/usr/bin/env node
/**
 The bench's one command: draws every example in Slint and in Compose with the same font and window size,
 compares places, sizes and what a screen reader gets, and fails with one line per differing element while
 keeping both pictures and their difference beside the failure.

 @example
 ```sh
 node src/cli.ts --examples examples --output out
 ```
 */
import {
  cp,
  mkdir,
  readFile,
  readdir,
  writeFile,
} from 'node:fs/promises';
import {
  existsSync,
} from 'node:fs';
import {
  dirname,
  join,
  relative,
  resolve,
} from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  compareVariant,
  formatNumber,
} from './compare.ts';
import {
  runCompose,
  type ComposeCase,
} from './compose.ts';
import {
  decodePng,
  comparePictures,
  encodePng,
} from './png.ts';
import {
  measureSlint,
} from './slint.ts';
import {
  variantsFor,
  type Variant,
} from './variants.ts';
import type {
  CaseFile,
} from './measurement.ts';

/** Package folder containing `examples/`, `fonts/` and `renderer/`. */
const PACKAGE_ROOT = dirname(dirname(fileURLToPath(import.meta.url,),),);

/** Number of Slint viewers the bench runs at once: enough to hide startup, few enough for a small machine. */
const SLINT_CONCURRENCY = 3;

/**
 One discovered example: its case file, resolved paths and source text.
 */
type Example = {
  readonly name: string;
  readonly directory: string;
  readonly slintPath: string;
  readonly generatorSlintPath: string;
  readonly kotlinPath: string;
  readonly caseFile: CaseFile;
  readonly slintDisplayPath: string;
};

/**
 Command options.
 */
type Options = {
  readonly exampleRoots: string[];
  readonly output: string;
  readonly font: string;
  readonly offline: boolean;
  readonly generator: string;
};

/**
 Parses the command line.

 @param argv - arguments after the script name

 @returns resolved options

 @throws Error when an option is unknown or has no value

 @example
 ```ts
 parseOptions(['--examples', 'examples', '--output', 'out']);
 ```
 */
function parseOptions(argv: readonly string[],): Options {
  /** Example or fixture folder arguments in the order given. */
  const exampleRoots: string[] = [];
  let output = join(PACKAGE_ROOT, 'out',);
  let font = resolve(PACKAGE_ROOT, '../../system-monitor/app/font/roboto-flex-variable.ttf',);
  let offline = false;
  let generator = resolve(PACKAGE_ROOT, '../cli/target/release/compose-from-slint',);
  for (let index = 0; index < argv.length; index += 1) {
    const word = argv[index];
    if (word === '--examples' || word === '--fixtures') {
      const value = argv[index + 1];
      if (value === undefined) throw new Error(`${word} needs a folder`,);
      exampleRoots.push(resolve(value,),);
      index += 1;
    } else if (word === '--output') {
      const value = argv[index + 1];
      if (value === undefined) throw new Error('--output needs a folder',);
      output = resolve(value,);
      index += 1;
    } else if (word === '--font') {
      const value = argv[index + 1];
      if (value === undefined) throw new Error('--font needs a file',);
      font = resolve(value,);
      index += 1;
    } else if (word === '--generator') {
      const value = argv[index + 1];
      if (value === undefined) throw new Error('--generator needs a file',);
      generator = resolve(value,);
      index += 1;
    } else if (word === '--offline') {
      offline = true;
    } else if (word === '--help' || word === '-h') {
      console.log('usage: cli.ts [--examples DIR] [--fixtures DIR] [--output DIR] [--font FILE] [--generator FILE] [--offline]',);
      process.exit(0,);
    } else {
      throw new Error(`unknown argument: ${String(word)}`,);
    }
  }
  if (exampleRoots.length === 0) exampleRoots.push(join(PACKAGE_ROOT, 'examples',),);
  return { exampleRoots, output, font, offline, generator, };
}

/**
 Finds the exported component name in a Slint file, when no case file names it.

 @param source - the Slint source

 @returns the first exported component name, or null

 @example
 ```ts
 firstExportedComponent('export component Hello inherits Window {}'); // 'Hello'
 ```
 */
function firstExportedComponent(source: string,): string | null {
  const match = /export\s+component\s+([A-Za-z_][A-Za-z0-9_]*)/u.exec(source,);
  return match?.[1] ?? null;
}

/**
 Reads one example folder's case file and resolves its files.

 @param directory - the folder holding the example

 @param name - the example name

 @returns the example, ready to draw

 @throws Error when the case or a named file is missing

 @example
 ```ts
 await readExample('/repo/package/compose-from-slint/cli.conformance/examples/right', 'right');
 ```
 */
async function readExample(directory: string, name: string,): Promise<Example> {
  const casePath = join(directory, 'case.json',);
  const defaultSlint = join(directory, `${name}.slint`,);
  if (!existsSync(casePath) && !existsSync(defaultSlint)) {
    throw new Error(`example ${directory} has neither case.json nor ${name}.slint`,);
  }
  const caseFile = existsSync(casePath)
    ? JSON.parse(await readFile(casePath, 'utf8',),) as Partial<CaseFile>
    : {};
  const slintPath = resolve(directory, caseFile.slint ?? `${name}.slint`,);
  if (!existsSync(slintPath)) {
    throw new Error(`example ${name} names a Slint file that is not there: ${slintPath}`,);
  }
  const generatorSlintPath = caseFile.generateSlint === undefined
    ? slintPath
    : resolve(directory, caseFile.generateSlint,);
  if (!existsSync(generatorSlintPath)) {
    throw new Error(`example ${name} names a generator Slint file that is not there: ${generatorSlintPath}`,);
  }
  const kotlinPath = resolve(directory, caseFile.kotlin ?? `${name}.kt`,);
  if (!existsSync(kotlinPath)) {
    throw new Error(`example ${name} has no Compose Kotlin beside it: ${kotlinPath}`,);
  }
  const slintSource = await readFile(slintPath, 'utf8',);
  const component = caseFile.component ?? firstExportedComponent(slintSource,);
  if (component === null) {
    throw new Error(`example ${name} names no exported component and its case file names none`,);
  }
  if (caseFile.entry === undefined) {
    throw new Error(`example ${name} needs an entry in its case file, naming the Compose screen that draws it`,);
  }
  const display = relative(process.cwd(), slintPath,);
  return {
    name,
    directory,
    slintPath,
    generatorSlintPath,
    kotlinPath,
    caseFile: {
      component,
      width: caseFile.width ?? 320,
      height: caseFile.height ?? 160,
      rtl: caseFile.rtl ?? false,
      entry: caseFile.entry,
      ...(caseFile.state === undefined ? {} : { state: caseFile.state, }),
      ...(caseFile.generated === true ? { generated: true, } : {}),
      ...(caseFile.generateSlint === undefined ? {} : { generateSlint: caseFile.generateSlint, }),
      ...(caseFile.generateComponent === undefined ? {} : { generateComponent: caseFile.generateComponent, }),
    },
    slintDisplayPath: display.startsWith('..',) ? slintPath : display,
  };
}

/**
 Lists examples under one root folder: every child folder holding a case, or the root itself when it is one.

 @param root - examples directory or one `.slint` file

 @returns examples sorted by name

 @throws Error when two roots give one example the same name

 @example
 ```ts
 await discoverExamples(['/repo/package/compose-from-slint/cli.conformance/examples']);
 ```
 */
async function discoverExamples(roots: readonly string[],): Promise<Example[]> {
  /** Examples found in all roots. */
  const examples: Example[] = [];
  /** Names already taken, so a collision is told rather than overwritten. */
  const names = new Set<string>();
  for (const root of roots) {
    /** Folder names to inspect below this root. */
    const folders: { readonly directory: string; readonly name: string }[] = [];
    if (root.endsWith('.slint',)) {
      folders.push({ directory: dirname(root,), name: root.split('/').at(-1,)?.replace(/\.slint$/u, '',) ?? 'example', },);
    } else if (existsSync(join(root, 'case.json',)) || existsSync(join(root, `${root.split('/').at(-1,) ?? ''}.slint`,))) {
      folders.push({ directory: root, name: root.split('/').at(-1,) ?? 'example', },);
    } else {
      const entries = await readdir(root, { withFileTypes: true, },);
      for (const entry of entries) {
        if (entry.isDirectory()) {
          folders.push({ directory: join(root, entry.name,), name: entry.name, },);
        }
      }
    }
    folders.sort(function byName(a, b,) {
      return a.name.localeCompare(b.name,);
    },);
    for (const folder of folders) {
      const hasCase = existsSync(join(folder.directory, 'case.json',),)
        || existsSync(join(folder.directory, `${folder.name}.slint`,),);
      if (!hasCase) continue;
      if (names.has(folder.name,)) {
        throw new Error(`two examples are named ${folder.name}; give one folder another name`,);
      }
      names.add(folder.name,);
      examples.push(await readExample(folder.directory, folder.name,),);
    }
  }
  return examples;
}

/**
 Runs one async step over items with a bounded number in flight.

 @param items - the items

 @param limit - most at once

 @param step - what to run per item

 @returns results in item order

 @example
 ```ts
 await mapWithConcurrency(variants, 3, draw);
 ```
 */
async function mapWithConcurrency<T, R>(
  items: readonly T[],
  limit: number,
  step: (item: T,) => Promise<R>,
): Promise<R[]> {
  /** Results indexed like the input. */
  const results: R[] = Array.from({ length: items.length, },);
  let next = 0;
  /** One worker that takes items until none are left. */
  const worker = async function work(): Promise<void> {
    while (next < items.length) {
      const index = next;
      next += 1;
      const item = items[index] as T;
      results[index] = await step(item,);
    }
  };
  await Promise.all(Array.from({ length: Math.min(limit, items.length,), }, () => worker(),),);
  return results;
}

/**
 Runs the whole bench.

 @param options - parsed options

 @returns process exit status: 0 when every variant passed, 1 otherwise

 @example
 ```ts
 await main(parseOptions(process.argv.slice(2)));
 ```
 */
async function main(options: Options,): Promise<number> {
  const examples = await discoverExamples(options.exampleRoots,);
  if (examples.length === 0) {
    throw new Error(`no examples found under ${options.exampleRoots.join(', ',)}`,);
  }
  await mkdir(options.output, { recursive: true, },);
  /** Every variant of every example, in example order. */
  const planned: { readonly example: Example; readonly variant: Variant }[] = [];
  for (const example of examples) {
    for (const variant of variantsFor({ asksRightToLeft: example.caseFile.rtl ?? false, },)) {
      planned.push({ example, variant, },);
    }
  }
  /** Cases the Compose renderer is asked to draw. */
  const composeCases: ComposeCase[] = planned.map(function toCompose({ example, variant, },) {
    return {
      example: example.name,
      variant,
      entry: example.caseFile.entry,
      width: example.caseFile.width,
      height: example.caseFile.height,
      kotlinFile: example.kotlinPath,
      ...(example.caseFile.generated === true ? {
        generated: {
          slintFile: example.generatorSlintPath,
          component: example.caseFile.generateComponent ?? example.caseFile.component,
          packageName: example.caseFile.entry.slice(0, example.caseFile.entry.lastIndexOf('.',),),
        },
      } : {}),
      ...(example.caseFile.state === undefined ? {} : { state: example.caseFile.state, }),
    };
  },);
  const compose = await runCompose({ cases: composeCases, workDir: options.output, offline: options.offline, fontPath: options.font, generator: options.generator, },);
  /** All comparison records, for the JSON report. */
  const comparisons = [];
  /** Number of variants that passed. */
  let passedVariants = 0;
  /** Number of variants with at least one failure line. */
  let failedVariants = 0;
  for (const example of examples) {
    const examplePlanned = planned.filter(function sameExample(entry,) {
      return entry.example.name === example.name;
    },);
    const variants = examplePlanned.map(function variantOf(entry,) {
      return entry.variant;
    },);
    const slintStarted = performance.now();
    const slintResults = await mapWithConcurrency(variants, SLINT_CONCURRENCY, async function drawSlint(variant,) {
      const picturePath = join(options.output, 'slint', example.name, `${variant.name}.png`,);
      await mkdir(dirname(picturePath,), { recursive: true, },);
      return await measureSlint({
        example: example.name,
        slintFile: example.slintPath,
        component: example.caseFile.component,
        width: example.caseFile.width,
        height: example.caseFile.height,
        variant,
        workDir: options.output,
        picturePath,
        ...(example.caseFile.state === undefined ? {} : { state: example.caseFile.state, }),
      },);
    },);
    const slintMs = performance.now() - slintStarted;
    const compareStarted = performance.now();
    let composeMs = 0;
    for (let index = 0; index < variants.length; index += 1) {
      const variant = variants[index] as Variant;
      const slint = slintResults[index];
      if (slint === undefined) throw new Error(`Slint gave no answer for ${example.name} ${variant.name}`,);
      const composeResult = compose.results.get(`${example.name}/${variant.name}`,);
      if (composeResult === undefined) {
        throw new Error(`Compose gave no answer for ${example.name} ${variant.name}`,);
      }
      composeMs += composeResult.measurement.elapsedMs;
      const comparison = compareVariant({
        slint,
        compose: composeResult.measurement,
        slintFile: example.slintDisplayPath,
      },);
      const slintPicturePath = join(options.output, 'slint', example.name, `${variant.name}.png`,);
      const failures = [...comparison.failures,];
      const slintPng = await readFile(slintPicturePath,);
      const composePng = await readFile(composeResult.picturePath,);
      const slintPicture = decodePng(slintPng,);
      const composePicture = decodePng(composePng,);
      if (slintPicture.width !== composePicture.width || slintPicture.height !== composePicture.height) {
        failures.push(
          `FAIL ${example.slintDisplayPath} element=window variant=${variant.name}: Slint picture is ${String(slintPicture.width)}x${String(slintPicture.height)}; Compose picture is ${String(composePicture.width)}x${String(composePicture.height)}; picture sizes differ`,
        );
      }
      if (failures.length === 0) {
        passedVariants += 1;
        console.log(`PASS ${example.name} ${variant.name}`,);
      } else {
        failedVariants += 1;
        for (const line of failures) console.log(line,);
        const failureDir = join(options.output, 'failures', example.name, variant.name,);
        await mkdir(failureDir, { recursive: true, },);
        await cp(slintPicturePath, join(failureDir, 'slint.png',),);
        await cp(composeResult.picturePath, join(failureDir, 'compose.png',),);
        if (slintPicture.width === composePicture.width && slintPicture.height === composePicture.height) {
          const difference = comparePictures({ slint: slintPicture, compose: composePicture, channelTolerance: 24, },);
          await writeFile(join(failureDir, 'diff.png',), encodePng(difference.picture,),);
        } else {
          await writeFile(join(failureDir, 'diff.png',), slintPng,);
        }
      }
      comparisons.push({ ...comparison, failures, passed: failures.length === 0, },);
    }
    const compareMs = performance.now() - compareStarted;
    console.log(
      `TIME ${example.name} slint=${String(Math.round(slintMs,))}ms compose=${String(Math.round(composeMs,))}ms compare=${String(Math.round(compareMs,))}ms`,
    );
  }
  console.log(`TIME gradle ${String(Math.round(compose.gradleMs,))}ms for ${String(examples.length)} examples`,);
  await writeFile(
    join(options.output, 'report.json',),
    JSON.stringify({
      gradleMs: compose.gradleMs,
      examples: examples.map(function timingOf(example,) {
        return example.name;
      },),
      variants: comparisons,
    }, null, 2,),
    'utf8',
  );
  console.log(`SUMMARY ${String(passedVariants)} passed, ${String(failedVariants)} failed`,);
  return failedVariants === 0 ? 0 : 1;
}

if (import.meta.main) {
  try {
    process.exitCode = await main(parseOptions(process.argv.slice(2,),),);
  } catch (error) {
    console.error(error instanceof Error ? error.message : String(error,),);
    process.exitCode = 1;
  }
}

export { main, parseOptions, discoverExamples, formatNumber, };
