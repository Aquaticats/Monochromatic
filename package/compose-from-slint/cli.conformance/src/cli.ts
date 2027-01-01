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
  mkdir,
  writeFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import {
  runCompose,
  type ComposeCase,
} from './compose.ts';
import {
  packageNameForEntry,
} from './generated_kotlin_sources.ts';
import {
  drawAndCompareExample,
  type ExampleComparison,
} from './draw_and_compare.ts';
import {
  discoverExamples,
  type Example,
} from './examples.ts';
import {
  parseOptions,
  type Options,
} from './options.ts';
import {
  variantsFor,
  type Variant,
} from './variants.ts';

export {
  discoverExamples,
} from './examples.ts';
export {
  formatNumber,
} from './compare.ts';
export {
  parseOptions,
} from './options.ts';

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
  if (options.help) return 0;
  /**
   Examples found under the requested roots.
   */
  const examples = await discoverExamples(options.exampleRoots,);
  if (examples.length === 0) {
    throw new Error(`no examples found under ${options.exampleRoots
      .join(', ',)}`,);
  }
  await mkdir(
    options.output,
    { recursive: true, },
  );
  /**
   Every variant of every example, in example order.
   */
  const planned: {
    readonly example: Example;
    readonly variant: Variant
  }[] = [];
  for (const example of examples) {
    for (const variant of variantsFor({
      asksRightToLeft: example.caseFile
        .rtl
        ?? false,
      ...(example.caseFile
        .variants
        === undefined ? {} : { askedNames: example.caseFile
          .variants, }),
    },)) {
      planned.push({
        example,
        variant,
      },);
    }
  }
  /**
   Cases the Compose renderer is asked to draw.
   */
  const composeCases: ComposeCase[] = planned.map(function toCompose({
    example,
    variant,
  },) {
    return {
      example: example.name,
      variant,
      entry: example.caseFile
        .entry,
      width: example.caseFile
        .width,
      height: example.caseFile
        .height,
      kotlinFile: example.kotlinPath,
      ...(example.caseFile
        .generated
        === true ? {
          generated: {
            slintFile: example.generatorSlintPath,
            component: example.caseFile
              .generateComponent
              ?? example.caseFile
                .component,
            packageName: packageNameForEntry({
              entry: example.caseFile
                .entry,
            },),
          },
        } : {}),
      ...(example.caseFile
        .state
        === undefined ? {} : { state: example.caseFile
          .state, }),
    };
  },);
  /**
   Compose's measurements of every case and its Gradle time.
   */
  const compose = await runCompose({
    cases: composeCases,
    workDir: options.output,
    offline: options.offline,
    fontPath: options.font,
    generator: options.generator,
  },);
  /**
   All comparison records, for the JSON report.
   */
  const comparisons: ExampleComparison[] = [];
  /**
   Counts of passed and failed variants.
   */
  const counts = {
    passed: 0,
    failed: 0,
  };
  /* oxlint-disable eslint/no-await-in-loop -- examples are drawn in order so TIME lines follow example order. */
  for (const example of examples) {
    /**
     Variants planned for this example.
     */
    const variants = planned
      .filter(function sameExample(entry,) {
        return entry.example
          .name
          === example.name;
      },)
      .map(function variantOf(entry,) {
        return entry.variant;
      },);
    /**
     Drawings, comparison and timings of this example.
     */
    const result = await drawAndCompareExample({
      example,
      options,
      variants,
      compose,
    },);
    for (const comparison of result.comparisons) {
      comparisons.push(comparison,);
      if (comparison.passed) {
        counts.passed += 1;
      } else {
        counts.failed += 1;
      }
    }
    console.log(
      `TIME ${example.name} slint=${String(Math.round(result.slintMs,))}ms compose=${String(Math.round(result.composeMs,))}ms compare=${String(Math.round(result.compareMs,))}ms`,
    );
  }
  /* oxlint-enable eslint/no-await-in-loop */
  console.log(`TIME gradle ${String(Math.round(compose.gradleMs,))}ms for ${String(examples.length)} examples`,);
  await writeFile(
    join(
      options.output,
      'report.json',
    ),
    JSON.stringify(
      {
        gradleMs: compose.gradleMs,
        examples: examples.map(function timingOf(example,) {
          return example.name;
        },),
        variants: comparisons,
      },
      null,
      2,
    ),
    'utf8',
  );
  console.log(`SUMMARY ${String(counts.passed)} passed, ${String(counts.failed)} failed`,);
  return counts.failed === 0 ? 0 : 1;
}

if (import.meta.main) {
  try {
    process.exitCode = await main(
      parseOptions(process.argv
        .slice(2,),),
    );
  } catch (error) {
    console.error(String(error,),);
    process.exitCode = 1;
  }
}

export { main, };
