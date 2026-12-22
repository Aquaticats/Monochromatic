/**
 The names, reads and pruning-log parse the service phase-kill scenarios use for the references a kill leaves.

 @module
 */

import { join, } from 'node:path';
import { setInterval as ticks, } from 'node:timers/promises';

import {
  readOptionalText,
  runProcess,
} from './process-fixture.ts';
import { realGit, } from './repository-fixture.ts';
import type { ScenarioContext, } from './scenario-model-fixture.ts';

//region Constants

/**
 Namespace of the per-worktree scratch reference a landing keeps a batch's objects on until its branch write removes it.
 Mirrors `scratch_ref` in
 `src/what_the_wrapper_and_the_commit_helper_say_to_each_other/the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps/service_scratch_ref_names_and_values.rs`.
 */
export const SCRATCH_REFERENCE_NAMESPACE = 'refs/worktree/cli-git-service/';

/**
 Namespace of the reference a commit that did not land is kept on.
 Mirrors `kept_ref` and `rescue_ref` in
 `src/what_the_wrapper_and_the_commit_helper_say_to_each_other/the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps/service_scratch_ref_names_and_values.rs`.
 */
export const KEPT_REFERENCE_NAMESPACE = 'refs/cli-git/kept/';

/**
 Suffix of the rescue form of a kept reference (`refs/cli-git/kept/<number>-rescue`).
 */
export const KEPT_REFERENCE_RESCUE_SUFFIX = '-rescue';

/**
 Log inside the common Git directory that records each kept reference the pruning pass removed.
 Mirrors `PRUNED_KEPT_REFERENCE_LOG` in
 `src/a_hidden_copy_of_git_data_for_preparing_commits/the_references_kept_for_unlanded_commits/kept_reference_log.rs`.
 */
export const PRUNED_KEPT_REFERENCE_LOG_NAME = 'monochromatic-git-policy-cli-kept-references.jsonl';

/**
 The pruning reason for a kept reference whose commit a local branch, remote-tracking reference or tag reaches.
 Mirrors `WhyPruned::ReachedABranch.word()` in
 `src/a_hidden_copy_of_git_data_for_preparing_commits/the_references_kept_for_unlanded_commits/kept_reference_pass_answers.rs`.
 */
export const KEPT_REFERENCE_PRUNED_WHY_REACHED_BRANCH = 'reached-a-branch';

/**
 Pause between reads of the kept references while the service's maintenance pass runs, in milliseconds.
 */
const KEPT_REFERENCE_SETTLE_STEP_MS = 10;

/**
 Longest wait for the pruning pass after the follow-up commit to remove a kept reference a branch reached, in milliseconds.
 */
const KEPT_REFERENCE_SETTLE_MS = 10_000;

//endregion Constants

//region Types

/**
 One reference of a namespace, as `for-each-ref` lists it.
 */
export type SideReference = readonly [
  name: string,
  object: string,
];

/**
 One kept reference and what its commit says, or why that commit could not be read.
 */
export type KeptReferenceRead = Readonly<{
  /**
   Full reference name.
   */
  name: string;
  /**
   Object the reference names.
   */
  object: string;
  /**
   Subject of the commit it names, when readable.
   */
  subject?: string;
  /**
   Why the commit could not be read, when it could not.
   */
  unreadable?: string;
}>;

/**
 One line of the pruned kept reference log.
 */
export type PrunedKeptReference = Readonly<{
  /**
   Full reference name that was pruned.
   */
  reference: string;
  /**
   Commit the reference named when it was pruned.
   */
  commit: string;
  /**
   Pruning reason word, such as `reached-a-branch`.
   */
  why: string;
}>;

/**
 The reference and commit a service line says the recovery kept.
 */
export type KeptRecoveryEntry = Readonly<{
  /**
   Kept reference name the service wrote.
   */
  reference: string;
  /**
   Commit the service kept on that reference.
   */
  commit: string;
}>;

/**
 What the recovered identity is read from.
 */
export type RecoveredKeptIdentityInput = Readonly<{
  /**
   Whether the kill came before the branch move.
   */
  beforeTheBranchMoved: boolean;
  /**
   Standard error text of every service process of the scenario.
   */
  serviceLog: string;
}>;

//endregion Types

//region Pruned log

/**
 Reads the pruned kept reference log's JSON lines.

 @param text - log file text, empty when the file is absent

 @returns the pruned references in the order the log records them

 @throws Error when a non-empty line is not a JSON object naming a reference, commit and reason

 @example
 ```ts
 parsePrunedKeptReferences('{"reference":"refs/cli-git/kept/7","commit":"abc","why":"reached-a-branch"}\n');
 ```
 */
export function parsePrunedKeptReferences(text: string,): readonly PrunedKeptReference[] {
  /**
   Records read from the log's non-empty lines.
   */
  const records: PrunedKeptReference[] = [];
  for (const line of text.split('\n',)) {
    if (line === '')
      continue;
    /**
     The line as JSON.
     */
    const parsed: unknown = JSON.parse(line,);
    if (((typeof parsed) !== 'object') || (parsed === null))
      throw new Error(`the pruned kept reference line is not an object: ${line}`,);
    /**
     Whether the parsed value lacks one of the three fields.
     */
    const lacksField = (!('reference' in parsed))
      || (!('commit' in parsed))
      || (!('why' in parsed));
    if (lacksField)
      throw new Error(`the pruned kept reference line lacks reference, commit or why: ${line}`,);
    /**
     The fields the line declares.
     */
    const {
      reference,
      commit,
      why,
    } = parsed;
    /**
     Whether a field is not a string.
     */
    const wrongType = ((typeof reference) !== 'string')
      || ((typeof commit) !== 'string')
      || ((typeof why) !== 'string');
    if (wrongType)
      throw new Error(`the pruned kept reference line lacks reference, commit or why: ${line}`,);
    records.push({
      reference,
      commit,
      why,
    },);
  }
  return records;
}

//endregion Pruned log

//region Reading

/**
 The kept references and commits one service line says the recovery kept.

 @param line - one line of the service's standard error

 @returns one entry when the line is a keep line, empty otherwise

 @example
 ```ts
 recoveryEntriesOf('batch 7 in the repository at /repo: the commit 1111 of a batch that did not land is kept at refs/cli-git/kept/7 at_ms=1');
 ```
 */
function recoveryEntriesOf(line: string,): readonly KeptRecoveryEntry[] {
  /**
   The three successful keep-line shapes the service writes.
   */
  const shapes = [
    {
      before: ': the commit ',
      after: ' of a batch that did not land is kept at ',
    },
    {
      before: ' is not on its branch, so its commit ',
      after: ' is kept at ',
    },
    {
      before: ' is not on its branch, and its commit ',
      after: ' is already kept at ',
    },
  ] as const;
  for (const shape of shapes) {
    /**
     The two markers of this keep-line shape.
     */
    const {
      before,
      after,
    } = shape;
    /**
     Where the marker before the commit stands.
     */
    const beforeAt = line.indexOf(before,);
    if (beforeAt === (-1))
      continue;
    /**
     End of the marker before the commit.
     */
    const beforeEnd = beforeAt + before.length;
    /**
     Where the marker after the commit stands.
     */
    const afterAt = line.indexOf(
      after,
      beforeEnd,
    );
    if (afterAt === (-1))
      continue;
    /**
     Text between the two markers.
     */
    const commitText = line.slice(
      beforeEnd,
      afterAt,
    );
    /**
     Commit token the line names.
     */
    const commit = commitText.trim();
    /**
     Start of the reference after the second marker.
     */
    const referenceStart = afterAt + after.length;
    /**
     Text after the second marker.
     */
    const referenceText = line.slice(referenceStart,)
      .trim();
    /**
     Reference token the line names.
     */
    const [reference = '',] = referenceText.split(' ',);
    if ((commit === '') || (reference === ''))
      return [];
    return [{
      reference,
      commit,
    },];
  }
  return [];
}

/**
 Reads the kept reference and commit from the service's own recovery lines.

 @param serviceLog - standard error text of every service process of the scenario

 @returns each kept reference and commit the service said it kept, in log order

 @example
 ```ts
 parseKeptRecoveryLog('monochromatic-git-policy-cli-service: batch 7 in the repository at /repo: the commit 1111 of a batch that did not land is kept at refs/cli-git/kept/7 at_ms=1\n');
 ```
 */
export function parseKeptRecoveryLog(serviceLog: string,): readonly KeptRecoveryEntry[] {
  /**
   Keep lines found in the service's log.
   */
  const entries: KeptRecoveryEntry[] = [];
  for (const line of serviceLog.split('\n',)) {
    if (line === '')
      continue;
    entries.push(...recoveryEntriesOf(line,),);
  }
  return entries;
}

/**
 The reference and commit the recovery kept, as `name object` pairs, read from the service's own log.

 @param beforeTheBranchMoved - whether the kill came before the branch move

 @param serviceLog - standard error text of every service process of the scenario

 @returns the recovered reference and commit, empty for a kill after the branch move

 @example
 ```ts
 recoveredKeptReferenceIdentities({ beforeTheBranchMoved: true, serviceLog: '' });
 ```
 */
export function recoveredKeptReferenceIdentities({
  beforeTheBranchMoved,
  serviceLog,
}: RecoveredKeptIdentityInput,): readonly SideReference[] {
  if (!beforeTheBranchMoved)
    return [];
  return parseKeptRecoveryLog(serviceLog,)
    .map(function pair(entry,): SideReference {
      return [
        entry.reference,
        entry.commit,
      ];
    },);
}

/**
 The references of one namespace in the scenario's repository, as `name object` pairs.

 @param context - scenario context

 @param namespace - reference namespace to list

 @returns reference names with the objects they name

 @example
 ```ts
 await sideRefs({ context, namespace: SCRATCH_REFERENCE_NAMESPACE });
 ```
 */
export async function sideRefs({
  context,
  namespace,
}: Readonly<{
  context: ScenarioContext;
  namespace: string;
}>): Promise<readonly SideReference[]> {
  /**
   Repository the namespace is read from.
   */
  const { repository, } = context;
  /**
   Lines of `name object` pairs Git printed.
   */
  const listed = await realGit({
    repository,
    args: [
      'for-each-ref',
      '--format=%(refname) %(objectname)',
      namespace,
    ],
  },);
  return listed.split('\n',)
    .filter(function nonEmpty(line,) {
      return line !== '';
    },)
    .map(function pair(line,): SideReference {
      /**
       Name and object of the reference on the line.
       */
      const [
        name = '',
        object = '',
      ] = line.split(' ',);
      return [
        name,
        object,
      ];
    },);
}

/**
 Reads one kept reference's commit subject, or why that commit cannot be read.

 @param context - scenario context

 @param name - reference name

 @param object - object the reference names

 @returns the read kept reference

 @example
 ```ts
 await readKeptReference({ context, name: 'refs/cli-git/kept/7', object: oid });
 ```
 */
export async function readKeptReference({
  context,
  name,
  object,
}: Readonly<{
  context: ScenarioContext;
  name: string;
  object: string;
}>): Promise<KeptReferenceRead> {
  /**
   Repository fields the read runs with.
   */
  const { repository, } = context;
  /**
   Result of reading the commit object the reference names.
   */
  const outcome = await runProcess({
    command: repository.realGit,
    args: [
      'log',
      '-1',
      '--format=%s',
      object,
    ],
    cwd: repository.worktree,
    env: repository.realEnv,
  },);
  /**
   Fields read from the process outcome.
   */
  const {
    exitCode,
    stdout,
    stderr,
  } = outcome;
  if (exitCode === 0)
    return {
      name,
      object,
      subject: stdout.trim(),
    };
  return {
    name,
    object,
    unreadable: stderr.trim() || `git log exited ${String(exitCode,)}`,
  };
}

/**
 Reads the pruned kept reference log of the scenario repository.

 @param context - scenario context

 @returns the logged prunings, empty when no pass pruned a kept reference

 @example
 ```ts
 await readPrunedKeptReferences(context);
 ```
 */
export async function readPrunedKeptReferences(context: ScenarioContext,): Promise<readonly PrunedKeptReference[]> {
  /**
   Repository whose common Git directory holds the log.
   */
  const { repository, } = context;
  /**
   Path of the pruned kept reference log in the common Git directory.
   */
  const path = join(
    repository.commonDir,
    PRUNED_KEPT_REFERENCE_LOG_NAME,
  );
  /**
   Text of the log, empty when no pass wrote one.
   */
  const text = await readOptionalText(path,);
  return parsePrunedKeptReferences(text,);
}

/**
 Commit IDs reachable from any local branch, remote-tracking reference or tag of the scenario repository.

 @param context - scenario context

 @returns the reachable commit IDs

 @example
 ```ts
 await branchReachableCommits(context);
 ```
 */
export async function branchReachableCommits(context: ScenarioContext,): Promise<ReadonlySet<string>> {
  /**
   Repository the reachable commits are read from.
   */
  const { repository, } = context;
  /**
   Lines of commit IDs Git listed.
   */
  const listed = await realGit({
    repository,
    args: [
      'rev-list',
      '--branches',
      '--remotes',
      '--tags',
    ],
  },);
  return new Set(listed.split('\n',)
    .filter(function nonEmpty(line,) {
      return line !== '';
    },),);
}

/**
 The kept commit the recovery wrote, read from the service's keep line and its commit object.

 @param context - scenario context

 @param beforeTheBranchMoved - whether the kill came before the branch move

 @param serviceLog - standard error text of every service process of the scenario

 @returns the recovered commit's reads, empty for a kill after the branch moved

 @example
 ```ts
 await recoveredKeptReferences({ context, beforeTheBranchMoved: true, serviceLog: '' });
 ```
 */
export async function recoveredKeptReferences({
  context,
  beforeTheBranchMoved,
  serviceLog,
}: Readonly<{
  context: ScenarioContext;
  beforeTheBranchMoved: boolean;
  serviceLog: string;
}>): Promise<readonly KeptReferenceRead[]> {
  /**
   Recovered references and commits the service's log names.
   */
  const identities = recoveredKeptReferenceIdentities({
    beforeTheBranchMoved,
    serviceLog,
  },);
  return await Promise.all(identities.map(async function read([name, object,],) {
    return await readKeptReference({
      context,
      name,
      object,
    },);
  },),);
}

/**
 Waits for the maintained pruning pass to remove a kept reference whose commit a branch reaches,
 then reads the final kept references and the pruned log entries.

 @param context - scenario context

 @returns the final kept references and the pruned log entries

 @example
 ```ts
 await settledKeptReferences(context);
 ```
 */
export async function settledKeptReferences(context: ScenarioContext,): Promise<Readonly<{
  kept: readonly KeptReferenceRead[];
  pruned: readonly PrunedKeptReference[];
  reachable: ReadonlySet<string>;
}>> {
  /**
   Commit IDs any branch, remote-tracking reference or tag reaches.
   */
  const reachable = await branchReachableCommits(context,);
  /**
   When the wait for the maintenance pass ends.
   */
  const deadline = Date.now() + KEPT_REFERENCE_SETTLE_MS;
  for await (const _tick of ticks(KEPT_REFERENCE_SETTLE_STEP_MS,)) {
    /**
     Kept references still standing.
     */
    const refs = await sideRefs({
      context,
      namespace: KEPT_REFERENCE_NAMESPACE,
    },);
    /**
     Whether a kept reference still names a commit some branch reaches.
     */
    const reached = refs.some(function named(pair,) {
      return reachable.has(pair[1],);
    },);
    /**
     Whether the wait goes on.
     */
    const waiting = reached && (Date.now() < deadline);
    if (!waiting) {
      /**
       Reads of the final kept references.
       */
      const kept = await Promise.all(refs.map(async function read([name, object,],) {
        return await readKeptReference({
          context,
          name,
          object,
        },);
      },),);
      return {
        kept,
        pruned: await readPrunedKeptReferences(context,),
        reachable: await branchReachableCommits(context,),
      };
    }
  }
  return {
    kept: [],
    pruned: [],
    reachable: new Set<string>(),
  };
}

//endregion Reading
