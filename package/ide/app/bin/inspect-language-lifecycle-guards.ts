#!/usr/bin/env node
/* oxlint-disable eslint/no-await-in-loop -- Each case changes one shared fixture or records into one results list in order, so the cases run one after another. */
// Controls for the quiet-lifetime and logging regressions, run in a disposable package copy. Each case
// removes one guard, expects its named test to fail with the named text, then restores it and expects a pass:
// - each re-labelled helix-lsp record shape: without its re-labelling the clean-lifetime test sees it at ERROR;
// - re-labelling every transport ERROR record: the test of unknown records sees a real failure lowered;
// - a full log queue that waits for room: the stalled-output test sees the logging thread delayed;
// - the worker's shutdown request, its wait for servers to end, and its reaping of a killed server;
// - a server's last standard-error lines: kept and reported when it crashes, waited for when they arrive just
//   after the end, and never reported on a clean shutdown.
import type { RunResult } from './inspect-language-lifecycle-guards.run-result.ts';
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
import { replaceGuardCaseAnchor } from './guard-case-anchor.ts';
import {
  guardPodmanArguments,
  guardRenderModeLine,
  guardRenderModeOf,
  hostHasGraphicsCard,
  resolveGuardCache
} from './guard-inspection-container.ts';
import {
  cases,
  type Guard,
  unknown,
  stalled,
  killed
} from './inspect-language-lifecycle-guards.cases.data.ts';

/**
 The PRIVATE_GROUP_OTHER_BITS value used by this script.
 */
const PRIVATE_GROUP_OTHER_BITS = 0o077;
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
  & PRIVATE_GROUP_OTHER_BITS) !== 0) throw new Error(`Guard scratch root must exclude group and other permissions: ${  privateRoot}`);

/**
 A disposable directory below the private scratch root, or a failure that names the argument.



 @returns the real path of `value`

 @throws when `value` is not a directory below the private scratch root
 
 @param value - path the caller passed
 
 @param what - name of the argument, for the message
 */
async function disposable({
  value,
  what
}: {
  readonly value: string;
  readonly what: string;
}): Promise< string > {
  /**
   The resolved value.
   */
  const resolved = (await realpath(value));
  if ((!resolved.startsWith((await realpath(privateRoot)) + sep)) || (!(await stat(resolved))
    .isDirectory())) throw new Error(`${what  } must be a disposable directory below ${  privateRoot}`);
  return resolved;
}
/**
 The cache value, defaulting to a folder under the package's target folder.
 */
const cache = (await resolveGuardCache({
  value: process.env
    .usage_cache
    ?? '',
  privateRoot,
  packageFolder: process.cwd()
}));
/**
 The render mode this script has no window test for.
 */
const renderMode = guardRenderModeOf({
  hasGraphicsCard: await hostHasGraphicsCard(),
  needsGraphics: false
});
console.log(guardRenderModeLine(renderMode));
/**
 A private Cargo home copy keeps disposable builds off the shared volume's package-cache lock.
 */
const cargoHome = ((process.env
  .usage_cargo
  !== undefined) && (process.env
    .usage_cargo
    !== '')) ? (await disposable({
      value: process.env
        .usage_cargo,
      what: 'Cargo home copy'
    })) : 'ide-cargo';
/**
 An optional comma-separated list reruns only the named cases (their baselines always run).
 */
const only = ((process.env
  .usage_only
  === undefined) || (process.env
    .usage_only
    === '')) ? undefined : new Set((process.env
      .usage_only
      ?? '')
      .split(','));
/**
 The artifact value.
 */
const artifact = (await mkdtemp(join(
  privateRoot,
  'ide-language-lifecycle-guard-'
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
console.log(`LANGUAGE_LIFECYCLE_GUARD_ARTIFACT=${  artifact}`);




/**
 The results value.
 */
const results: RunResult[] = [];

/**
 Runs one test in the bounded container and compares the outcome with `expect`.
 Tests of the library's own modules run with `--lib`; the others are in the `language` integration test.




 @throws when the outcome is not the expected one
 
 @param name - label of the run, used for its log file
 
 @param test - full test path
 
 @param expect - 'pass', or the texts a failure must contain
 */
async function run({
  name,
  test,
  expect
}: {
  readonly name: string;
  readonly test: string;
  readonly expect: 'pass' | readonly string[];
}): Promise< void > {
  /**
   The target value.
   */
  const target = test.startsWith('logging::') || test.startsWith('language::') ? ['--lib'] : [
    '--test',
    'language'
  ];
  /**
   The command value.
   */
  const command = [
    'cargo',
    'test',
    '--offline',
    '--no-default-features',
    ...target,
    test,
    '--',
    '--exact',
    '--nocapture',
    '--include-ignored'
  ];
  /**
   The result value.
   */
  const result = (await spawnProcess({
    program: 'podman',
    args: guardPodmanArguments({
      source,
      cache,
      cargoHome,
      packageFolder: origin,
      containerLimits,
      renderMode,
      command,
    }),
    options: {
      encoding: 'utf8',
      maxBuffer: VALUE_64 * BYTES_PER_KIBIBYTE
        * BYTES_PER_KIBIBYTE
    }
  }));
  /**
   The output value.
   */
  const output = (result.stdout ?? '') + (result.stderr ?? '');
  (await writeFile(
    join(
      artifact,
      `${name  }.log`
    ),
    output
  ));
  if (result.error) throw result.error;
  /**
   The accepted value.
   */
  const accepted = expect === 'pass'
    ? (result.status === 0) && output.includes(test)
      && output.includes('test result: ok. 1 passed')
    : (result.status !== 0) && output.includes(test)
      && expect.every(function everyText(text) { return output.includes(text); });
  results.push({
    name,
    test,
    expect,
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
  if (!accepted) throw new Error(`Unexpected result for ${  name
     }; inspect ${
     artifact}`);
  console.log(
    JSON.stringify(results.at(-1)),
  );
}

/**
 Applies one text replacement to a file for the duration of `body`.





 @throws when the anchor is absent or ambiguous
 
 @param path - file to edit
 
 @param before - anchor to replace
 
 @param after - replacement
 
 @param body - work to run while the edit is in place
 */
async function mutated({
  path,
  before,
  after,
  body
}: {
  readonly path: string;
  readonly before: string;
  readonly after: string;
  readonly body: () => Promise<void>;
}): Promise< void > {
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
      async [Symbol.asyncDispose](): Promise<void> {
        (await writeFile(
          path,
          original
        )); 
      }
    };

    (await writeFile(
      path,
      replaceGuardCaseAnchor({
        text: original,
        before,
        after
      })
    ));
    await body();
  
  }
}

for (const name of only ?? []) if (!cases.some(function someItem(item) {
  return item.name === name; 
})) throw new Error(`Unknown case: ${  name}`);
/**
 The selected value.
 */
const selected = cases.filter(function filterItem(item) {
  return (!only) || only.has(item.name); 
});
// Unmodified sources: every test a selected case relies on passes.
for (const test of new Set(selected.map(function mapItem(item) {
  return item.test; 
}))) (await run({
  name: `baseline-${  test.split('::')
    .at(-1)}`,
  test,
  expect: 'pass'
}));
for (const item of selected) {
  (await mutated({
    path: join(
      source,
      item.file
    ),
    before: item.before,
    after: item.after,
    body: async function bodyValue() {  (await run({
      name: `${item.name  }-removed`,
      test: item.test,
      expect: item.failure
    })); }
  }));
  (await run({
    name: `${item.name  }-restored`,
    test: item.test,
    expect: 'pass'
  }));
}
console.log(`Language lifecycle and logging guard controls passed: ${  artifact  } (${  results.length  } runs)`);
/* oxlint-enable eslint/no-await-in-loop */
