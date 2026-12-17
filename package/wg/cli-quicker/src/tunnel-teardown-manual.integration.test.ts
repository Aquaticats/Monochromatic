import assert from 'node:assert/strict';

import { runAllowingFailure, } from '../dist/final/node/runner.mjs';
import {
  blockStatements,
  manualFinishSteps,
} from '../dist/final/node/tunnel-teardown-manual.mjs';
import {
  endWithMissingPrograms,
  missingPrograms,
} from './fixture.required-programs.ts';

/**
 Shell the printed commands are read back by.
 */
const NEEDED_SHELL = 'bash';

/**
 Interface the steps are written for.
 */
const INTERFACE_NAME = 'wgtest';

/**
 State file of that interface.
 */
const STATE_PATH = '/run/wg-quicker/interface-0123456789abcdef.json';

/**
 Path of the program that stops the application watcher.
 */
const COMPANION_PATH = '/opt/wg/target/release/wg-quicker-exempt';

/**
 Policy table of the interface.
 */
const POLICY_TABLE = 51_820;

/**
 State file path that a hostile or careless environment could produce:
 spaces, a quote, a semicolon, a command substitution, backticks and a newline.
 */
const HOSTILE_STATE_PATH = '/run/wg quicker/it\'s; $(touch injected) `touch injected`\nnext.json';

/**
 Program path with a space, a semicolon and a substitution.
 */
const HOSTILE_COMPANION_PATH = '/opt/my tools/wg-quicker-exempt; touch injected $(touch injected)';

/**
 Lines of the steps for hostile paths.
 */
const HOSTILE = manualFinishSteps({
  interfaceName: INTERFACE_NAME,
  facts: {
    statePath: HOSTILE_STATE_PATH,
    companionPath: HOSTILE_COMPANION_PATH,
    policyTable: POLICY_TABLE,
  },
},);

/**
 The commands among the lines:
 those that start with `sudo` or `ps`.

 @param lines - Lines of the steps.

 @returns The command lines in order.
 */
function commandsOf({ lines, }: { readonly lines: readonly string[]; },): readonly string[] {
  return lines.filter((line,) => line.startsWith('  sudo ',) || line.startsWith('  ps ',),);
}

/**
 Runs a printed command in bash with `sudo` replaced by a function that prints each word it is given in angle brackets,
 so what the shell made of the quoting can be read back.

 @param line - A printed command line.

 @returns What the stand-in printed,
 or the failure of the shell.
 */
async function wordsOf({ line, }: { readonly line: string; },): Promise<string> {
  /**
   What the shell ran.
   */
  const result = await runAllowingFailure({
    command: 'bash',
    args: ['-c', `sudo() { printf '<%s>' "$@"; printf '\\n'; }\nps() { printf '<%s>' "$@"; printf '\\n'; }\n${line}`,],
  },);
  return result.exitCode === 0 ? result.stdout : `shell failed with ${String(result.exitCode,)}: ${result.stderr}`;
}

/**
 Runs the quoting cases with the real bash.

 @example
 ```ts
 await runCases();
 ```
 */
async function runCases(): Promise<void> {
  assert.equal(await wordsOf({ line: `  sudo cat x`, },), '<cat><x>\n',);
  /**
   The command lines for the hostile paths.
   */
  const commands = commandsOf({ lines: HOSTILE, },);
  for (const command of commands) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- Each command starts its own shell.
    const printed = await wordsOf({ line: command, },);
    assert.ok(printed.startsWith('<',),);
    assert.ok(printed.endsWith('>\n',),);
  }
  assert.equal(
    await wordsOf({ line: commands.find((line,) => line.startsWith('  sudo nft ',) && (!line.includes(' delete ',)),) ?? '', },),
    `<nft><${blockStatements({ interfaceName: INTERFACE_NAME, },)}>\n`,
  );
  assert.equal(
    await wordsOf({ line: commands.find((line,) => line.startsWith('  sudo mv ',),) ?? '', },),
    `<mv><${HOSTILE_STATE_PATH}><${HOSTILE_STATE_PATH}.damaged>\n`,
  );
  assert.equal(
    await wordsOf({ line: commands.find((line,) => line.includes(' watch-stop ',),) ?? '', },),
    `<${HOSTILE_COMPANION_PATH}><watch-stop><${INTERFACE_NAME}>\n`,
  );
  assert.equal(
    await wordsOf({ line: commands.find((line,) => line.startsWith('  sudo cat ',) && line.includes('watcher',),) ?? '', },),
    `<cat><${HOSTILE_STATE_PATH}.watcher.json>\n`,
  );
  assert.equal(
    await wordsOf({ line: commands.find((line,) => line.startsWith('  sudo rm ',),) ?? '', },),
    `<rm><--force><${HOSTILE_STATE_PATH}><${HOSTILE_STATE_PATH}.watcher.json>\n`,
  );

  console.log('wg-quicker manual step quoting integration passed',);
}

/**
 Shell absent from this computer's search path.
 */
const missing = await missingPrograms({ names: [NEEDED_SHELL,], },);
if (missing.length > 0)
  endWithMissingPrograms({
    what: 'manual step quoting',
    needed: [NEEDED_SHELL,],
    missing,
  },);
else
  await runCases();
