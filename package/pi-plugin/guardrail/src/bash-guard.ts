/**
 Bash command guardrails adopted from Claude Code guardrail.
 
 These guards run on every Bash tool call:
 `bun test` is refused because it reads no package task,
 a command that starts an interactive editor is refused because under this tool its call would never end,
 a mutating Git subcommand spelled as a path to the real Git binary is refused
 because that path skips the repository's Git wrapper,
 a deletion whose path the shell computes is refused,
 a here-document is refused because a line of its own text can end it and run the rest,
 and a slice-less `systemd-run --user` call gets `--slice=agent.slice` or is refused when that word cannot be placed without doubt.
 Read-only Git probes through the same path stay allowed.
 
 @module
 */

import {
  BUN_TEST_BAN_REASON,
  findLiteralRmPathsInCommand,
  hasNotUnderstoodShellSyntax,
  HERE_DOCUMENT_BAN_REASON,
  holdsHereDocument,
  invokesBunTest,
  invokesMutatingGitThroughRealGitPath,
  literalRmPathRefusal,
  NOT_UNDERSTOOD_SHELL_SYNTAX_BAN_REASON,
  REAL_GIT_MUTATION_BAN_REASON,
} from '@monochromatic-dev/agent-harness-shared-shell-command-analyzer/ts';
import {
  editorsACommandStarts,
  editorThatWaitsRefusal,
} from './editor-that-waits-in-command.ts';
import { systemdRunSliceRewrite, } from './systemd-run-slice.ts';
import {
  GUARDRAIL_NOT_BLOCKED,
  type GuardrailDecision,
} from './types.ts';
import { isRecord, } from './value.ts';

//region Types

/**
 Inputs for evaluating the Bash tool guards.
 */
type BashGuardCheck = {
  /**
   Pi Bash tool input, read defensively because it comes from a model.
   */
  readonly input: unknown;
  /**
   Whether the configured `bun test` guard is active; the editor guard and the real-Git guard have no off switch.
   */
  readonly blockBunTest?: boolean;
  /**
   Executable names that identify the real Git binary; tests inject them so fixtures need no host installation.
   */
  readonly realGitBasenames?: readonly string[];
  /**
   Working directory the command runs in, which a script file operand resolves against.
   */
  readonly cwd: string;
};

//endregion Types

//region Input narrowing

/**
 Returns whether a record carries a string `command`, so the guard can both read and
 rewrite the Bash tool input it was handed.

 @param value - record read defensively from external tool input

 @returns whether the record carries a writable string `command` property

 @example
 ```typescript
 isCommandRecord({ command: 'true' });
 ```
 */
function isCommandRecord(value: Readonly<Record<string, unknown>>,): value is { command: string } {
  return (typeof value.command) === 'string';
}

//endregion Input narrowing

//region Bash guard evaluation

/**
 Applies the Bash tool guards to a pi Bash tool input.
 
 The real-Git check resolves the host's real Git executable, so the answer is asynchronous.
 Ordering is the guards' precedence: `bun test` first, then the editor that would wait,
 then the absolute real-Git path, then a computed deletion path, then a here-document, then the `systemd-run` slice rule.
 
 @param input - pi Bash tool input
 
 @param blockBunTest - whether the configured `bun test` guard is active, defaulting to active
 
 @param realGitBasenames - executable names treated as the real Git binary, defaulting to the resolved install
 
 @returns block decision when a guard matches, otherwise {@link GUARDRAIL_NOT_BLOCKED}
 
 @example
 ```typescript
 await evaluateBashGuard({ input: { command: 'bun test' } });
 ```
 */
async function evaluateBashGuard({
  input,
  blockBunTest = true,
  realGitBasenames,
  cwd,
}: BashGuardCheck,): Promise<GuardrailDecision> {
  if ((!isRecord(input,)) || (!isCommandRecord(input,)))
    return GUARDRAIL_NOT_BLOCKED;

  /**
   Command read defensively from external tool input.
   */
  const { command, } = input;

  if (hasNotUnderstoodShellSyntax(command,)) {
    return {
      block: true,
      reason: NOT_UNDERSTOOD_SHELL_SYNTAX_BAN_REASON,
    };
  }

  if (blockBunTest && invokesBunTest(command,)) {
    return {
      block: true,
      reason: BUN_TEST_BAN_REASON,
    };
  }

  /**
   Interactive editors this command starts, whose calls under this tool would never end.
   */
  const editors = editorsACommandStarts(command,);
  if (editors.length > 0) {
    return {
      block: true,
      reason: editorThatWaitsRefusal({ editors, },),
    };
  }

  /**
   Whether the command mutates the repository by running the real Git binary as a path,
   which no Git wrapper on PATH can see.
   */
  const mutatesThroughRealGitPath = await invokesMutatingGitThroughRealGitPath({
    command,
    ...(realGitBasenames === undefined ? {} : { realGitBasenames, }),
  },);
  if (mutatesThroughRealGitPath) {
    return {
      block: true,
      reason: REAL_GIT_MUTATION_BAN_REASON,
    };
  }

  /**
   Command lines this call would run that delete a path they compute,
   including the script files it runs and the here-document bodies it writes.
   */
  const literalRmPathFindings = await findLiteralRmPathsInCommand({
    command,
    cwd,
  },);
  if (literalRmPathFindings.length > 0) {
    return {
      block: true,
      reason: literalRmPathRefusal({ findings: literalRmPathFindings, },),
    };
  }

  if (holdsHereDocument(command,)) {
    return {
      block: true,
      reason: HERE_DOCUMENT_BAN_REASON,
    };
  }

  /**
   Decision about slice-less `systemd-run --user` calls and the command with each slice added.
   */
  const sliceOutcome = systemdRunSliceRewrite({ command, },);
  if (sliceOutcome.kind === 'refused') {
    return {
      block: true,
      reason: sliceOutcome.reason,
    };
  }
  if (sliceOutcome.kind === 'rewritten')
    input.command = sliceOutcome.command;
  return GUARDRAIL_NOT_BLOCKED;
}

//endregion Bash guard evaluation

export { evaluateBashGuard, };
export type { BashGuardCheck, };
