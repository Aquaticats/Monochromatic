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
 Prefix of every attempt token the harness puts in a commit message.
 */
const ATTEMPT_TOKEN_PREFIX = 'E2E-TOKEN-';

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
  /**
   Kept references read at the end, ignored when the service line is read.
   */
  kept?: readonly KeptReferenceRead[];
  /**
   Pruned kept reference log records, ignored when the service line is read.
   */
  pruned?: readonly PrunedKeptReference[];
}>;

//endregion Types

//region Names and tokens

/**
 Whether a reference name is one kept reference of the wrapper: `refs/cli-git/kept/<number>` or its `-rescue` form.

 @param name - full reference name

 @returns true when the name is a kept reference the wrapper writes

 @example
 ```ts
 isKeptReferenceName('refs/cli-git/kept/7'); // => true
 ```
 */
export function isKeptReferenceName(name: string,): boolean {
  if (!name.startsWith(KEPT_REFERENCE_NAMESPACE,))
    return false;
  /**
   The name's own last segment.
   */
  const rest = name.slice(KEPT_REFERENCE_NAMESPACE.length,);
  if ((rest === '') || rest.includes('/',))
    return false;
  /**
   Batch digits, with the rescue suffix removed when present.
   */
  const digits = rest.endsWith(KEPT_REFERENCE_RESCUE_SUFFIX,)
    ? rest.slice(
      0,
      -KEPT_REFERENCE_RESCUE_SUFFIX.length,
    )
    : rest;
  if (digits === '')
    return false;
  for (const character of digits) {
    if ((character < '0') || (character > '9'))
      return false;
  }
  return true;
}

/**
 Every `[E2E-TOKEN-...]` marker in a commit subject, in order.

 @param subject - commit subject

 @returns the markers without their brackets

 @example
 ```ts
 attemptTokensInSubject('e2e victim [E2E-TOKEN-victim]'); // => ['E2E-TOKEN-victim']
 ```
 */
export function attemptTokensInSubject(subject: string,): readonly string[] {
  /**
   Markers found, as texts between their brackets.
   */
  const found: string[] = [];
  /**
   Where the scan resumes.
   */
  let cursor = 0;
  while (cursor < subject.length) {
    /**
     Where the next bracketed marker may open.
     */
    const open = subject.indexOf(
      '[',
      cursor,
    );
    if (open === (-1))
      break;
    /**
     Where the token prefix would start after that bracket.
     */
    const contentStart = open + 1;
    if (!subject.startsWith(
      ATTEMPT_TOKEN_PREFIX,
      contentStart,
    )) {
      cursor = contentStart;
      continue;
    }
    /**
     Where the marker closes.
     */
    const close = subject.indexOf(
      ']',
      contentStart,
    );
    if (close === (-1))
      break;
    found.push(subject.slice(
      contentStart,
      close,
    ),);
    cursor = close + 1;
  }
  return found;
}

/**
 Whether a commit subject carries exactly one attempt token and it is one of the allowed ones.

 @param subject - commit subject

 @param tokens - tokens of the attempts that could have built the kept commit

 @returns true when exactly one marker stands in the subject and names one of those tokens

 @example
 ```ts
 subjectCarriesOneOfAttemptTokens({ subject: 'e2e victim [E2E-TOKEN-victim]', tokens: ['E2E-TOKEN-victim'] }); // => true
 ```
 */
export function subjectCarriesOneOfAttemptTokens({
  subject,
  tokens,
}: Readonly<{
  subject: string;
  tokens: readonly string[];
}>): boolean {
  /**
   Markers the subject carries.
   */
  const found = attemptTokensInSubject(subject,);
  /**
   The only marker, when there is exactly one.
   */
  const [only,] = found;
  /**
   Whether the subject holds one marker.
   */
  const exactlyOne = found.length === 1;
  return exactlyOne
    && (only !== undefined)
    && tokens.includes(only,);
}

//endregion Names and tokens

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
 The reference and commit the recovery kept, as `name object` pairs.

 @param beforeTheBranchMoved - whether the kill came before the branch move

 @param serviceLog - standard error text of every service process of the scenario

 @param kept - kept references read at the end, before the repair's service-line read is used

 @param pruned - pruned kept reference log records, before the repair's service-line read is used

 @returns the recovered reference and commit, empty for a kill after the branch move

 @example
 ```ts
 recoveredKeptReferenceIdentities({ beforeTheBranchMoved: true, serviceLog: '' });
 ```
 */
export function recoveredKeptReferenceIdentities({
  beforeTheBranchMoved,
  kept = [],
  pruned = [],
}: RecoveredKeptIdentityInput,): readonly SideReference[] {
  if (!beforeTheBranchMoved)
    return [];
  if (kept.length > 0)
    return kept.map(function pair(entry,): SideReference {
      return [
        entry.name,
        entry.object,
      ];
    },);
  return pruned.map(function pair(entry,): SideReference {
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
 The kept commit the recovery wrote: the kept reference still standing at the end,
 or the commit a pruning record names when a branch reached it.

 @param context - scenario context

 @param beforeTheBranchMoved - whether the kill came before the branch move

 @param kept - kept references read at the end

 @param pruned - pruned kept reference log records

 @returns the recovered commit's reads, empty for a kill after the branch moved

 @example
 ```ts
 await recoveredKeptReferences({ context, beforeTheBranchMoved: true, kept: [], pruned: [] });
 ```
 */
export async function recoveredKeptReferences({
  context,
  beforeTheBranchMoved,
  kept,
  pruned,
}: Readonly<{
  context: ScenarioContext;
  beforeTheBranchMoved: boolean;
  kept: readonly KeptReferenceRead[];
  pruned: readonly PrunedKeptReference[];
}>): Promise<readonly KeptReferenceRead[]> {
  if (!beforeTheBranchMoved)
    return [];
  if (kept.length > 0)
    return kept;
  return await Promise.all(pruned.map(async function read(record,) {
    return await readKeptReference({
      context,
      name: record.reference,
      object: record.commit,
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
      };
    }
  }
  return {
    kept: [],
    pruned: [],
  };
}

//endregion Reading
