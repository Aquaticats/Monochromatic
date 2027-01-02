/**
 The guardrail and Bash output filter entries, used by their command shims and the standing service.

 One definition per entry keeps the parser, judge, writer, bound and deadline answer the same
 whichever way Claude Code starts it.

 @module
 */

import type {
  BashToolInput,
  PostToolUseInput,
  PreToolUseInput,
  PreToolUseOutput,
  SessionStartInput,
} from '@monochromatic-dev/claude-code-plugin-hook-type/ts';

import {
  bashOutputFilterHandler,
  bashOutputFilterParser,
  bashOutputFilterWriter,
  type BashOutputFilterOutput,
} from '../handler/bash-output-filter/index.ts';
import {
  guardrailParser,
  guardrailWriter,
  type GuardrailOutput,
} from '../handler/guardrail.ts';
import { guardrailWithHeavyWorkNote, } from '../handler/guardrail-with-heavy-work-note.ts';
import type { HookPluginDefinition, } from './handler-runtime.ts';

/**
 Input the Bash output filter entry accepts: the three hook events its manifest registers.
 */
type BashOutputFilterInput = SessionStartInput | PreToolUseInput | PostToolUseInput;

/**
 The guardrail entry: judges a tool call before Claude Code runs it, and refuses when its bound ends first.

 @example
 ```ts
 await runHookPlugin(GUARDRAIL_HOOK);
 ```
 */
const GUARDRAIL_HOOK: HookPluginDefinition<PreToolUseInput, GuardrailOutput> = {
  name: 'guardrail',
  deadlineAnswer: function guardrailDeadlineAnswer({ deadlineMs, },): GuardrailOutput {
    return {
      hookSpecificOutput: {
        hookEventName: 'PreToolUse',
        permissionDecision: 'deny',
        permissionDecisionReason: `guardrail met its ${String(deadlineMs,)} ms bound before it finished judging this call, so the call was refused and did not run. Run the call again.`,
      },
    };
  },
  parser: guardrailParser,
  handler: guardrailWithHeavyWorkNote,
  writer: guardrailWriter,
};

/**
 The Bash output filter entry: warns at startup, times foreground calls and filters finished output.

 @example
 ```ts
 await runHookPlugin(BASH_OUTPUT_FILTER_HOOK);
 ```
 */
const BASH_OUTPUT_FILTER_HOOK: HookPluginDefinition<BashOutputFilterInput, BashOutputFilterOutput> = {
  name: 'bash-output-filter',
  parser: bashOutputFilterParser,
  handler: bashOutputFilterHandler,
  writer: bashOutputFilterWriter,
};

export type { BashOutputFilterInput, };

export {
  BASH_OUTPUT_FILTER_HOOK,
  GUARDRAIL_HOOK,
};
