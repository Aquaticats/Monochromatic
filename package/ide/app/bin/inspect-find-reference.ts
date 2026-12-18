#!/usr/bin/env node
// Probe editord's browser-provided find reference using only synthetic text and a disposable browser profile.
import assert from 'node:assert/strict';
import { execFileProcess } from './async-child-process.ts';
import {
  mkdir,
  mkdtemp,
  writeFile
} from 'node:fs/promises';
import {
  basename,
  join
} from 'node:path';
import { pathToFileURL } from 'node:url';
import { cases } from './inspect-find-reference.cases.data.ts';

/**
 Find one named browser result.

 @param name - The result name.

 @param result - The browser find output.

 @returns The matching find row.

 @internal
 */
function rowNamed({
  name,
  result
}: {
  readonly name: string;
  readonly result: FindOutput
}): FindRow {
  /**
   The matching row.
   */
  const row = result.results
    .find(function findItem(item) { return item.name === name; });
  if (row === undefined) throw new Error(`The browser reported no result for ${  name}`);
  return row;
}

/**
 The VALUE_4 value used by this script.
 */
const VALUE_4 = 4;
/**
 The BYTES_PER_KIBIBYTE value used by this script.
 */
const BYTES_PER_KIBIBYTE = 1_024;

/**
 Scratch lives in the package's gitignored node_modules/.monochromatic, never the system temporary directory.
 */
const scratchBase = join(
  import.meta.dirname,
  '..',
  'node_modules',
  '.monochromatic',
  'ide'
);
(await mkdir(
  scratchBase,
  { recursive: true }
));
/**
 The directory value.
 */
const directory = (await mkdtemp(join(
  scratchBase,
  'ide-find-reference-'
)));
/**
 The config value.
 */
const config = join(
  directory,
  'agent-browser.json'
);
/**
 The profile value.
 */
const profile = join(
  directory,
  'profile'
);
/**
 The fixture value.
 */
const fixture = join(
  directory,
  'fixture.html'
);
(await mkdir(profile));
(await writeFile(
  config,
  '{}'
));
(await writeFile(
  fixture,
  '<!doctype html><meta charset="utf-8"><meta name="color-scheme" content="light dark"><title>Disposable find reference</title><pre id="sample"></pre>'
));
/**
 The environment value.
 */
const environment = Object.fromEntries(Object.keys(process.env)
  .filter(function filterKey(key) { return !key.startsWith('AGENT_BROWSER_'); })
  .map(function mapKey(key) { return [
    key,
    process.env[key]
  ]; }));
/**
 The options value.
 */
const options = [
  '--config',
  config,
  '--namespace',
  basename(directory),
  '--session',
  basename(directory),
  '--profile',
  profile,
  '--headed',
  'false',
  '--no-webmcp',
  '--engine',
  'chrome',
  '--json'
];
/**
 What the browser reports for one case: whether Window.find found the query, and what it selected.
 */
type FindRow = {
  readonly name: string;
  readonly text: string;
  readonly query: string;
  readonly found: boolean;
  readonly selected: string;
  readonly startUtf16: number;
  readonly endUtf16: number
};
/**
 The FindOutput type.
 */
type FindOutput = {
  readonly userAgent: string;
  readonly results: readonly FindRow[]
};
/**
 The call function.

 @param args - The args argument.

 @returns The call result.
 */
/**
 Whether a value is a record.

 @param value - The value to inspect.

 @returns Whether the value is a non-null object.

 @internal
 */
function isRecord(value: unknown): value is Record<string, unknown> {
  return ((typeof value) === 'object') && (value !== null);
}
/**
 Whether a value is find output.

 @param value - The value to inspect.

 @returns Whether the value has the find output fields.

 @internal
 */
function isFindOutput(value: unknown): value is FindOutput {
  if (!isRecord(value)) return false;
  return ((typeof value.userAgent) === 'string') && Array.isArray(value.results);
}
/**
 Read the find output from a browser reply.

 @param output - The decoded reply.

 @returns The find output.

 @internal
 */
function findOutputFrom(output: unknown): FindOutput {
  if (isFindOutput(output)) return output;
  if (isRecord(output) && isFindOutput(output.result)) return output.result;
  throw new Error('The browser returned no find output');
}
/**
 Run one browser command and return its decoded data.

 @param args - The browser command arguments.

 @returns The decoded data.

 @internal
 */
async function call(args: readonly string[]): Promise<unknown> {
  /**
   The output value.
   */
  const output = (await execFileProcess({
    program: 'agent-browser',
    args: [
      ...options,
      ...args
    ],
    options: {
      env: environment,
      encoding: 'utf8',
      maxBuffer: VALUE_4 * BYTES_PER_KIBIBYTE
        * BYTES_PER_KIBIBYTE
    }
  }));
  /**
   The result value.
   */
  const result: unknown = JSON.parse(output);
  if ((!isRecord(result)) || (result.success !== true)) throw new Error(`Browser reference command failed: ${  JSON.stringify(result)}`);
  return result.data;
}
{
  /**
   The  finally cleanup value.
   */
  await using _finallyCleanup = {
    async [Symbol.asyncDispose](): Promise<void> {

      (await call(['close']));

    }
  };

  (await call([
    'open',
    pathToFileURL(fixture)
      .href
  ]));
  /**
   The script value.
   */
  const script = `(() => {
    if (typeof window.find !== 'function') throw new Error('This browser does not expose Window.find');
    const sample = document.querySelector('#sample');
    const results = [];
    for (const item of ${JSON.stringify(cases)}) {
      sample.textContent = item.text;
      const selection = window.getSelection();
      selection.removeAllRanges();
      const range = document.createRange();
      range.selectNodeContents(sample);
      range.collapse(true);
      selection.addRange(range);
      const found = window.find(item.query, false, false, false, false, false, false);
      results.push({ ...item, found, selected: selection.toString(), startUtf16: selection.anchorOffset, endUtf16: selection.focusOffset });
    }
    return { userAgent: navigator.userAgent, results };
  })()`;
  /**
   The output value.
   */
  const output = (await call([
    'eval',
    script
  ]));
  (await writeFile(
    join(
      directory,
      'results.json'
    ),
    JSON.stringify(
      output,
      null,
      2
    )
  ));
  /**
   The result value.
   */
  const result = findOutputFrom(output);
  
  assert.equal(
    rowNamed({
      name: 'positive-literal',
      result
    })
      .found,
    true
  );
  assert.equal(
    rowNamed({
      name: 'negative-literal',
      result
    })
      .found,
    false
  );
  console.log(JSON.stringify(
    {
      directory,
      result
    },
    null,
    2
  ));

}
