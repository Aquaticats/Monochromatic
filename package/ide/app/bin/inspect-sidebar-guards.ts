#!/usr/bin/env node
/* oxlint-disable eslint/no-await-in-loop -- Each case changes one shared fixture or records into one results list in order, so the cases run one after another. */
// Observe committed sidebar-resize regressions failing after guard removal in a disposable package copy.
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
  'ide-sidebar-guard-'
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
console.log(`SIDEBAR_GUARD_ARTIFACT=${  artifact}`);

/**
 The drag value.
 */
const drag = 'divider_drag_resizes_and_stops_at_both_bounds';
/**
 The resize value.
 */
const resize = 'window_resize_shrinks_the_sidebar_and_restores_the_request';
/**
 The zone value.
 */
const zone = 'divider_zone_takes_drags_on_five_columns_only';
/**
 The states value.
 */
const states = 'divider_states_change_line_weight_and_ink';
/**
 The stored value.
 */
const stored = 'root.sidebar-requested-width = clamp(width, root.sidebar-minimum-width, root.sidebar-maximum-width);';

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
  // The stored request: drag and keys cannot keep a width that cannot be shown now.
  {
    name: 'drag-upper-bound',
    file: 'ui/app.slint',
    before: stored,
    after: 'root.sidebar-requested-width = max(width, root.sidebar-minimum-width);',
    test: drag,
    failure: 'a drag stored a width above the maximum'
  },
  {
    name: 'drag-lower-bound',
    file: 'ui/app.slint',
    before: stored,
    after: 'root.sidebar-requested-width = min(width, root.sidebar-maximum-width);',
    test: drag,
    failure: 'a drag stored a width below the minimum'
  },
  // Any held button reports movement; only the left button records a drag origin.
  {
    name: 'left-button-only',
    file: 'ui/divider.slint',
    before: '            if !self.pressed { return; }\n',
    after: '',
    test: 'divider_ignores_plain_clicks_and_other_buttons_and_keeps_keyboard_focus',
    failure: 'a right-button drag resized the sidebar'
  },
  // The layout clamp: the source cell keeps its minimum and is never the cell that shrinks first.
  {
    name: 'source-minimum',
    file: 'ui/app.slint',
    before: '            min-width: root.source-minimum-width;\n',
    after: '',
    test: resize,
    failure: 'the sidebar did not shrink to keep the source minimum'
  },
  // The file label and a diagnostic can both prefer more width than the window; the label is checked first.
  {
    name: 'source-preferred',
    file: 'ui/app.slint',
    before: '            preferred-width: root.source-minimum-width;\n',
    after: '',
    test: resize,
    failure: 'narrowed the sidebar'
  },
  {
    name: 'sidebar-minimum',
    file: 'ui/app.slint',
    before: 'min-width: root.project-visible ? root.sidebar-minimum-width : 0px;',
    after: 'min-width: 0px;',
    test: resize,
    failure: 'the sidebar shrank below its minimum'
  },
  {
    name: 'maximum-floor',
    file: 'ui/app.slint',
    before: 'max(root.sidebar-minimum-width,\n        root.width - root.divider-width - root.source-minimum-width)',
    after: '(root.width - root.divider-width - root.source-minimum-width)',
    test: resize,
    failure: 'the reported maximum fell below the minimum'
  },
  // The pointer zone is the line's column and two columns on each side: no wider and no narrower.
  {
    name: 'zone-not-wider',
    file: 'ui/divider.slint',
    before: 'out property <length> reach: 2px;',
    after: 'out property <length> reach: 3px;',
    test: zone,
    failure: 'outside the zone, resized the sidebar'
  },
  {
    name: 'zone-not-narrower',
    file: 'ui/divider.slint',
    before: 'out property <length> reach: 2px;',
    after: 'out property <length> reach: 1px;',
    test: zone,
    failure: 'did not start a drag'
  },
  // Keyboard focus on the 1px line is marked by a color of its own and by a handle.
  {
    name: 'focus-color',
    file: 'ui/divider.slint',
    before: 'background: root.keyboard-focus ? Palette.accent-background : Palette.foreground;',
    after: 'background: Palette.foreground;',
    test: states,
    failure: 'keyboard focus does not have a line color of its own'
  },
  {
    name: 'focus-handle',
    file: 'ui/divider.slint',
    before: '        visible: root.keyboard-focus;\n',
    after: '        visible: false;\n',
    test: states,
    failure: 'keyboard focus did not draw its handle'
  },
  // Through element handles: the divider slider's increment action, and tree rows reporting the open file.
  {
    name: 'a11y-divider-increment',
    file: 'ui/divider.slint',
    before: 'accessible-action-increment => { root.resize(root.value + root.step); }',
    after: 'accessible-action-increment => { }',
    test: 'divider_is_a_slider_with_value_bounds_step_actions_and_keys',
    failure: 'the increment action did not set the sidebar width'
  },
  {
    name: 'a11y-tree-row-selected',
    file: 'ui/tree.slint',
    before: 'accessible-item-selected: entry.selected;',
    after: 'accessible-item-selected: false;',
    test: 'tree_rows_report_role_name_position_and_the_open_file_as_selected',
    failure: 'does not report selected = true'
  },
  // Answer of 2026-10-06: the keyboard-focus handle is 96px tall.
  {
    name: 'focus-handle-96',
    file: 'ui/divider.slint',
    before: 'height: min(96px, parent.height);',
    after: 'height: min(48px, parent.height);',
    test: 'divider_states_change_line_weight_and_ink',
    failure: 'so it is shorter than 96px'
  },
  // Tree rows carry their names once; the hidden slot badge's shortcut moves into the row description.
  {
    name: 'a11y-tree-row-text-hidden',
    file: 'ui/tree.slint',
    before: '                    // The row carries the name; its text is not read a second time.\n                    accessible-role: none;\n',
    after: '',
    test: 'tree_rows_report_role_name_position_and_the_open_file_as_selected',
    failure: 'is named by 2 elements in its list'
  },
  {
    name: 'a11y-tree-badge-shortcut',
    file: 'ui/tree.slint',
    before: ': (entry.recency == "" ? "Source file" : "Source file, Ctrl+" + entry.recency);',
    after: ': "Source file";',
    test: 'tree_rows_report_role_name_position_and_the_open_file_as_selected',
    failure: 'does not name its shortcut'
  },
  // Without a project the pointer half takes no input over the source.
  {
    name: 'hidden-grip',
    file: 'ui/app.slint',
    before: '        visible: root.project-visible;\n        x: project-tree.width - self.reach;',
    after: '        x: project-tree.width - self.reach;',
    test: 'hidden_project_has_no_divider',
    failure: 'the first window pixel is not source without a project'
  },
  // Without a project there is no divider to focus.
  {
    name: 'hidden-divider',
    file: 'ui/app.slint',
    before: '            visible: root.project-visible;\n            min-width: root.project-visible ? root.divider-width : 0px;',
    after: '            min-width: root.project-visible ? root.divider-width : 0px;',
    test: 'hidden_project_has_no_divider',
    failure: 'reached the divider of a hidden project'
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
 The baselined value.
 */
const baselined = new Set();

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
  readonly item: Guard;
  readonly phase: string;
}): Promise< void > {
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
      `test(${  item.test
         })`,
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
      `${item.name  }-${
         phase
         }.log`
    ),
    output
  ));
  if (result.error) throw result.error;
  /**
   The failed as expected value.
   */
  const failedAsExpected = (result.status !== 0) && output.includes(item.test)
    && output.includes(item.failure);
  /**
   The passed as expected value.
   */
  const passedAsExpected = (result.status === 0) && output.includes(item.test)
    && ranOneTest(output);
  /**
   The accepted value.
   */
  const accepted = phase === 'removed' ? failedAsExpected : passedAsExpected;
  results.push({
    name: item.name,
    phase,
    test: item.test,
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
  if (!accepted) throw new Error(`Unexpected ${  phase  } result for ${  item.name  }; inspect ${  artifact}`);
  console.log(
    JSON.stringify(results.at(-1)),
  );
}
for (const item of selected) {
  // A restored run of an earlier case is already this test's unmodified baseline.
  if (!baselined.has(item.test)) {
    (await run({
      item,
      phase: 'baseline'
    }));
    baselined.add(item.test);
  }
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
  (await run({
    item,
    phase: 'restored'
  }));
}
console.log(`Sidebar guard controls passed: ${  artifact  } (${  selected.length  } of ${  cases.length  } guards)`);
/* oxlint-enable eslint/no-await-in-loop */
