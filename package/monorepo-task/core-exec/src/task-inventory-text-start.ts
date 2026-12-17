/**
 Classifies how a mise task starts: argv words, shell text, inline Node, a task chain or a fanout.

 @module
 */

import type { ListedRunStep, } from './task-inventory-mise.ts';
import {
  NEEDS_SHELL,
  simpleWords,
} from './task-inventory-words.ts';

/**
 Marks a step that forwards no task after `try --`.
 */
export const NO_FORWARDED_TASK: unique symbol = Symbol('step names no forwarded task after try');

/**
 Separator that introduces a forwarded task after `try`.
 */
const FORWARDED_SEPARATOR = '-- ';

/**
 How one step of a task body starts.
 */
export type StepKind = 'words' | 'shell-text' | 'node-text' | 'task-chain' | 'fanout' | 'no-body';

/**
 One classified step of a task body.
 */
export type StartStep = {
  readonly kind: StepKind;
  readonly text?: string;
  readonly words?: readonly string[];
  readonly tasks?: readonly string[];
  readonly fanout?: 'children' | 'packages';
};

/**
 The start shape of one task.
 */
export type StartInfo = {
  readonly kind: StepKind | 'mixed';
  readonly steps: readonly StartStep[];
  readonly fanout?: 'children' | 'packages';
};

/**
 Reads one task word after a command prefix.

 @param text - expanded body text
 
 @param start - offset just after the prefix

 @returns the word and offset after it
 */
function wordAt({
  text,
  start,
}: {
  readonly text: string;
  readonly start: number;
}): {
  readonly word: string;
  readonly next: number
} {
  /**
   The state value.
   */
  const state = { cursor: start, };
  while ((text.charAt(state.cursor,) === ' ') || (text.charAt(state.cursor,) === '\t'))
    state.cursor += 1;
  if (text.startsWith(
    FORWARDED_SEPARATOR,
    state.cursor,
  )) {
    state.cursor += FORWARDED_SEPARATOR.length;
    while ((text.charAt(state.cursor,) === ' ') || (text.charAt(state.cursor,) === '\t'))
      state.cursor += 1;
  }
  /**
   The begin value.
   */
  const begin = state.cursor;
  while ((state.cursor < text.length) && (!(' \t\r\n\'"`;|&>'.includes(text.charAt(state.cursor,),))))
    state.cursor += 1;
  return {
    word: text.slice(
      begin,
      state.cursor,
    ),
    next: state.cursor,
  };
}

/**
 Extracts task references from `mise run`, `task-run`, and Node `['run', 'name']` text.

 @param text - expanded task body

 @returns unique task reference words in order

 @example
 ```ts
 referencesIn({ text: 'mise run build' }); // ['build']
 ```
 */
export function referencesIn({ text, }: { readonly text: string; },): readonly string[] {
  /**
   The found value.
   */
  const found: string[] = [];
  for (const prefix of [
    'mise run ',
    'task-run ',
  ]) {
    for (let from = 0; from < text.length;) {
      /**
       The at value.
       */
      const at = text.indexOf(
        prefix,
        from,
      );
      if (at === (-1))
        break;
      /**
       The parsed value.
       */
      const parsed = wordAt({
        text,
        start: at + prefix.length,
      },);
      from = parsed.next;
      if ((parsed.word !== '') && (!parsed.word
        .startsWith('-',)))
        found.push(parsed.word,);
    }
  }
  for (let from = 0; from < text.length;) {
    /**
     The at value.
     */
    const at = text.indexOf(
      "['run',",
      from,
    );
    if (at === (-1))
      break;
    from = at + "['run',".length;
    /**
     The parsed value.
     */
    const parsed = wordAt({
      text,
      start: from,
    },);
    /**
     The cleaned value.
     */
    const cleaned = parsed.word
      .replaceAll(
      "'",
      '',
      )
      .replaceAll(
      '"',
      '',
      );
    if ((cleaned !== '') && (!cleaned.startsWith('-',)))
      found.push(cleaned,);
  }
  return [...new Set(found,),];
}

/**
 Parses the task after `try --` from one raw chain line, when present.

 @param line - raw chain line

 @returns the forwarded task word or {@link NO_FORWARDED_TASK}

 @example
 ```ts
 tryForwardedTask({ line: 'mise run try -- build' }); // 'build'
 ```
 */
export function tryForwardedTask({ line, }: { readonly line: string; },): string | typeof NO_FORWARDED_TASK {
  /**
   The marker value.
   */
  const marker = 'try -- ';
  /**
   The at value.
   */
  const at = line.indexOf(marker,);
  if (at === (-1))
    return NO_FORWARDED_TASK;
  /**
   The parsed value.
   */
  const parsed = wordAt({
    text: line,
    start: at + marker.length,
  },);
  return parsed.word === '' ? NO_FORWARDED_TASK : parsed.word;
}

/**
 Classifies one chain object's task names and `try --` forwards.

 @param tasks - task words of one run array object

 @returns chain step and references
 */
function classifyChainObject({ tasks, }: { readonly tasks: readonly string[]; },): {
  readonly step: StartStep;
  readonly references: readonly string[];
} {
  /**
   The extra value.
   */
  const extra: string[] = [];
  for (const task of tasks) {
    /**
     The forwarded value.
     */
    const forwarded = tryForwardedTask({ line: task, },);
    if (forwarded !== NO_FORWARDED_TASK)
      extra.push(forwarded,);
  }
  return {
    step: {
      kind: 'task-chain',
      tasks,
    },
    references: [...new Set([
      ...tasks,
      ...extra,
    ]),],
  };
}

/**
 Classifies one raw task step.

 @param shell - task's shell
 
 @param step - raw run step

 @returns classified step and task reference words in it
 */
function classifyStep({
  shell,
  step,
}: {
  readonly shell: string;
  readonly step: ListedRunStep;
}): {
  readonly step: StartStep;
  readonly references: readonly string[]
} {
  if ((typeof step) === 'object')
    return classifyChainObject({ tasks: step.tasks, },);
  /**
   The forwarded value.
   */
  const forwarded = tryForwardedTask({ line: step, },);
  /**
   The extra value.
   */
  const extra = forwarded === NO_FORWARDED_TASK ? [] : [forwarded,];
  /**
   The step references value.
   */
  const stepReferences = [...new Set([
    ...referencesIn({ text: step, },),
    ...extra,
  ]),];
  if (step.includes('{{vars.fanout_packages}}',)) {
    return {
      step: {
        kind: 'fanout',
        fanout: 'packages',
        text: step,
      },
      references: stepReferences,
    };
  }
  if (step.includes('{{vars.fanout}}',)) {
    return {
      step: {
        kind: 'fanout',
        fanout: 'children',
        text: step,
      },
      references: stepReferences,
    };
  }
  if (shell === 'node --input-type=module-typescript -e') {
    return {
      step: {
        kind: 'node-text',
        text: step,
      },
      references: stepReferences,
    };
  }
  /**
   The trimmed value.
   */
  const trimmed = step.trim();
  if (trimmed.startsWith('mise run ',)) {
    return {
      step: {
        kind: 'task-chain',
        text: step,
      },
      references: stepReferences,
    };
  }
  /**
   The words value.
   */
  const words = simpleWords({ command: trimmed, },);
  if (words !== NEEDS_SHELL) {
    return {
      step: {
        kind: 'words',
        words,
        text: step,
      },
      references: stepReferences,
    };
  }
  return {
    step: {
      kind: 'shell-text',
      text: step,
    },
    references: stepReferences,
  };
}

/**
 Classifies every step of a task body and its overall start shape.

 @param task - mise's run steps and shell
 
 @param expandedText - expanded body text for additional references

 @returns start shape and every task reference found

 @example
 ```ts
 classifyStart({ task, expandedText }).kind;
 ```
 */
export function classifyStart({
  task,
  expandedText,
}: {
  readonly task: {
    readonly run: readonly ListedRunStep[];
    readonly shell?: string;
  };
  readonly expandedText: string;
}): StartInfo & { readonly references: readonly string[] } {
  /**
   The steps value.
   */
  const steps: StartStep[] = [];
  /**
   The references value.
   */
  const references: string[] = [];
  /**
   The fanouts value.
   */
  const fanouts: ('children' | 'packages')[] = [];
  /**
   The shell value.
   */
  const shell = task.shell ?? '';
  for (const step of task.run) {
    /**
     The classified value.
     */
    const classified = classifyStep({
      shell,
      step,
    },);
    steps.push(classified.step,);
    for (const reference of classified.references)
      references.push(reference,);
    if (classified.step
      .fanout
      !== undefined)
      fanouts.push(classified.step
        .fanout,);
  }
  for (const reference of referencesIn({ text: expandedText, },))
    references.push(reference,);
  /**
   The unique references value.
   */
  const uniqueReferences = [...new Set(references,),];
  /**
   The kinds value.
   */
  const kinds = steps.map(function kindOf(step) {
    return step.kind;
  },);
  /**
   The unique kinds value.
   */
  const uniqueKinds = [...new Set(kinds,),];
  /**
   The fanout value.
   */
  const fanout = fanouts.length === 1 ? fanouts[0] : undefined;
  /**
   The fanout field value.
   */
  const fanoutField = fanout === undefined ? {} : { fanout, };
  if (steps.length === 0) {
    return {
      kind: 'no-body',
      steps,
      references: uniqueReferences,
    };
  }
  if (uniqueKinds.length === 1) {
    /**
     The anonymous value.
     */
    const [only] = uniqueKinds;
    if (only === 'fanout')
      return {
        kind: 'fanout',
        steps,
        references: uniqueReferences,
        ...fanoutField,
      };
    if (only !== undefined)
      return {
        kind: only,
        steps,
        references: uniqueReferences,
        ...fanoutField,
      };
  }
  if (uniqueKinds.every(function chainOrFanout(kind) {
    return (kind === 'task-chain') || (kind === 'fanout');
  },))
    return {
      kind: 'task-chain',
      steps,
      references: uniqueReferences,
      ...fanoutField,
    };
  return {
    kind: 'mixed',
    steps,
    references: uniqueReferences,
    ...fanoutField,
  };
}
