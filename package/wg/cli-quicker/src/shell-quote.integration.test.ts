import assert from 'node:assert/strict';

import { runAllowingFailure, } from '../dist/final/node/runner.mjs';
import { shellQuote, } from '../dist/final/node/shell-quote.mjs';
import {
  endWithMissingPrograms,
  missingPrograms,
} from './fixture.required-programs.ts';
import { ADVERSARIAL, } from './fixture.shell-quote-adversarial.ts';

/**
 Shells the round trip is exercised with.
 */
const NEEDED_SHELLS = ['bash', 'sh',] as const;

/**
 Runs a shell that prints the quoted value with `printf`,
 and returns what the shell printed.

 @param shell - Shell program.

 @param value - Value to quote and print.

 @returns Standard output of the shell.

 @example
 ```ts
 await printedBy({ shell: 'bash', value: 'a b' });
 ```
 */
async function printedBy({ shell, value, }: { readonly shell: string; readonly value: string; },): Promise<string> {
  /**
   What the shell ran.
   */
  const result = await runAllowingFailure({
    command: shell,
    args: ['-c', `printf '%s' ${shellQuote({ value, },)}`,],
  },);
  return result.exitCode === 0 ? result.stdout : `shell failed with ${String(result.exitCode,)}: ${result.stderr}`;
}

/**
 Runs the cases with the shells this computer has.

 @example
 ```ts
 await runCases();
 ```
 */
async function runCases(): Promise<void> {
  for (const value of ADVERSARIAL) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- Each case starts its own shell.
    assert.equal(await printedBy({ shell: 'bash', value, },), value,);
  }

  for (const value of ADVERSARIAL.filter(function noControl(candidate,): boolean {
    return !Array.from(candidate,).some(function control(character,): boolean {
      const code = character.codePointAt(0,) ?? 0;
      return (code < 0x20) || ((code >= 0x7F) && (code <= 0x9F));
    },);
  },)) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- Each case starts its own shell.
    assert.equal(await printedBy({ shell: 'sh', value, },), value,);
  }

  console.log('wg-quicker shell-quote integration passed',);
}

/**
 Shells absent from this computer's search path.
 */
const missing = await missingPrograms({ names: NEEDED_SHELLS, },);
if (missing.length > 0)
  endWithMissingPrograms({
    what: 'shell quoting',
    needed: NEEDED_SHELLS,
    missing,
  },);
else
  await runCases();
