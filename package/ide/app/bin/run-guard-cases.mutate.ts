/* oxlint-disable eslint/no-await-in-loop -- Guard cases apply their edits one after another in one source copy and restore every changed file in order. */
// Applies one guard case's edits, runs the removed-guard test, and restores every changed file.
import {
  readFile,
  writeFile
} from 'node:fs/promises';
import { join } from 'node:path';
import { caughtValueText } from '../../../caught-value/core/src/index.ts';
import {
  findGuardCaseAnchor,
  replaceGuardCaseAnchor
} from './guard-case-anchor.ts';
import type {
  GuardTestCase,
  GuardTestEdit,
  GuardTestObservation,
  GuardTestRunRequest
} from './run-guard-cases.types.ts';

/**
 What happened after a guard's edits were applied and its removed test ran.
 */
export type GuardRemovalResult =
  | {
    readonly outcome: 'mutated';
    readonly observation: GuardTestObservation;
  }
    | {
      readonly outcome: 'mutation-failed';
      readonly reason: string;
    };

/**
 Whether one edit produced changed text or could not be applied.
 */
type EditReplacement =
  | {
    readonly changed: true;
    readonly text: string;
  }
    | {
      readonly changed: false;
      readonly reason: string;
    };

/**
 The edits one case applies before its removed run.
 
 @returns the case's primary edit followed by any secondary edits
 
 @param item - guard case
 
 @internal
 */
function editsOf(item: GuardTestCase): readonly GuardTestEdit[] {
  if (item.file === undefined) throw new Error(`Guard case ${item.name} names no file to mutate`);
  /**
   The edit that removes the case's primary safeguard.
   */
  const primary: GuardTestEdit = item.alter === undefined
    ? {
      file: item.file,
      before: item.before ?? '',
      after: item.after ?? '',
      ...(item.occurrence === undefined ? {} : { occurrence: item.occurrence })
    }
    : {
      file: item.file,
      alter: item.alter
    };
  return [
    primary,
    ...(item.also ?? [])
  ];
}

/**
 Applies one edit to the current file text.
 
 @returns the changed text or why the edit cannot be applied
 
 @param input - edit and current text
 
 @internal
 */
function replaceEdit(input: {
  readonly edit: GuardTestEdit;
  readonly text: string;
}): EditReplacement {
  if (input.edit
    .alter
    !== undefined) {
    try {
      return {
        changed: true,
        text: input.edit
          .alter(input.text)
      };
    }
    catch (error) {
      /**
       The failure message of the alteration.
       */
      const message = caughtValueText(error);
      return {
        changed: false,
        reason: `its change cannot be made in ${input.edit
          .file}: ${message}`
      };
    }
  }
  /**
   The anchor text this edit removes.
   */
  const before = input.edit
    .before
    ?? '';
  /**
   The replacement text this edit writes.
   */
  const after = input.edit
    .after
    ?? '';
  /**
   Where this edit's anchor occurs.
   */
  const anchor = findGuardCaseAnchor({
    text: input.text,
    before,
    ...(input.edit
      .occurrence
      === undefined ? {} : { occurrence: input.edit
        .occurrence })
  });
  if (!anchor.found) {
    return {
      changed: false,
      reason: anchor.reason === 'absent'
        ? `its line is not found in ${input.edit
          .file}`
        : `its line is found more than once in ${input.edit
          .file}`
    };
  }
  return {
    changed: true,
    text: replaceGuardCaseAnchor({
      text: input.text,
      before,
      after,
      ...(input.edit
        .occurrence
        === undefined ? {} : { occurrence: input.edit
          .occurrence })
    })
  };
}

/**
 Applies every edit, runs the removed test, and restores every changed file before returning.
 
 @returns either the removed run's observation or the reason the edits could not be applied
 
 @throws when the test runner itself fails
 
 @param options - guard case, disposable source copy, removed run name, and test runner
 
 @internal
 */
export async function runRemovedCase<T extends GuardTestCase>(options: {
  readonly item: T;
  readonly source: string;
  readonly runName: string;
  readonly runTest: (request: GuardTestRunRequest<T>) => Promise<GuardTestObservation>;
}): Promise<GuardRemovalResult> {
  /**
   The edits this case applies together.
   */
  const edits = editsOf(options.item);
  /**
   The original text of every file this case changes.
   */
  const originals = new Map<string, string>();
  /**
   The current edited text of every file this case changes.
   */
  const current = new Map<string, string>();
  {
    /**
     The finally cleanup value.
     */
    await using _finallyCleanup = {
      async [Symbol.asyncDispose](): Promise<void> {
        for (const [path, original] of originals) await writeFile(
          path,
          original
        );
      }
    };
    for (const edit of edits) {
      /**
       The path of the file this edit changes.
       */
      const path = join(
        options.source,
        edit.file
      );
      /**
       The original text already read for this path, if any.
       */
      const original = originals.get(path);
      /**
       The unmodified text of this file.
       */
      const originalText = original ?? await readFile(
        path,
        'utf8'
      );
      if (original === undefined) originals.set(
        path,
        originalText
      );
      /**
       The text this edit starts from.
       */
      const text = current.get(path) ?? originalText;
      /**
       The result of applying this edit.
       */
      const replacement = replaceEdit({
        edit,
        text
      });
      if (!replacement.changed) return {
        outcome: 'mutation-failed',
        reason: replacement.reason
      };
      current.set(
        path,
        replacement.text
      );
      await writeFile(
        path,
        replacement.text
      );
    }
    /**
     The removed-guard test run.
     */
    const observation = await options.runTest({
      item: options.item,
      phase: 'removed',
      runName: options.runName
    });
    return {
      outcome: 'mutated',
      observation
    };
  }
}
