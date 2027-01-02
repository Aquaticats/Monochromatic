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
  bashOutputFilterHandlerWithSettings,
  bashOutputFilterParser,
  type BashOutputFilterOutput,
} from '../handler/bash-output-filter/index.ts';
import {
  guardrailParser,
  type GuardrailOutput,
} from '../handler/guardrail.ts';
import { guardrailWithHeavyWorkNote, } from '../handler/guardrail-with-heavy-work-note.ts';
import {
  BASH_OUTPUT_FILTER_ENTRY_METADATA,
  GUARDRAIL_ENTRY_METADATA,
} from './hook-entry-metadata.ts';
import type { ReadonlyDeep, } from 'type-fest';

import type { HookPluginDefinition, } from '../runtime/handler-runtime.ts';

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
  ...GUARDRAIL_ENTRY_METADATA,
  parser: guardrailParser,
  handler: guardrailWithHeavyWorkNote,
};

/**
 The Bash output filter entry: warns at startup, times foreground calls and filters finished output.

 @example
 ```ts
 await runHookPlugin(BASH_OUTPUT_FILTER_HOOK);
 ```
 */
const BASH_OUTPUT_FILTER_HOOK: HookPluginDefinition<BashOutputFilterInput, BashOutputFilterOutput> = {
  ...BASH_OUTPUT_FILTER_ENTRY_METADATA,
  parser: bashOutputFilterParser,
  handler: function handleBashOutputFilter(
    event: ReadonlyDeep<BashOutputFilterInput>,
    settings?: Readonly<NodeJS.ProcessEnv>,
  ) {
    return bashOutputFilterHandlerWithSettings({
      event,
      env: settings ?? process.env,
    },);
  },
};

export type { BashOutputFilterInput, };

export {
  BASH_OUTPUT_FILTER_HOOK,
  GUARDRAIL_HOOK,
};
