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
const environment = Object.fromEntries(Object.entries(process.env)
  .filter(function filterKey([key]) { return !key.startsWith('AGENT_BROWSER_'); }));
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
async function call(args: readonly string[]): Promise<{ result?: FindOutput }> {
  /**
   The output value.
   */
  const output = (await execFileProcess(
    'agent-browser',
    [
      ...options,
      ...args
    ],
    {
      env: environment,
      encoding: 'utf8',
      maxBuffer: VALUE_4 * BYTES_PER_KIBIBYTE
        * BYTES_PER_KIBIBYTE
    }
  ));
  /**
   The result value.
   */
  const result = JSON.parse(output);
  if (!result.success) throw new Error(`Browser reference command failed: ${  JSON.stringify(result)}`);
  return result.data;
}
/**
 The cases value.
 */
const cases = [
  {
    name: 'positive-literal',
    text: 'a needle here',
    query: 'needle'
  },
  {
    name: 'negative-literal',
    text: 'ordinary text',
    query: 'needle'
  },
  {
    name: 'ascii-case',
    text: 'Needle',
    query: 'NEEDLE'
  },
  {
    name: 'regex-metacharacters',
    text: 'a [bracket] b',
    query: '['
  },
  {
    name: 'significant-spaces',
    text: 'a cat b',
    query: ' cat '
  },
  {
    name: 'cjk',
    text: 'a 猫 b',
    query: '猫'
  },
  {
    name: 'canonical-accent',
    text: 'cafe\u0301',
    query: 'café'
  },
  {
    name: 'plain-accent',
    text: 'café',
    query: 'cafe'
  },
  {
    name: 'case-expansion',
    text: 'Straße',
    query: 'STRASSE'
  },
  {
    name: 'compatibility-ligature',
    text: 'o\uFB03ce',
    query: 'office'
  },
  {
    name: 'sigma',
    text: 'ς',
    query: 'Σ'
  },
  {
    name: 'dotted-i',
    text: 'İ',
    query: 'i'
  },
  {
    name: 'newline-as-space',
    text: 'one\ntwo',
    query: 'one two'
  },
  {
    name: 'literal-newline',
    text: 'one\ntwo',
    query: 'one\ntwo'
  },
  {
    name: 'tab-as-space',
    text: 'one\ttwo',
    query: 'one two'
  },
  {
    name: 'nbsp-as-space',
    text: 'one\u00A0two',
    query: 'one two'
  },
  {
    name: 'empty-pattern',
    text: 'a needle here',
    query: ''
  },
  {
    name: 'kana-script',
    text: 'か',
    query: 'カ'
  },
  {
    name: 'kana-width',
    text: 'ｶ',
    query: 'カ'
  },
  {
    name: 'kana-small',
    text: 'ゃ',
    query: 'や'
  },
  {
    name: 'kana-voiced',
    text: 'が',
    query: 'か'
  },
  {
    name: 'kana-composed',
    text: 'か\u3099',
    query: 'が'
  },
  {
    name: 'kana-halfwidth-voiced',
    text: 'ｶﾞ',
    query: 'ガ'
  },
  {
    name: 'single-quote',
    text: 'can’t',
    query: "can't"
  },
  {
    name: 'double-quote',
    text: '“text”',
    query: '"text"'
  },
  {
    name: 'soft-hyphen',
    text: 'co\u00ADoperate',
    query: 'cooperate'
  },
  {
    name: 'soft-hyphen-only',
    text: 'cooperate',
    query: '\u00AD'
  },
  {
    name: 'half-expansion',
    text: 'ß',
    query: 's'
  },
  {
    name: 'combining-mark-only',
    text: 'cafe\u0301',
    query: '\u0301'
  },
];
{
  /**
   The  finally cleanup value.
   */
  await using _finallyCleanup = {
    async [Symbol.asyncDispose]() {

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
  const result = (output.result ?? output) as FindOutput;
  /**
   The rowNamed function.
  
   @param name - The name argument.
  
   @returns The rowNamed result.
   */
  function rowNamed(name: string): FindRow {
    /**
     The row value.
     */
    const row = result.results
      .find(function findItem(item) { return item.name === name; });
    if (row === undefined) throw new Error(`The browser reported no result for ${  name}`);
    return row;
  }
  assert.equal(
    rowNamed('positive-literal')
      .found,
    true
  );
  assert.equal(
    rowNamed('negative-literal')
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
