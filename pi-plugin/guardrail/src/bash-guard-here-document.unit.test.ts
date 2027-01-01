/**
 Tests for the pi guardrail decision that refuses a command holding a here-document.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { HERE_DOCUMENT_BAN_REASON, } from '@monochromatic-dev/agent-harness-shared-shell-command-analyzer/ts';
import {
  evaluateBashGuard,
  GUARDRAIL_NOT_BLOCKED,
} from '../dist/final/node/index.mjs';

/**
 Options that keep every fixture command independent of the host and of the caller's working folder.
 */
const FIXTURE_OPTIONS = {
  realGitBasenames: ['git',],
  cwd: scratchRoot(),
};

await describe({
  name: 'a command that holds a here-document',
  children: [
    ...[
      "cat > notes.txt <<'EOF'\ntext\nEOF",
      "cat <<'EOF'\nvim notes.txt\nEOF",
      'git commit --message "$(cat <<\'EOF\'\nsubject\nEOF\n)"',
      "cat > cases.txt <<'EOF'\ncat <<EOF\nEOF\nprintf runs\necho (printf y)\nEOF",
    ].map(function refusedCase(command,) {
      return it({
        name: `refuses ${JSON.stringify(command,)}`,
        fn: async function testRefused() {
          expect(await evaluateBashGuard({ input: { command, }, ...FIXTURE_OPTIONS, },),).toEqual({
            block: true,
            reason: HERE_DOCUMENT_BAN_REASON,
          },);
        },
      },);
    },),
    ...[
      'cat <<< "text"',
      'echo $((1 << 2))',
      'git commit --message "teach the parser <<EOF"',
    ].map(function allowedCase(command,) {
      return it({
        name: `allows ${JSON.stringify(command,)}`,
        fn: async function testAllowed() {
          expect(await evaluateBashGuard({ input: { command, }, ...FIXTURE_OPTIONS, },),).toBe(GUARDRAIL_NOT_BLOCKED,);
        },
      },);
    },),
  ],
},);
