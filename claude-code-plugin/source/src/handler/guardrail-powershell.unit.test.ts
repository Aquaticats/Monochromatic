/**
 Tests for the guardrail on Claude Code's PowerShell tool.
 
 Each case names the check or the PowerShell 7 syntax it covers,
 so a passing run can be compared against the checks the Bash call gets.
 
 @module
 */

import { dirname, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { resolveRealGit, } from '@monochromatic-dev/git-executable-core/ts';
import type { PreToolUseInput, } from '@monochromatic-dev/claude-code-plugin-hook-type/ts';

import {
  guardrailHandler,
  type GuardrailOutput,
} from './guardrail.ts';

//region Event builders

/**
 Builds a synthetic PowerShell PreToolUse event.
 
 @param command - PowerShell command that the tool would execute
 
 @param cwd - working folder the call runs in
 
 @returns event object that satisfies {@link PreToolUseInput}
 
 @example
 ```ts
 makePowerShellEvent('Get-ChildItem', '/tmp/cwd');
 ```
 */
function makePowerShellEvent(
  command: string,
  cwd = '/tmp/cwd',
): PreToolUseInput {
  return {
    hook_event_name: 'PreToolUse',
    session_id: 'session-test',
    transcript_path: '/tmp/transcript.jsonl',
    cwd,
    permission_mode: 'default',
    tool_name: 'PowerShell',
    tool_input: { command, },
    tool_use_id: 'tool-use-test',
  };
}

//endregion Event builders

//region Expectations

/**
 Returns whether the handler output is a deny response.
 
 @param output - value returned by {@link guardrailHandler}
 
 @returns `true` when `output` carries a deny decision
 */
function isDeny(output: GuardrailOutput,): boolean {
  return ('hookSpecificOutput' in output)
    && (output.hookSpecificOutput.permissionDecision === 'deny');
}

/**
 Reads the text the agent receives for an allowed call.
 
 @param output - value returned by {@link guardrailHandler}
 
 @returns additional context text, or empty text when there is none
 */
function additionalContextOf(output: GuardrailOutput,): string {
  if (!('hookSpecificOutput' in output))
    return '';
  return output.hookSpecificOutput.additionalContext ?? '';
}

/**
 Wraps one path in PowerShell single quotes.
 
 @param value - path to quote
 
 @returns the path as one literal PowerShell word
 */
function quotePowerShellLiteral(value: string,): string {
  return `'${value.replaceAll('\'', '\'\'',)}'`;
}

//endregion Expectations

await describe({
  name: 'guardrail on PowerShell calls',
  children: [
    describe({
      name: 'PowerShell: bun test blocking',
      children: [
        it({
          name: 'denies a bun test call',
          fn: async function testDeniesBunTest(): Promise<void> {
            /**
             Answer to the PowerShell call.
             */
            const result = await guardrailHandler(makePowerShellEvent('bun test',),);
            expect(isDeny(result,),).toBe(true,);
            expect(JSON.stringify(result,),).toContain('bun test',);
          },
        },),
        it({
          name: 'denies a bun test call reached through the call operator',
          fn: async function testDeniesCalledBunTest(): Promise<void> {
            /**
             Answer to the PowerShell call.
             */
            const result = await guardrailHandler(
              makePowerShellEvent('& bun test src/foo.unit.test.ts',),
            );
            expect(isDeny(result,),).toBe(true,);
          },
        },),
        it({
          name: 'allows an ordinary bun build call',
          fn: async function testAllowsBunBuild(): Promise<void> {
            /**
             Answer to the PowerShell call.
             */
            const result = await guardrailHandler(makePowerShellEvent('bun build',),);
            expect(isDeny(result,),).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: 'PowerShell: process-name wait loop blocking',
      children: [
        it({
          name: 'denies pgrep inside a PowerShell while loop',
          fn: async function testDeniesPgrepLoop(): Promise<void> {
            /**
             Answer to the PowerShell call.
             */
            const result = await guardrailHandler(
              makePowerShellEvent('while ($true) { pgrep -f build; Start-Sleep 1 }',),
            );
            expect(isDeny(result,),).toBe(true,);
          },
        },),
        it({
          name: 'allows a straight-line pgrep call',
          fn: async function testAllowsStraightPgrep(): Promise<void> {
            /**
             Answer to the PowerShell call.
             */
            const result = await guardrailHandler(
              makePowerShellEvent('pgrep -af build',),
            );
            expect(isDeny(result,),).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: 'PowerShell: real-Git mutation blocking',
      children: [
        it({
          name: 'denies a commit through the resolved real-Git path',
          fn: async function testDeniesRealGitCommit(): Promise<void> {
            /**
             Real Git this host exposes, quoted as a PowerShell literal.
             */
            const realGit = quotePowerShellLiteral(await resolveRealGit(),);
            /**
             Answer to the PowerShell call.
             */
            const result = await guardrailHandler(
              makePowerShellEvent(`& ${realGit} commit -m x`,),
            );
            expect(isDeny(result,),).toBe(true,);
            expect(JSON.stringify(result,),).toContain('git -C <repository-root>',);
          },
        },),
        it({
          name: 'denies a git commit after a PATH assignment naming the real-Git folder',
          fn: async function testDeniesPathAssignment(): Promise<void> {
            /**
             Folder holding the real Git executable.
             */
            const realGitFolder = dirname(await resolveRealGit(),);
            /**
             Answer to the PowerShell call.
             */
            const result = await guardrailHandler(
              makePowerShellEvent(
                `$env:PATH = ${quotePowerShellLiteral(realGitFolder,)}; git commit -m x`,
              ),
            );
            expect(isDeny(result,),).toBe(true,);
          },
        },),
        it({
          name: 'allows a read-only status through the real-Git path',
          fn: async function testAllowsRealGitStatus(): Promise<void> {
            /**
             Real Git this host exposes, quoted as a PowerShell literal.
             */
            const realGit = quotePowerShellLiteral(await resolveRealGit(),);
            /**
             Answer to the PowerShell call.
             */
            const result = await guardrailHandler(
              makePowerShellEvent(`& ${realGit} status --short`,),
            );
            expect(isDeny(result,),).toBe(false,);
          },
        },),
        it({
          name: 'allows a commit through the wrapper git word',
          fn: async function testAllowsWrapperGit(): Promise<void> {
            /**
             Answer to the PowerShell call.
             */
            const result = await guardrailHandler(
              makePowerShellEvent('git -C /repo commit -m x',),
            );
            expect(isDeny(result,),).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: 'PowerShell: literal deletion path blocking',
      children: [
        it({
          name: 'denies Remove-Item whose path is a variable',
          fn: async function testDeniesRemoveItemVariable(): Promise<void> {
            /**
             Answer to the PowerShell call.
             */
            const result = await guardrailHandler(
              makePowerShellEvent('Remove-Item -Recurse -Force $target',),
            );
            expect(isDeny(result,),).toBe(true,);
            expect(JSON.stringify(result,),).toContain('$target',);
          },
        },),
        it({
          name: 'denies the rm alias whose path is a variable',
          fn: async function testDeniesRmAliasVariable(): Promise<void> {
            /**
             Answer to the PowerShell call.
             */
            const result = await guardrailHandler(
              makePowerShellEvent('rm -Recurse $target',),
            );
            expect(isDeny(result,),).toBe(true,);
          },
        },),
        it({
          name: 'denies deletion of paths another command supplies through the pipeline',
          fn: async function testDeniesPipelineDeletion(): Promise<void> {
            /**
             Answer to the PowerShell call.
             */
            const result = await guardrailHandler(
              makePowerShellEvent('Get-ChildItem . | Remove-Item -Recurse',),
            );
            expect(isDeny(result,),).toBe(true,);
            expect(JSON.stringify(result,),).toContain('another program supplies the paths',);
          },
        },),
        it({
          name: 'denies deletion whose target is the filesystem root',
          fn: async function testDeniesRootDeletion(): Promise<void> {
            /**
             Answer to the PowerShell call.
             */
            const result = await guardrailHandler(
              makePowerShellEvent('Remove-Item -Recurse -Force /',),
            );
            expect(isDeny(result,),).toBe(true,);
            expect(JSON.stringify(result,),).toContain('the filesystem root',);
          },
        },),
        it({
          name: 'allows deletion that writes its path literally',
          fn: async function testAllowsLiteralDeletion(): Promise<void> {
            /**
             Answer to the PowerShell call.
             */
            const result = await guardrailHandler(
              makePowerShellEvent('Remove-Item -Recurse -Force ./build',),
            );
            expect(isDeny(result,),).toBe(false,);
          },
        },),
        it({
          name: 'allows a single-quoted path, which PowerShell copies',
          fn: async function testAllowsSingleQuotedPath(): Promise<void> {
            /**
             Answer to the PowerShell call.
             */
            const result = await guardrailHandler(
              makePowerShellEvent('Remove-Item -Recurse -Force \'$target\'',),
            );
            expect(isDeny(result,),).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: 'PowerShell: here-strings and commands the reader cannot read',
      children: [
        it({
          name: 'allows a here-string that holds a deletion as text',
          fn: async function testAllowsHereString(): Promise<void> {
            /**
             PowerShell assignment whose here-string body is text only.
             */
            const command = "$text = @'\nRemove-Item -Recurse $target\n'@\nWrite-Output $text";
            /**
             Answer to the PowerShell call.
             */
            const result = await guardrailHandler(makePowerShellEvent(command,),);
            expect(isDeny(result,),).toBe(false,);
            expect(additionalContextOf(result,),).toBe('',);
          },
        },),
        it({
          name: 'lets a command whose name is computed go on with a sentence for the agent',
          fn: async function testAllowsComputedCommandName(): Promise<void> {
            /**
             Answer to the PowerShell call.
             */
            const result = await guardrailHandler(
              makePowerShellEvent('& $command commit -m x',),
            );
            expect(isDeny(result,),).toBe(false,);
            expect(additionalContextOf(result,),).toContain('could not read',);
          },
        },),
        it({
          name: 'lets a command with an unterminated string go on with a sentence for the agent',
          fn: async function testAllowsUnterminatedString(): Promise<void> {
            /**
             Answer to the PowerShell call.
             */
            const result = await guardrailHandler(
              makePowerShellEvent('Remove-Item "$target',),
            );
            expect(isDeny(result,),).toBe(false,);
            expect(additionalContextOf(result,),).toContain('could not read',);
          },
        },),
      ],
    },),
  ],
},);
