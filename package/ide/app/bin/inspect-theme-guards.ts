#!/usr/bin/env node
/* oxlint-disable eslint/no-await-in-loop -- Each case changes one shared fixture or records into one results list in order, so the cases run one after another. */
// Observe the committed live color-scheme and accent regressions failing after guard removal in a disposable package copy.
import { spawnProcess } from './async-child-process.ts';
import {
  cp,
  mkdir,
  mkdtemp,
  readFile,
  realpath,
  stat,
  writeFile
} from 'node:fs/promises';
import { homedir } from 'node:os';
import {
  join,
  relative,
  sep
} from 'node:path';
import { containerBounds } from './container-bounds.ts';
import { gpuArguments } from './gpu-arguments.ts';
import { ranOneTest } from './nextest-run-summary.ts';

/**
 The PRIVATE_GROUP_OTHER_BITS value used by this script.
 */
const PRIVATE_GROUP_OTHER_BITS = 0o077;
/**
 The BYTES_PER_KIBIBYTE value used by this script.
 */
const BYTES_PER_KIBIBYTE = 1_024;

/**
 The bound of every container this script starts: the shared computed share of the host, or the caller's IDE_CONTAINER_* values.
 */
const containerLimits = containerBounds();

/**
 The private root value.
 */
const privateRoot = join(
  homedir(),
  'temp',
  'agent'
);
if (((await stat(privateRoot))
  .mode
  & PRIVATE_GROUP_OTHER_BITS) !== 0) throw new Error(`Guard scratch root must exclude group and other permissions: ${  privateRoot}`);
if (!process.env
  .usage_cache) throw new Error('Provide the disposable Cargo target-cache directory');
/**
 The cache value.
 */
const cache = (await realpath(process.env
  .usage_cache));
if ((!cache.startsWith((await realpath(privateRoot)) + sep)) || (!(await stat(cache))
  .isDirectory())) throw new Error(`Target cache must be a disposable directory below ${  privateRoot}`);
/**
 A private Cargo home copy keeps disposable builds off the shared volume's package-cache lock.
 */
let cargoHome = 'ide-cargo';
if (process.env
  .usage_cargo) {
  cargoHome = (await realpath(process.env
    .usage_cargo));
  if ((!cargoHome.startsWith((await realpath(privateRoot)) + sep)) || (!(await stat(cargoHome))
    .isDirectory())) throw new Error(`Cargo home copy must be a disposable directory below ${  privateRoot}`);
}
/**
 The artifact value.
 */
const artifact = (await mkdtemp(join(
  privateRoot,
  'ide-theme-guard-'
)));
/**
 The source value.
 */
const source = join(
  artifact,
  'package'
);
/**
 The origin value.
 */
const origin = process.cwd();
(await cp(
  origin,
  source,
  {
    recursive: true,
    filter: function filterPath(path) { return ![
      'target',
      '.git',
      'node_modules'
    ].includes(relative(
      origin,
      path
    )
      .split(sep)[0]
      ?? ''); }
  }
));
(await mkdir(
  join(
    source,
    'target'
  ),
  { recursive: true }
));
console.log(`THEME_GUARD_ARTIFACT=${  artifact}`);

/**
 The scheme value.
 */
const scheme = 'live_color_scheme_repaints_source_overlays_tree_find_bar_and_divider';
/**
 The accent value.
 */
const accent = 'accent_color_change_keeps_the_source_image_current';
/**
 The rows value.
 */
const rows = 'selected_rows_use_the_ink_chosen_from_the_fill_with_measured_contrast';
/**
 The stale value.
 */
const stale = 'the live source image differs from a cold render';

/**
 A guard: the edit that removes it and the test that must then fail.
 */
type Guard = {
  readonly name: string;
  readonly file: string;
  readonly before: string;
  readonly after: string;
  readonly test: string;
  readonly failure: string;
};

/**
 What a run needs of a guard; the baseline and restored runs of a test have no edit and no expected failure.
 */
type RunItem = {
  readonly name: string;
  readonly test: string;
  readonly failure?: string;
};

/**
 A container run recorded in `results.json` and echoed as one JSON line.
 */
type RunResult = {
  readonly name: string;
  readonly phase: string;
  readonly test: string;
  readonly status: number | null;
  readonly accepted: boolean;
};

/**
 The cases value.
 */
const cases: Guard[] = [
  // The markup notices a scheme flip; without it nothing asks native code to repaint the source image.
  {
    name: 'scheme-change-handler',
    file: 'ui/app.slint',
    before: '    changed dark-scheme => { root.theme-changed(); }\n',
    after: '',
    test: scheme,
    failure: stale
  },
  // Native code repaints when told; a handler that does nothing leaves the old pixels in place.
  {
    name: 'theme-repaint',
    file: 'src/native/render.rs',
    before: '            render(&active, &theme_state);\n',
    after: '',
    test: scheme,
    failure: stale
  },
  // Syntax ink variants follow the scheme only through this raster input.
  {
    name: 'syntax-scheme-input',
    file: 'src/native/render.rs',
    before: 'dark: window.get_dark_scheme(),',
    after: 'dark: true,',
    test: scheme,
    failure: 'light: keyword ink for this scheme is missing'
  },
  // Selected-text ink is chosen from the drawn fill; the palette's own ink is black in the dark scheme.
  {
    name: 'selected-ink-from-fill',
    file: 'src/native/render.rs',
    before: 'selected: legible_ink(\n            rgba(window.get_selection_fill().color()),\n            rgba(window.get_selected_foreground().color()),\n        ),',
    after: 'selected: rgba(window.get_selected_foreground().color()),',
    test: scheme,
    failure: 'dark: selected glyphs are not painted with the ink chosen from the selection fill'
  },
  // An ink that depends on the accent-tinted fill itself goes stale, because only a scheme flip repaints.
  // Selected rows take the same chosen ink; the palette's own, their fallback, is black in the dark scheme.
  {
    name: 'row-ink-from-fill',
    file: 'src/native/render.rs',
    before: '    window.set_selected_row_ink(brush(colors.selected));\n',
    after: '',
    test: rows,
    failure: 'selected row text is not drawn in the ink chosen from the selection fill'
  },
  // The hover and focus tint of a selected row moves its fill away from the ink, never toward it.
  {
    name: 'row-tint-away-from-ink',
    file: 'src/native/render.rs',
    before: 'let tint = if luminance(colors.selected) > 0.5 {',
    after: 'let tint = if luminance(colors.selected) < 0.5 {',
    test: rows,
    failure: 'tint lowered the contrast of the selected row'
  },
  {
    name: 'accent-dependent-ink',
    file: 'src/native/render.rs',
    before: 'selected: legible_ink(\n            rgba(window.get_selection_fill().color()),\n            rgba(window.get_selected_foreground().color()),\n        ),',
    after: 'selected: rgba(window.get_selection_fill().color()),',
    test: accent,
    failure: stale
  },
];
/**
 An optional comma-separated list reruns only the named guards, for example after adding one.
 */
const only = process.env
  .usage_only ? new Set(process.env
    .usage_only
    .split(',')) : undefined;
/**
 The selected value.
 */
const selected = only ? cases.filter(function filterItem(item) {
  return only.has(item.name); 
}) : cases;
if (only && (selected.length !== only.size)) throw new Error(`Unknown guard name in: ${  process.env
  .usage_only}`);
/**
 The results value.
 */
const results: RunResult[] = [];

/**
 Runs one guard test in the disposable copy, records the result, and stops the script when it is not the expected one.



 @throws when the run is not the expected result
 
 @param item - guard whose test runs
 
 @param phase - baseline (unmodified), removed (guard removed, must fail), or restored (must pass again)
 */
async function run({
  item,
  phase
}: {
  readonly item: RunItem;
  readonly phase: string;
}): Promise< void > {
  /**
   The anonymous value.
   */
  const {test} = item;
  /**
   The result value.
   */
  const result = (await spawnProcess(
    'podman',
    [
      'run',
      '--rm',
      '--network=none',
      ...containerLimits.limitArguments,
      '--security-opt',
      'label=disable',
      '--volume',
      `${source  }:/work`,
      '--volume',
      `${cache  }:/work/target`,
      '--volume',
      `${cargoHome  }:/cargo`,
      '--workdir',
      '/work',
      ...containerLimits.environmentArguments,
      '--env',
      'SLINT_EMIT_DEBUG_INFO=1',
      ...gpuArguments,
      '--env',
      'HELIX_RUNTIME=/work/target/debug/runtime',
      'localhost/monochromatic/ide',
      'cargo',
      'nextest',
      'run',
      '--offline',
      '--bin',
      'monochromatic-ide',
      '--filter-expr',
      `test(${  test  })`,
    ],
    {
      encoding: 'utf8',
      maxBuffer: 16 * BYTES_PER_KIBIBYTE
        * BYTES_PER_KIBIBYTE
    }
  ));
  /**
   The output value.
   */
  const output = (result.stdout ?? '') + (result.stderr ?? '');
  (await writeFile(
    join(
      artifact,
      `${item.name  }-${  phase  }.log`
    ),
    output
  ));
  if (result.error) throw result.error;
  /**
   The failed as expected value.
   */
  const failedAsExpected = (result.status !== 0) && output.includes(test)
    && output.includes(item.failure ?? '');
  /**
   The passed as expected value.
   */
  const passedAsExpected = (result.status === 0) && output.includes(test)
    && ranOneTest(output);
  /**
   The accepted value.
   */
  const accepted = phase === 'removed' ? failedAsExpected : passedAsExpected;
  results.push({
    name: item.name,
    phase,
    test,
    status: result.status,
    accepted
  });
  (await writeFile(
    join(
      artifact,
      'results.json'
    ),
    JSON.stringify(
      results,
      null,
      2
    )
  ));
  if (!accepted) throw new Error(`Unexpected ${  phase
     } result for ${
     item.name
     }; inspect ${
     artifact}`);
  console.log(
    JSON.stringify(results.at(-1)),
  );
}
// One unmodified run per test is the baseline for every guard of that test.
for (const test of new Set(selected.map(function mapItem(item) {
  return item.test; 
}))) (await run({
  item: {
    name: `unmodified-${  test}`,
    test
  },
  phase: 'baseline'
}));
for (const item of selected) {
  /**
   The path value.
   */
  const path = join(
    source,
    item.file
  );
  /**
   The original value.
   */
  const original = (await readFile(
    path,
    'utf8'
  ));
  {
    /**
     The  finally cleanup value.
     */
    await using _finallyCleanup = {
      async [Symbol.asyncDispose]() {
        (await writeFile(
          path,
          original
        )); 
      }
    };

    /**
     The start value.
     */
    const start = original.indexOf(item.before);
    if (start === (-1)) throw new Error(`Mutation source anchor is absent: ${  item.before}`);
    if (original.includes(
      item.before,
      start
        + item.before
          .length
    )) throw new Error(`Mutation source anchor is ambiguous: ${  item.before}`);
    (await writeFile(
      path,
      original.slice(
        0,
        start
      ) + item.after
        + original.slice(start
          + item.before
            .length)
    ));
    (await run({
      item,
      phase: 'removed'
    }));
  
  }
}
// One restored run per test after the last guard shows the copy builds and passes again with every guard back.
for (const test of new Set(selected.map(function mapItem(item) {
  return item.test; 
}))) (await run({
  item: {
    name: `restored-${  test}`,
    test
  },
  phase: 'restored'
}));
console.log(`Theme guard controls passed: ${  artifact  } (${  selected.length  } of ${  cases.length  } guards)`);
/* oxlint-enable eslint/no-await-in-loop */
