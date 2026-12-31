/**
 The cases a manual run of the guard inspections check names in its `cases` input.

 Imports only sibling files that do, because the check chooser runs with the runner's own Node.

 @module
 */

import { SelectionError, } from './ci-push-checks-error.ts';
import {
  GUARD_INSPECTIONS,
  type GuardInspection,
  type GuardInspectionCase,
} from './ci-push-checks-guard-inspections-cases.ts';

/**
 The cases one word of a manual run's `cases` input names.

 @param word - the word

 @param cases - every current guard case

 @returns the cases it names

 @throws {@link SelectionError} when it names no case, an unknown script, or a case name shared by two scripts

 @example
 ```ts
 matchesOfWord({ word: 'theme-repaint', cases });
 ```
 */
function matchesOfWord({
  word,
  cases,
}: {
  readonly word: string;
  readonly cases: readonly GuardInspectionCase[];
},): readonly GuardInspectionCase[] {
  if (!word.includes('#',)) {
    /**
     The cases with this bare name.
     */
    const matches = cases.filter(function isNamed(item: GuardInspectionCase,): boolean {
      return item.name === word;
    },);
    if (matches.length > 1) throw new SelectionError(`the manual run names the guard case ${word} more than one script holds; name it as script#case`,);
    return matches;
  }
  /**
   Where the case name begins.
   */
  const hashAt = word.lastIndexOf('#',);
  /**
   The script part before the hash.
   */
  const script = word.slice(
    0,
    hashAt,
  );
  /**
   The case name after the hash.
   */
  const name = word.slice(hashAt + 1,);
  /**
   The inspection the script part names.
   */
  const inspection = GUARD_INSPECTIONS.find(function isNamed(candidate: GuardInspection,): boolean {
    return (candidate.task === script)
      || candidate.task
        .endsWith(`:${script}`,)
      || (candidate.scriptFile === script)
      || candidate.scriptFile
        .endsWith(`/${script}`,);
  },);
  if (inspection === undefined) throw new SelectionError(`the manual run names no guard inspection script: ${word}`,);
  return cases.filter(function isNamed(item: GuardInspectionCase,): boolean {
    return (item.task === inspection.task) && (item.name === name);
  },);
}

/**
 The cases a manual run's `cases` input names: full tokens, `script#case`, or a case name unique across scripts.

 @param names - the words of the input

 @param cases - every current guard case

 @returns each named case token, in script and case order

 @throws {@link SelectionError} when a word names no case, or a case name shared by two scripts

 @example
 ```ts
 resolveGuardInspectionCases({ names: ['theme-repaint'], cases });
 ```
 */
export function resolveGuardInspectionCases({
  names,
  cases,
}: {
  readonly names: readonly string[];
  readonly cases: readonly GuardInspectionCase[];
},): readonly string[] {
  /**
   The selected tokens.
   */
  const selected = new Set<string>();
  for (const word of names) {
    /**
     The cases this word names.
     */
    const matches = matchesOfWord({
      word,
      cases,
    },);
    if (matches.length === 0) throw new SelectionError(`the manual run names no guard inspection case: ${word}`,);
    for (const item of matches) selected.add(item.token,);
  }
  return cases.filter(function isSelected(item: GuardInspectionCase,): boolean {
    return selected.has(item.token,);
  },)
    .map(function tokenOf(item: GuardInspectionCase,): string {
      return item.token;
    },);
}
