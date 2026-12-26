/**
 A prompt-free stand-in for GitHub, the push checks' results and the issue tracker, for the complete daily update command, and the
 reader for the calls it recorded.

 @module
 */

import { join, } from 'node:path';

import { recordStepOf, } from './daily-update-checks-fixture-github.ts';
import type {
  WholePathOptions,
  RecordedGhCall
} from './daily-update-whole-path-fixture-types.ts';

/**
 The record steps of the push run that checked the night before's commit, as the stand-in's program spells them.
 */
const NIGHT_BEFORE_RECORDS = JSON.stringify([
  recordStepOf({
    check: 'rust-lint',
    state: 'state=2:package/a/broken-crate,package/c/red-crate',
  },),
  recordStepOf({
    check: 'package-tests',
    state: 'state=0',
  },),
  recordStepOf({
    check: 'oxlint-packages',
    state: 'state=0',
  },),
],);

/**
 The record steps of the push run of the commit before the night before's update: one crate already red.
 */
const BEFORE_RECORDS = JSON.stringify([
  recordStepOf({
    check: 'rust-lint',
    state: 'state=1:package/c/red-crate',
  },),
  recordStepOf({
    check: 'package-tests',
    state: 'state=0',
  },),
  recordStepOf({
    check: 'oxlint-packages',
    state: 'state=0',
  },),
],);

/**
 The fake `gh`: records its calls and answers like an empty tracker.
 */
export const FAKE_GH: string = `#!/usr/bin/env node
const { appendFileSync, copyFileSync, mkdirSync, readFileSync } = require('node:fs');
const { dirname, join } = require('node:path');
${
  // `process.stdin` is never touched: reading that property makes the descriptor non-blocking, and the read that
  // follows then fails when the text has not arrived yet.
  ''
}const stdin = require('node:tty').isatty(0) ? '' : readFileSync(0, 'utf8');
const args = process.argv.slice(2);
const names = ['GIT_ASKPASS', 'GIT_TERMINAL_PROMPT', 'GH_PROMPT_DISABLED', 'GH_REPO'];
const environment = Object.fromEntries(names.map((name) => [name, process.env[name] === undefined ? '(unset)' : process.env[name]]));
appendFileSync(process.env.FIXTURE_GH_LOG, JSON.stringify({ args, stdin, environment }) + '\\n');
const exitCode = Number(process.env.FIXTURE_GH_EXIT ?? '0');
if (exitCode !== 0) { process.stderr.write('error connecting to api.github.com\\n'); process.exit(exitCode); }
if (args[0] === 'api') {
  const path = args[args.length - 1];
  const [route, query = ''] = path.split('?');
  const conclusion = process.env.FIXTURE_PLUGIN_BUNDLES_CONCLUSION ?? 'success';
  if (/\\/jobs\\/1\\/logs/.test(path)) {
    process.stdout.write('##[error]package/a/broken-crate failed the Rust lint: //package/a/broken-crate:lint:clippy ended with exit status 101\\n');
  } else if (/\\/jobs\\/3\\/logs/.test(path)) {
    process.stdout.write(process.env.FIXTURE_PLUGIN_BUNDLES_LOG ?? '');
  } else if (/\\/runs\\/[12]\\/jobs/.test(path)) {
    const records = /\\/runs\\/1\\//.test(path) ? ${NIGHT_BEFORE_RECORDS} : ${BEFORE_RECORDS};
    process.stdout.write(JSON.stringify({ jobs: [{ id: 1, steps: records.map((name) => ({ name, conclusion: 'success' })) }] }));
  } else if (/\\/runs\\/3\\/jobs/.test(path)) {
    process.stdout.write(JSON.stringify({ jobs: [{ id: 3, steps: [{ name: 'Check every committed plugin bundle against its source', conclusion }] }] }));
  } else if (query.includes('head_sha=')) {
    const head = new URLSearchParams(query).get('head_sha');
    process.stdout.write(JSON.stringify({ total_count: 1, workflow_runs: [
      { id: 3, head_sha: head, head_branch: 'main', event: 'push', status: 'completed', conclusion: conclusion === 'failure' ? 'failure' : 'success' },
    ] }));
  } else {
    const run = (id, head_sha, created_at) => ({ id, head_sha, created_at, conclusion: 'failure' });
    process.stdout.write(JSON.stringify({ total_count: 2, workflow_runs: [
      run(1, process.env.FIXTURE_CHECKED_COMMIT, '2026-12-20T00:00:00Z'),
      run(2, process.env.FIXTURE_BEFORE_COMMIT, '2026-12-19T00:00:00Z'),
    ] }));
  }
  process.exit(0);
}
if (args[0] === 'run' && args[1] === 'download') {
  const dir = args[args.indexOf('--dir') + 1];
  const path = process.env.FIXTURE_PLUGIN_BUNDLES_ARTIFACT_REPO_PATH;
  const source = process.env.FIXTURE_PLUGIN_BUNDLES_ARTIFACT_PATH;
  if (path && source) {
    const destination = join(dir, path);
    mkdirSync(dirname(destination), { recursive: true });
    copyFileSync(source, destination);
    process.exit(0);
  }
  process.stderr.write('no artifact named plugin-bundles-built\\n');
  process.exit(1);
}
const verb = process.argv[3];
if (verb === 'view' && process.argv[2] === 'repo') process.stdout.write('github.com/example/fixture\\n');
if (verb === 'list') process.stdout.write('[]');
if (verb === 'create') process.stdout.write('https://github.com/example/fixture/issues/1\\n');
`;

/**
 Reads one line the stand-in `gh` recorded.

 @param line - one JSON line

 @returns the recorded call

 @throws Error when the line is not a recorded call

 @example
 ```ts
 const call = parseGhCall('{"args":[],"stdin":"","environment":{}}',);
 ```
 */
export function parseGhCall(line: string,): RecordedGhCall {
  /**
   The parsed line.
   */
  const parsed: unknown = JSON.parse(line,);
  if (
    ((typeof parsed) !== 'object') || (parsed === null)
      || (!('args' in parsed))
      || (!Array.isArray(parsed.args,))
      || (!('stdin' in parsed))
      || ((typeof parsed.stdin) !== 'string')
      || (!('environment' in parsed))
      || ((typeof parsed.environment) !== 'object')
      || (parsed.environment === null)
  ) {
    throw new Error(`the stand-in gh recorded a line that is not a call: ${line}`,);
  }
  /**
   The environment values the call carried, as text.
   */
  const environment: Record<string, string> = {};
  for (const [name, value,] of Object.entries(parsed.environment,))
    environment[name] = String(value,);
  return {
    args: parsed.args
      .map(String,),
    environment,
    stdin: parsed.stdin,
  };
}

/**
 The plugin-bundles environment and artifact file the stand-in `gh` reads.

 @param base - fixture root

 @param pluginBundles - the test's plugin-bundles answer

 @returns environment entries and the artifact file, when an artifact is asked for

 @example
 ```ts
 pluginBundlesFixtureOf({ base: '/fixture', },);
 ```
 */
export function pluginBundlesFixtureOf({
  base,
  pluginBundles,
}: {
  readonly base: string;
  readonly pluginBundles?: WholePathOptions['pluginBundles'];
},): {
  readonly environment: Readonly<Record<string, string>>;
  readonly artifact?: {
    readonly source: string;
    readonly content: string;
  };
} {
  /**
   File holding the artifact content the stand-in `gh run download` copies.
   */
  const source = join(
    base,
    'plugin-bundles-artifact-content',
  );
  return {
    environment: {
      FIXTURE_PLUGIN_BUNDLES_CONCLUSION: pluginBundles?.conclusion ?? 'success',
      FIXTURE_PLUGIN_BUNDLES_ARTIFACT_REPO_PATH: pluginBundles?.artifact
        ?.path
        ?? '',
      FIXTURE_PLUGIN_BUNDLES_ARTIFACT_PATH: pluginBundles?.artifact === undefined ? '' : source,
      FIXTURE_PLUGIN_BUNDLES_LOG: pluginBundles?.log ?? '',
    },
    ...(pluginBundles?.artifact === undefined
      ? {}
      : {
        artifact: {
          source,
          content: pluginBundles.artifact
            .text,
        },
      }),
  };
}
