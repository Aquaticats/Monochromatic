/**
 A prompt-free tracker stand-in for the complete daily update command, and the
 reader for the calls it recorded.

 @module
 */

import type {
  RecordedGhCall,
} from './daily-update-whole-path-fixture-types.ts';

/**
 The fake `gh`: records its calls and answers like an empty tracker.
 */
export const FAKE_GH: string = `#!/usr/bin/env node
const { appendFileSync, readFileSync } = require('node:fs');
const stdin = process.stdin.isTTY ? '' : readFileSync(0, 'utf8');
const names = ['GIT_ASKPASS', 'GIT_TERMINAL_PROMPT', 'GH_PROMPT_DISABLED', 'GH_REPO'];
const environment = Object.fromEntries(names.map((name) => [name, process.env[name] === undefined ? '(unset)' : process.env[name]]));
appendFileSync(process.env.FIXTURE_GH_LOG, JSON.stringify({ args: process.argv.slice(2), stdin, environment }) + '\\n');
const exitCode = Number(process.env.FIXTURE_GH_EXIT ?? '0');
if (exitCode !== 0) { process.stderr.write('error connecting to api.github.com\\n'); process.exit(exitCode); }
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
