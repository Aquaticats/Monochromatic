/**
 Codex Stop history for the active turn only. In 0.177.4 the paginated rollout
 carries HookPrompt items and their user-role copies. Older rollouts keep only
 the copies. Neither is human input, even though Codex sends the text to the
 model as a user message.
 
 @module
 */

import type { TurnFacts, } from './stop-host.ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import {
  collectToolEvidence,
  type Fields,
  fieldsOf,
  isFields,
} from './codex-tool-evidence.ts';
import {
  CONTINUATION_MARKER,
  TAIL_BYTES,
} from './continuation-depth.ts';
import { transcriptBatches, } from './transcript-batches.ts';

//region Feedback

/**
 Paired observations needed to tell progress after the latest forced continuation from earlier work.
 */
type Feedback = {
  readonly reason: string;
  readonly workedAfter: boolean;
};

/**
 The host generates a single attribute on the hook_prompt element, with the event in its run ID.
 */
const PROMPT_START = '<hook_prompt hook_run_id="stop:';

/**
 Only whole host fragments count. Quoting a prompt in other text is not feedback.
 */
const PROMPT_END = '</hook_prompt>';

/**
 Decode only the text of the host-generated element, never nested markup or arbitrary XML.

 @param part - single fragment in a user-role response item

 @returns host feedback or empty text for unrelated content
 */
function legacyReason(part: unknown,): string {
  if ((!isFields(part,)) || (part.type !== 'input_text')
    || ((typeof part.text) !== 'string'))
    return '';
  /**
   Codex's XML serialization escapes the text and preserves the hook run ID.
   */
  const { text, } = part;
  if ((!text.startsWith(PROMPT_START,)) || (!text.endsWith(PROMPT_END,)))
    return '';
  /**
   The first complete attribute ends the opening tag.
   */
  const start = text.indexOf(
    '">',
    PROMPT_START.length,
  );
  if (start === (-1))
    return '';
  return text.slice(
    start + '">'.length,
    -PROMPT_END.length,
  )
    .replaceAll(
    '&lt;',
    '<',
    )
    .replaceAll(
    '&gt;',
    '>',
    )
    .replaceAll(
    '&quot;',
    '"',
    )
    .replaceAll(
    '&apos;',
    "'",
    )
    .replaceAll(
    '&amp;',
    '&',
    );
}

/**
 Only a host call, never its output or reasoning, counts as doing work.

 @param type - response item kind

 @returns whether the assistant invoked a tool
 */
function isToolCall(type: unknown,): boolean {
  return (type === 'function_call') || (type === 'custom_tool_call')
    || (type === 'local_shell_call')
    || (type === 'web_search_call')
    || (type === 'image_generation_call')
    || (type === 'tool_search_call');
}

//endregion Feedback

//region Current turn

/**
 One newest-first scan. Keep only stop feedback and the evidence needed by the decision.

 @returns observer for one turn and its decision inputs
 */
function collectTurn(): {
  readonly observe: (input: {
    readonly row: Fields;
    readonly turnId: string
  }) => void;
  readonly facts: (mode: unknown) => TurnFacts;
} {
  /**
   Matching tool outcomes, never tool arguments or results in the returned state.
   */
  const tools = collectToolEvidence();

  /**
   Structured evidence takes priority whenever the rollout supplies it.
   */
  const structured: Feedback[] = [];

  /**
   The fallback for legacy rollouts.
   */
  const legacy: Feedback[] = [];

  /**
   Stop at real human input but keep looking for a matching turn start and its collaboration mode.
   */
  const state = {
    sawTool: false,
    reachedInput: false,
    steered: false,
  };

  /**
   Observe a structured host item. A user role alone is insufficient to identify new input.

   @param item - completed item in the current turn
   */
  function observeItem(item: Fields,): void {
    if (item.type === 'UserMessage') {
      state.steered = state.reachedInput;
      state.reachedInput = true;
      return;
    }
    if (state.reachedInput)
      return;
    if ((item.type === 'AgentMessage') && (item.delivery === 'async')
      && Array.isArray(item.questions,)
      && (item.questions
        .length
        > 0))
      tools.observeQuestion();
    if ((item.type !== 'HookPrompt') || (!Array.isArray(item.fragments,)))
      return;
    for (const fragment of item.fragments) {
      if (isFields(fragment,)
        && ((typeof fragment.text) === 'string')
        && ((typeof fragment.hookRunId) === 'string')
        && fragment.hookRunId
          .startsWith('stop:',))
        structured.push({
          reason: fragment.text,
          workedAfter: state.sawTool,
        },);
    }
  }

  /**
   Only events emitted by this turn can describe its user input or feedback.
   */
  function observe({
    row,
    turnId,
  }: {
    readonly row: Fields;
    readonly turnId: string
  },): void {
    /**
     The two rollout record families have different payloads.
     */
    const { payload, } = row;
    if (!isFields(payload,))
      return;
    if (row.type === 'event_msg') {
      if ((payload.type === 'item_completed') && (payload.turn_id === turnId)
        && isFields(payload.item,))
        observeItem(payload.item,);
      else if (payload.type === 'user_message')
        observeItem({ type: 'UserMessage', },);
      return;
    }
    if (state.reachedInput || (row.type !== 'response_item'))
      return;
    /**
     Some response items repeat their turn ID. Reject a different turn if present.
     */
    const metadata = payload.internal_chat_message_metadata_passthrough;
    if (isFields(metadata,) && ((typeof metadata.turn_id) === 'string')
      && (metadata.turn_id !== turnId))
      return;
    state.sawTool ||= isToolCall(payload.type,);
    tools.observe(payload,);
    if ((payload.type !== 'message') || (payload.role !== 'user')
      || (!Array.isArray(payload.content,)))
      return;
    for (const part of payload.content) {
      /**
       A real legacy prompt carries one such element per blocking handler.
       */
      const reason = legacyReason(part,);
      if (reason !== '')
        legacy.push({
          reason,
          workedAfter: state.sawTool,
        },);
    }
  }

  /**
   Only a matching task_started row allows a decision based on this turn.

   @param mode - collaboration mode from the start of this turn

   @returns effective mode, prior feedback, and progress in this turn
   */
  function facts(mode: unknown,): TurnFacts {
    /**
     Both formats describe the same feedback. Never sum the two counts.
     */
    const prompts = structured.length > 0 ? structured : legacy;
    /**
     Wording-only reminders count for deduplication but do not force a progress check.
     */
    const forced = prompts.filter(function automatic(prompt,) {
      return prompt.reason
        .includes(CONTINUATION_MARKER,);
    },);
    return {
      ...tools.facts(),
      plan: mode === 'plan',
      unavailable: (mode !== 'default') && (mode !== 'plan'),
      retryEvidence: state.steered || (prompts.length > 0),
      worked: forced[0]
        ?.workedAfter
        ?? true,
      depth: forced.length,
      previousReminders: prompts.map(function text(prompt,) { return prompt.reason; },),
    };
  }
  return {
    observe,
    facts,
  };
}

//endregion Current turn

/**
 Ignore other turns, missing transcripts and unknown versions. A retry without
 matching feedback must not restart the block count.
 
 @param path - rollout supplied by the Codex host, empty in ephemeral sessions
 
 @param turnId - exact ID carried on the Stop payload
 
 @returns evidence from this prompt or an explicit unknown state

 @example
 ```ts
 const turn = await readCodexTurn({ path, turnId });
 ```
 */
export async function readCodexTurn({
  path,
  turnId,
}: {
  readonly path: string;
  readonly turnId: string;
},): Promise<TurnFacts> {
  /**
   No transcript means no way to establish the current collaboration mode.
   */
  const unavailable = collectTurn()
    .facts('unknown',);
  if ((path === '') || (turnId === ''))
    return unavailable;
  /**
   This state is discarded if the current turn cannot be identified.
   */
  const turn = collectTurn();
  try {
    for await (const batch of transcriptBatches({
      path,
      chunkBytes: TAIL_BYTES,
    },)) {
      for (const line of batch.newestFirst) {
        /**
         Only the two host record families carry stop evidence.
         */
        const row = fieldsOf(line,);
        /**
         A different start belongs to another turn, even if its hook text happens to match.
         */
        const { payload, } = row;
        if ((row.type === 'event_msg') && isFields(payload,)
          && (payload.type === 'task_started'))
          return payload.turn_id === turnId ? turn.facts(payload.collaboration_mode_kind,) : unavailable;
        turn.observe({
          row,
          turnId,
        },);
      }
    }
  }
  catch (error) {
    tagged({ tag: readCodexTurn.name, },)
      .warn(`Could not read the current Codex turn: ${String(error,)}`,);
  }
  return unavailable;
}
