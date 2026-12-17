/**
 Classifies whether a task ends by itself or stays alive, from its name and text.

 @module
 */

import type {
  ListedRunStep,
  UsageSpecSummary,
} from './task-inventory-mise.ts';

/**
 Whether a task stays alive after starting, as its name and text say.
 */
export type LifetimeInfo = {
  readonly value: 'stays' | 'ends';
  readonly evidence: readonly string[];
};

/**
 Words that mark a long-running task in its name segments.
 */
const STAY_WORDS = [
  'watch',
  'serve',
  'dev',
] as const;

/**
 Phrases in a task body that mean its process stays alive.
 */
const STAY_PHRASES = [
  '--watch',
  'mise watch',
  'file-enforcer watch',
  'caddy run',
  'llama-server',
  'node src/server.ts',
  'http.server',
  'listen(',
  'hold-the-write-and-sync-probe',
  'every five minutes',
] as const;

/**
 Classifies a task as staying alive or ending from its name and text.

 @param task - mise task entry's description and run steps
 
 @param localName - task name after its config root prefix
 
 @param expandedText - expanded body text
 
 @param usageSpec - parsed usage text, when present

 @returns lifetime value and matched evidence

 @example
 ```ts
 classifyLifetime({ task, localName: 'watch:build', expandedText: '' }).value; // 'stays'
 ```
 */
export function classifyLifetime({
  task,
  localName,
  expandedText,
  usageSpec,
}: {
  readonly task: {
    readonly description: string;
    readonly run: readonly ListedRunStep[];
  };
  readonly localName: string;
  readonly expandedText: string;
  readonly usageSpec?: UsageSpecSummary;
}): LifetimeInfo {
  /**
   The evidence value.
   */
  const evidence: string[] = [];
  /**
   The segments value.
   */
  const segments = localName.split(':',);
  for (const segment of segments) {
    if ((STAY_WORDS as readonly string[]).includes(segment,))
      evidence.push(`name segment ${segment}`,);
  }
  /**
   The spec text value.
   */
  const specText = usageSpec === undefined
    ? ''
    : `${usageSpec.usage} ${usageSpec.args
      .map(function argText(arg) { return arg.help; },)
      .join(' ',)} ${usageSpec.flags
        .map(function flagText(flag) { return `${flag.usage} ${flag.help}`; },)
        .join(' ',)}`;
  /**
   The text value.
   */
  const text = `${task.description}\n${specText}\n${expandedText}`.toLowerCase();
  for (const phrase of STAY_PHRASES) {
    if (text.includes(phrase.toLowerCase(),))
      evidence.push(phrase,);
  }
  if (localName.startsWith('hold-',))
    evidence.push('name prefix hold-',);
  /**
   The unique value.
   */
  const unique = [...new Set(evidence,),];
  return unique.length > 0
    ? {
      value: 'stays',
      evidence: unique,
    }
    : {
      value: 'ends',
      evidence: [],
    };
}
