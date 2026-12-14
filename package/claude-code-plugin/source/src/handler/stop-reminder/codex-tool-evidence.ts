/**
 Recover checklist and question evidence from Codex responses. The rollout is
 read backwards, so a result is seen before the call that gives it meaning.
 Only matching calls can use a result. Arbitrary tool output is not feedback.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';
import type { TaskListState, } from './continuation-tasks.ts';

//region Reading untrusted row contents

/** An object at a JSON boundary. Nested fields are narrowed only where used. */
export type Fields = Readonly<Record<string, unknown>>;

/** Guard arrays and scalar JSON before looking for named properties. */
export function isFields(value: unknown,): value is Fields {
  return (typeof value === 'object') && (value !== null) && !Array.isArray(value,);
}

/** Optional nested JSON appears in both function arguments and their returned text. */
export function fieldsOf(text: string,): Fields {
  if (!text.trimStart().startsWith('{',))
    return {};
  try {
    /** Never allow a parse assertion to turn a partial file into a trusted object. */
    const parsed: unknown = JSON.parse(text,);
    return isFields(parsed,) ? parsed : {};
  }
  catch (error) {
    tagged({ tag: fieldsOf.name, },).debug(`Ignoring unreadable JSON in the rollout: ${String(error,)}`,);
    return {};
  }
}

/** Only an explicit plan accepted by the host supplies task evidence. */
function checklist(argumentsText: unknown,): TaskListState {
  if (typeof argumentsText !== 'string')
    return 'no-task-list';
  /** Plan entries contain a step and a pending, in_progress or completed status. */
  const { plan, } = fieldsOf(argumentsText,);
  if (!Array.isArray(plan,) || (plan.length === 0))
    return 'no-task-list';
  return plan.some(function openStep(step: unknown,) {
    return isFields(step,) && ((step.status === 'pending') || (step.status === 'in_progress'));
  },) ? 'work-remains' : 'all-finished';
}

//endregion Reading untrusted row contents

//region Match host confirmations

/** Distinguish an answer from a delivered prompt and a prompt that closed without an answer. */
type Question = 'none' | 'answered' | 'open' | 'unanswered';

/** Retain just the state needed for a possible matching call. */
type Result = Question | 'plan-updated';

/** Recognize the tool result format, without retaining typed answers. */
function resultOf(text: unknown,): Result {
  if (text === 'Plan updated')
    return 'plan-updated';
  if (typeof text !== 'string')
    return 'none';
  if (text === 'request_user_input was cancelled before receiving a response')
    return 'unanswered';
  /** An async tool acknowledges delivery. A synchronous tool returns the actual answer map. */
  const { accepted, answers, } = fieldsOf(text,);
  if (accepted === true)
    return 'open';
  if (!isFields(answers,))
    return 'none';
  return Object.values(answers,).some(function answered(answer,) {
    return isFields(answer,) && Array.isArray(answer.answers,) && (answer.answers.length > 0);
  },) ? 'answered' : 'unanswered';
}

/** A Code Mode cell can return several text blocks. Only its final question result matters. */
function codeResult(output: unknown,): Result {
  if (!Array.isArray(output,))
    return 'none';
  for (const part of output.toReversed()) {
    if (isFields(part,) && (part.type === 'input_text')) {
      /** The script receipt has no question result. */
      const result = resultOf(part.text,);
      if ((result === 'answered') || (result === 'unanswered'))
        return result;
    }
  }
  return 'none';
}

/** A recognized call must own the question evidence being consumed. */
function isQuestionCall(call: Fields,): boolean {
  if (call.type === 'custom_tool_call') {
    return (call.name === 'exec') && (typeof call.input === 'string')
      && call.input.includes('tools.message_user__request_user_input(',);
  }
  return ((call.name === 'request_user_input') || (call.name === 'request_user_input_async'))
    && ((call.namespace === 'message_user') || (call.namespace === 'functions') || (call.namespace === undefined));
}

/** Paired results are discarded immediately, including results from unrelated tools. */
export class CodexToolEvidence {
  /** Only unpaired results of interest to a reverse scan. */
  readonly #results = new Map<string, Result>();

  /** The latest confirmed question status wins in a backwards scan. */
  #question: Question = 'none';

  /** A later successful update replaces the entire earlier checklist. */
  #tasks?: TaskListState;

  /** The new history format records a delivered async question directly on the assistant item. */
  observeQuestion(): void {
    if (this.#question === 'none')
      this.#question = 'open';
  }

  /** Match a result to a call ID, excluding payloads that only quote a tool name. */
  observe(item: Fields,): void {
    /** Result pairing never depends on the contents of a user message. */
    const id = item.call_id;
    if (typeof id !== 'string')
      return;
    if ((item.type === 'function_call_output') || (item.type === 'custom_tool_call_output')) {
      /** Decode only the host envelope, never a line of assistant prose. */
      const result = item.type === 'function_call_output' ? resultOf(item.output,) : codeResult(item.output,);
      if (result !== 'none')
        this.#results.set(id, result,);
      return;
    }
    if ((item.type !== 'function_call') && (item.type !== 'custom_tool_call'))
      return;
    /** The tool that produced this result is known only now. */
    const result = this.#results.get(id,);
    this.#results.delete(id,);
    if ((result === 'plan-updated') && (item.name === 'update_plan') && (item.namespace === undefined)) {
      this.#tasks ??= checklist(item.arguments,);
      return;
    }
    if ((result !== undefined) && (result !== 'plan-updated') && (this.#question === 'none') && isQuestionCall(item,))
      this.#question = result;
  }

  /** Confirmed evidence for the shared stop policy. */
  get facts(): {
    readonly tasks: TaskListState;
    readonly questionOpen: boolean;
    readonly questionClosedUnanswered: boolean;
  } {
    return {
      tasks: this.#tasks ?? 'no-task-list',
      questionOpen: this.#question === 'open',
      questionClosedUnanswered: this.#question === 'unanswered',
    };
  }
}

//endregion Match host confirmations
