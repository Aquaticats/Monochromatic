#!/usr/bin/env node
/* oxlint-disable eslint/no-await-in-loop -- The script drives one browser, IDE or compositor session, and each step reads the state the previous step produced. */
// Compare two watch scopes in disposable package copies, alternating runs of the ignored native measurement
// `watch_scope_reveal_staleness`: the shipped scope, which watches every expanded folder, and a copy patched
// to watch only the folders whose rows meet the tree's viewport, with the safety sweep covering the rest.
// Reports the kernel watch count with 60 expanded folders and how stale a folder that changed while out of
// view is when it is scrolled back in. The patch exists only in the disposable copy.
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
import { median } from './median.ts';

/**
 The PRIVATE_GROUP_OTHER_BITS value used by this script.
 */
const PRIVATE_GROUP_OTHER_BITS = 0o077;
/**
 The VALUE_3 value used by this script.
 */
const VALUE_3 = 3;
/**
 The VALUE_64 value used by this script.
 */
const VALUE_64 = 64;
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
  & PRIVATE_GROUP_OTHER_BITS) !== 0) throw new Error(`Scratch root must exclude group and other permissions: ${  privateRoot}`);
/**
 The disposable function.

 @returns The disposable result.
 */
async function disposable({
  name,
  value
}: {
  readonly name: string;
  readonly value: string | undefined
}): Promise< string > {
  if (!value) throw new Error(`Provide ${  name}`);
  /**
   The path value.
   */
  const path = (await realpath(value));
  if ((!path.startsWith((await realpath(privateRoot)) + sep)) || (!(await stat(path))
    .isDirectory())) throw new Error(`${name  } must be a disposable directory below ${
       privateRoot}`);
  return path;
}
/**
 The caches value.
 */
const caches = {
  shipped: (await disposable({
    name: 'the shipped-scope target cache',
    value: process.env
      .usage_cache
  })),
  viewport: (await disposable({
    name: 'the viewport-scope target cache',
    value: process.env
      .usage_viewport_cache
  }))
};
if (caches.shipped === caches.viewport) throw new Error('The two scopes need separate target caches');
/**
 The cargo home value.
 */
const cargoHome = process.env
  .usage_cargo ? (await disposable({
    name: 'the Cargo home copy',
    value: process.env
      .usage_cargo
  })) : 'ide-cargo';
/**
 The runs value.
 */
const runs = Number(process.env
  .usage_runs
  ?? '3');
if ((!Number.isInteger(runs)) || (runs < 1)) throw new Error('runs must be a positive integer');

/**
 The origin value.
 */
const origin = process.cwd();
/**
 The artifact value.
 */
const artifact = (await mkdtemp(join(
  privateRoot,
  'ide-watch-scope-'
)));
console.log(`WATCH_SCOPE_ARTIFACT=${  artifact}`);
/**
 The copy function.

 @param name - The name argument.

 @returns The copy result.
 */
async function copy(name: string): Promise< string > {
  /**
   The target value.
   */
  const target = join(
    artifact,
    name
  );
  (await cp(
    origin,
    target,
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
      target,
      'target'
    ),
    { recursive: true }
  ));
  return target;
}
/**
 The sources value.
 */
const sources = {
  shipped: (await copy('shipped')),
  viewport: (await copy('viewport'))
};
/**
 The replaceOne function.
 */
async function replaceOne({
  path,
  before,
  after
}: {
  readonly path: string;
  readonly before: string;
  readonly after: string
}): Promise< void > {
  /**
   The text value.
   */
  const text = (await readFile(
    path,
    'utf8'
  ));
  /**
   The start value.
   */
  const start = text.indexOf(before);
  if ((start === (-1)) || (text.includes(
    before,
    start + before.length
  ))) throw new Error(`Patch anchor missing or ambiguous in ${  path
     }: ${
     before}`);
  (await writeFile(
    path,
    text.slice(
      0,
      start
    ) + after
      + text.slice(start + before.length)
  ));
}
/**
 The viewport scope: the tree sends no watch set when rows change; every tick sends the root and the
 expanded folders whose rows, children included, meet the viewport (48 px rows), and marks the other
 expanded folders as covered so the unwatched timer does not poll them; the safety sweep still lists them.
 */
const watchFile = join(
  sources.viewport,
  'src/native/navigation/watch.rs'
);
(await replaceOne({
  path: watchFile,
  before: '    navigation.watcher.watch_only(&wanted, file.as_deref());\n    navigation.shown = shown;',
  after: '    let _ = (&wanted, &file);\n    navigation.shown = shown;'
}));
(await writeFile(
  watchFile,
  `${(await readFile(
    watchFile,
    'utf8'
  ))  }
/// Viewport scope, measurement copy only.
pub(super) fn scope(window: &super::AppWindow, source: &Rc<RefCell<State>>, navigation: &mut Navigation) {
    let first = ((-window.get_tree_scroll_y()) / 48.0).floor().max(0.0) as usize;
    let count = (window.get_tree_viewport_height() / 48.0).ceil() as usize + 1;
    let last = first + count;
    let mut wanted = BTreeSet::new();
    wanted.insert(navigation.workspace.root().to_path_buf());
    let rows = &navigation.rows;
    for (index, row) in rows.iter().enumerate() {
        if !(row.entry.is_directory && row.expanded) {
            continue;
        }
        let mut end = index + 1;
        while end < rows.len() && rows[end].depth > row.depth {
            end += 1;
        }
        if index <= last && end > first {
            wanted.insert(row.entry.path.clone());
        }
    }
    let file = source.borrow().file_path.clone();
    navigation.watcher.watch_only(&wanted, file.as_deref());
    for path in navigation.shown.clone() {
        if !wanted.contains(&path) {
            navigation.watched.insert(path);
        }
    }
}
`
));
(await replaceOne({
  path: join(
    sources.viewport,
    'src/native/navigation/tick.rs'
  ),
  before: '    watch::update(source, &mut navigation);\n',
  after: '    watch::update(source, &mut navigation);\n    watch::scope(window, source, &mut navigation);\n'
}));

/**
 What the ignored native measurement prints on one line.
 */
type WatchScopeMeasurement = {
  readonly stale_ms: readonly number[];
  readonly kernel_watches: number;
  readonly fresh_at_reveal: number;
  readonly trials: number
};
/**
 The results value.
 */
const results: unknown[] = [];
for (let run = 1; run <= runs; run++) {
  for (const scope of [
    'shipped',
    'viewport'
  ] as const) {
    /**
     The load value.
     */
    const load = (await readFile(
      '/proc/loadavg',
      'utf8'
    ))
      .split(' ')
      .slice(
      0,
      VALUE_3
      )
      .join(' ');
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
        `${sources[scope]  }:/work`,
        '--volume',
        `${caches[scope]  }:/work/target`,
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
        '--run-ignored',
        'only',
        '--no-capture',
        '--filter-expr',
        'test(watch_scope)',
      ],
      {
        encoding: 'utf8',
        maxBuffer: VALUE_64 * BYTES_PER_KIBIBYTE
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
        `${scope  }-run-${
         run
         }.log`
      ),
      output
    ));
    if (result.error) throw result.error;
    if (result.status !== 0) throw new Error(`Run ${  run
       } of the ${
       scope
       } scope failed; inspect ${
       join(
        artifact,
        `${scope  }-run-${
           run
           }.log`
      )}`);
    /**
     The line value.
     */
    const line = output.split('\n')
      .find(function findText(text) { return text.startsWith('{"case":"watch-scope"'); });
    if (line === undefined) throw new Error(`Run ${  run
       } of the ${
       scope
       } scope printed no watch-scope record; inspect ${
       join(
        artifact,
        `${scope  }-run-${
           run
           }.log`
      )}`);
    /**
     The measured value.
     */
    const measured: WatchScopeMeasurement = JSON.parse(line);
    /**
     The stale value.
     */
    const stale = measured.stale_ms
      .filter(function filterValue(value) { return value > 0; })
      .toSorted(function sortLeft(
        left,
        right
      ) { return left - right; });
    /**
     The stale median value.
     */
    const staleMedian = median(stale) ?? 0;
    results.push({
      run,
      scope,
      load,
      ...measured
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
    console.log([
      run,
      scope,
      `load=${  load}`,
      `watches=${  measured.kernel_watches}`,
      `fresh=${  measured.fresh_at_reveal
         }/${
         measured.trials}`,
      `stale_median=${  staleMedian}`,
      `stale_max=${  stale.at(-1) ?? 0}`
    ].join(' '));
  }
}
console.log(`Watch scope results: ${  join(
  artifact,
  'results.json'
)}`);
/* oxlint-enable eslint/no-await-in-loop */
