/**
 Tests for pi guardrail's rewrite of slice-less `systemd-run --user` calls and its refusals
 where the slice cannot be placed without doubt.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  evaluateBashGuard,
  GUARDRAIL_NOT_BLOCKED,
  SLICE_WORD,
} from '../dist/final/node/index.mjs';

//region Fixtures

/**
 Executable name that marks a path word as the real Git binary, injected so no host Git is involved.
 */
const FIXTURE_REAL_GIT_BASENAME = 'git';

/**
 Options that keep every fixture command independent of the host and the working folder.
 */
const FIXTURE_OPTIONS = {
  realGitBasenames: [FIXTURE_REAL_GIT_BASENAME,],
  cwd: scratchRoot(),
};

/**
 One command the guard rewrites and the text it leaves.
 */
type RewriteFixture = {
  /**
   What the command shape is, named in the test.
   */
  readonly label: string;
  /**
   Command handed to the guard.
   */
  readonly command: string;
  /**
   Command the guard leaves in the tool input.
   */
  readonly expected: string;
};

/**
 One command the guard leaves exactly as written.
 */
type UnchangedFixture = {
  /**
   What the command shape is, named in the test.
   */
  readonly label: string;
  /**
   Command handed to the guard.
   */
  readonly command: string;
};

/**
 One command the guard refuses because it cannot place the slice without doubt.
 */
type RefusedFixture = {
  /**
   What the command shape is, named in the test.
   */
  readonly label: string;
  /**
   Command handed to the guard.
   */
  readonly command: string;
};

//endregion Fixtures

//region Cases

const REWRITTEN_COMMANDS: readonly RewriteFixture[] = [
  {
    label: 'a plain scope call',
    command: 'systemd-run --user --scope -- true',
    expected: `systemd-run ${SLICE_WORD} --user --scope -- true`,
  },
  {
    label: 'a service call with no scope separator',
    command: 'systemd-run --user --unit=work -- sleep 10',
    expected: `systemd-run ${SLICE_WORD} --user --unit=work -- sleep 10`,
  },
  {
    label: 'options in another order',
    command: 'systemd-run --scope --quiet --user -- true',
    expected: `systemd-run ${SLICE_WORD} --scope --quiet --user -- true`,
  },
  {
    label: 'a quoted program word, quoted option and variable argument',
    command: '"systemd-run" "--user" -- echo "hello $NAME"',
    expected: `"systemd-run" ${SLICE_WORD} "--user" -- echo "hello $NAME"`,
  },
  {
    label: 'variables in option values and arguments',
    command: 'systemd-run --user --unit="$UNIT" --setenv="FOO=$BAR" -- echo "$HOME"',
    expected: `systemd-run ${SLICE_WORD} --user --unit="$UNIT" --setenv="FOO=$BAR" -- echo "$HOME"`,
  },
  {
    label: 'a variable argument behind the option terminator',
    command: 'systemd-run --user -- $CMD',
    expected: `systemd-run ${SLICE_WORD} --user -- $CMD`,
  },
  {
    label: 'a --slice that belongs to the command word',
    command: 'systemd-run --user -- echo --slice=agent-work.slice',
    expected: `systemd-run ${SLICE_WORD} --user -- echo --slice=agent-work.slice`,
  },
  {
    label: 'a --slice that belongs to the command after a unit option takes the next word',
    command: 'systemd-run --user --unit --slice -- true',
    expected: `systemd-run ${SLICE_WORD} --user --unit --slice -- true`,
  },
  {
    label: 'several calls on one line',
    command: 'systemd-run --user a && systemd-run --user b',
    expected: `systemd-run ${SLICE_WORD} --user a && systemd-run ${SLICE_WORD} --user b`,
  },
  {
    label: 'a call reached through env',
    command: 'env FOO=1 systemd-run --user -- true',
    expected: `env FOO=1 systemd-run ${SLICE_WORD} --user -- true`,
  },
  {
    label: 'a call reached through an absolute path',
    command: '/usr/bin/systemd-run --user -- true',
    expected: `/usr/bin/systemd-run ${SLICE_WORD} --user -- true`,
  },
  {
    label: 'a call reached through env and an absolute path',
    command: 'env -i /usr/bin/systemd-run --user -- true',
    expected: `env -i /usr/bin/systemd-run ${SLICE_WORD} --user -- true`,
  },
  {
    label: 'a call whose last scope option is --user',
    command: 'systemd-run --system --user -- true',
    expected: `systemd-run ${SLICE_WORD} --system --user -- true`,
  },
  {
    label: 'a call inside a command substitution',
    command: 'echo "$(systemd-run --user hi)"',
    expected: `echo "$(systemd-run ${SLICE_WORD} --user hi)"`,
  },
  {
    label: 'a call with an attached property that does not name a slice',
    command: 'systemd-run --user --property=Description=work -- true',
    expected: `systemd-run ${SLICE_WORD} --user --property=Description=work -- true`,
  },
  {
    label: 'a call with a separate property that does not name a slice',
    command: 'systemd-run --user -p Description=work -- true',
    expected: `systemd-run ${SLICE_WORD} --user -p Description=work -- true`,
  },
  {
    label: 'several calls where only one names a slice',
    command: 'systemd-run --user --slice=custom.slice a && systemd-run --user b',
    expected: `systemd-run --user --slice=custom.slice a && systemd-run ${SLICE_WORD} --user b`,
  },
];

const UNCHANGED_COMMANDS: readonly UnchangedFixture[] = [
  { label: 'a call that names a slice', command: 'systemd-run --user --slice=agent-work.slice -- true', },
  {
    label: 'a call that names a slice after other options',
    command: 'systemd-run --user --scope --unit=x --slice=agent-work.slice -- true',
  },
  {
    label: 'a call that names a slice as a separate value',
    command: 'systemd-run --user --slice "custom.slice" -- true',
  },
  {
    label: 'a call that names a slice with a variable',
    command: 'systemd-run --user --slice="$SLICE" -- true',
  },
  { label: 'a call that inherits the slice', command: 'systemd-run --user --slice-inherit -- true', },
  {
    label: 'a call with an attached property that names a slice',
    command: 'systemd-run --user --property=Slice=agent-work.slice -- true',
  },
  {
    label: 'a call with a separate property that names a slice',
    command: 'systemd-run --user --property Slice=agent-work.slice -- true',
  },
  {
    label: 'a call with a short property that names a slice',
    command: 'systemd-run --user -pSlice=agent-work.slice -- true',
  },
  {
    label: 'a call whose property slices with a variable value',
    command: 'systemd-run --user --property="Slice=$SLICE" -- true',
  },
  {
    label: 'a non-user call whose property name is a variable',
    command: 'systemd-run --system --property "$PROP" -- true',
  },
  {
    label: 'a call that only prints help',
    command: 'systemd-run --user --help',
  },
  {
    label: 'a sliced call reached through env',
    command: 'env FOO=1 systemd-run --user --slice=custom.slice -- true',
  },
  {
    label: 'a sliced call reached through an absolute path',
    command: '/usr/bin/systemd-run --user --slice=custom.slice -- true',
  },
  { label: 'a call that is not --user', command: 'systemd-run --scope -- true', },
  { label: 'a call whose last scope option is --system', command: 'systemd-run --user --system -- true', },
  { label: 'a mention of systemd-run in double quotes', command: 'echo "systemd-run --user --scope -- true"', },
  { label: 'a mention of systemd-run in single quotes', command: String.raw`printf '%s\n' 'systemd-run --user x'`, },
  { label: 'a mention of systemd-run in a commit message', command: 'git commit --message "fix systemd-run --user"', },
  { label: 'a mention of systemd-run in a shell string that only prints', command: "bash -c 'echo \"systemd-run --user hi\"'", },
  { label: 'a command that names no systemd-run', command: 'true', },
];

const REFUSED_COMMANDS: readonly RefusedFixture[] = [
  { label: 'a command that does not parse', command: 'systemd-run --user echo "unterminated', },
  { label: 'a dynamic option word', command: 'systemd-run --user $OPTS -- true', },
  { label: 'a dynamic quoted command word', command: 'systemd-run --user "$CMD"', },
  { label: 'an option outside the systemd-run table', command: 'systemd-run --user --not-an-option x', },
  { label: 'a call inside a bash -c string', command: "bash -c 'systemd-run --user echo hi'", },
  { label: 'a call inside an eval string', command: 'eval "systemd-run --user echo hi"', },
  {
    label: 'a user call whose long property name is a variable',
    command: 'systemd-run --user --property "$PROP" -- true',
  },
  {
    label: 'a user call whose short property name is a variable',
    command: 'systemd-run --user -p "$PROP" -- true',
  },
  {
    label: 'a user call whose property name is a command substitution',
    command: 'systemd-run --user --property="$(emit-property)" -- true',
  },
];

//endregion Cases

//region Assertions

/**
 Runs one Bash input through the guard and returns the decision with the input it was given.
 
 @param command - shell command fixture
 
 @returns decision and the input object after the guard ran
 
 @example
 ```typescript
 await guardOn({ command: 'systemd-run --user -- true' });
 ```
 */
async function guardOn({ command, }: { readonly command: string; },) {
  /**
   Mutable tool input the guard may rewrite.
   */
  const input = { command, };
  /**
   Decision the guard returned.
   */
  const decision = await evaluateBashGuard({
    input,
    ...FIXTURE_OPTIONS,
  },);
  return { decision, input, };
}

//endregion Assertions

await describe({
  name: 'systemd-run slice guard',
  children: [
    describe({
      name: 'rewrites slice-less --user calls',
      children: REWRITTEN_COMMANDS.map(function rewriteCase(fixture,) {
        return it({
          name: `adds the slice to ${fixture.label}`,
          fn: async function testRewrite() {
            /**
             What the guard left in the input and decided.
             */
            const { decision, input, } = await guardOn({ command: fixture.command, },);
            expect(decision,).toBe(GUARDRAIL_NOT_BLOCKED,);
            expect(input.command,).toBe(fixture.expected,);
          },
        },);
      },),
    },),
    describe({
      name: 'leaves every other call and string mention as written',
      children: UNCHANGED_COMMANDS.map(function unchangedCase(fixture,) {
        return it({
          name: `leaves ${fixture.label}`,
          fn: async function testUnchanged() {
            /**
             What the guard left in the input and decided.
             */
            const { decision, input, } = await guardOn({ command: fixture.command, },);
            expect(decision,).toBe(GUARDRAIL_NOT_BLOCKED,);
            expect(input.command,).toBe(fixture.command,);
          },
        },);
      },),
    },),
    describe({
      name: 'refuses where the slice cannot be placed without doubt',
      children: REFUSED_COMMANDS.map(function refusedCase(fixture,) {
        return it({
          name: `refuses ${fixture.label}`,
          fn: async function testRefused() {
            /**
             What the guard left in the input and decided.
             */
            const { decision, input, } = await guardOn({ command: fixture.command, },);
            if ((typeof decision) === 'symbol')
              throw new Error(`Expected ${JSON.stringify(fixture.command,)} to be refused`,);
            expect(decision.block,).toBe(true,);
            expect(decision.reason.startsWith('Blocked:'),).toBe(true,);
            expect(decision.reason.includes(`\`${SLICE_WORD}\``,),).toBe(true,);
            expect(decision.reason.includes(`systemd-run --user ${SLICE_WORD} -- <command>`,),).toBe(true,);
            expect(input.command,).toBe(fixture.command,);
          },
        },);
      },),
    },),
  ],
},);
