/**
 `SIGKILL` to the commit service itself, at each instant of a landing batch that the service exposes,
 while two agents commit, followed by the service manager's restart, the clients' retries, and a follow-up commit.

 The service lands a batch in a fixed order: it writes the batch's objects, journals the intent, moves the branch by
 one compare-and-swap, updates the real index, and acknowledges the clients.
 The service ends itself at a named point of that order when `CLI_GIT_TEST_ONLY_SERVICE_FAULT` names it
 (`src/what_the_wrapper_and_the_commit_helper_say_to_each_other/how_a_control_ends_or_holds_the_background_commit_helper/service_fault.rs`, which the release executable already carries; this suite adds no hook).
 The container has no service manager, so the harness restarts the service after it ended, as socket activation
 restarts a crashed unit, and the clients retry with their request identity.
 Whatever the instant, each commit must land exactly once, the index and worktree must agree with the branch,
 the repository must hold no stray state, and the push must reach the remote.

 @module
 */

import { setTimeout as sleep, } from 'node:timers/promises';

import { synthesizeText, } from './content-fixture.ts';
import {
  disjointPlans,
  finishAll,
  repositoryOptions,
  rewritePaths,
  seedTexts,
  workerPaths,
} from './scenario-helper-fixture.ts';
import {
  allSucceeded,
  type Expectations,
  type ScenarioContext,
  type ScenarioDefinition,
} from './scenario-model-fixture.ts';
import {
  type QueuedAttempt,
  queuedExpectation,
  startQueued,
} from './scenario-queue-fixture.ts';
import { planFaultOffset, } from './seeded-schedule-fixture.ts';
import {
  realGit,
  type RepositoryOptions,
} from './repository-fixture.ts';
import { waitForPushRecord, } from './work-record-fixture.ts';
import {
  runWrapper,
  startAttempt,
  writeWorktree,
} from './worker-fixture.ts';

//region Constants

/**
 Fault points of a batch, in the order the service reaches them,
 each with the instant it names.
 */
const FAULT_POINTS = [
  {
    point: 'after-objects',
    instant: 'the batch\'s objects exist and nothing is journaled',
  },
  {
    point: 'after-intent',
    instant: 'the intent is journaled and the branch has not moved',
  },
  {
    point: 'after-ref',
    instant: 'the branch moved and the real index is not updated',
  },
  {
    point: 'after-index',
    instant: 'the real index is updated and the intent is open',
  },
  {
    point: 'before-ack',
    instant: 'everything is done and no client is told',
  },
] as const;

/**
 Text size of rewritten files.
 */
export const FILE_BYTES = 400;

/**
 Namespace of the per-worktree scratch reference a landing keeps a batch's objects on until its branch write removes it.
 Mirrors `scratch_ref` in
 `src/what_the_wrapper_and_the_commit_helper_say_to_each_other/the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps/service_scratch_ref_names_and_values.rs`
 and `PREFIX` in `src/the_background_commit_helper/landing_commits/side_reference_written_here.rs`.
 */
export const SCRATCH_REFERENCE_NAMESPACE = 'refs/worktree/cli-git-service/';

/**
 Namespace of the reference a commit that did not land is kept on.
 Mirrors `kept_ref` and `rescue_ref` in
 `src/what_the_wrapper_and_the_commit_helper_say_to_each_other/the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps/service_scratch_ref_names_and_values.rs`
 and `KEPT_REFERENCE_PREFIX` in
 `src/a_hidden_copy_of_git_data_for_preparing_commits/the_references_kept_for_unlanded_commits/kept_reference_name.rs`.
 */
export const KEPT_REFERENCE_NAMESPACE = 'refs/cli-git/kept/';

/**
 Suffix of the rescue form of a kept reference (`refs/cli-git/kept/<number>-rescue`).
 */
export const KEPT_REFERENCE_RESCUE_SUFFIX = '-rescue';

/**
 Prefix of every attempt token the harness puts in a commit message.
 */
const ATTEMPT_TOKEN_PREFIX = 'E2E-TOKEN-';

//endregion Constants

//region Kept references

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
 One scenario expectation.
 */
type ExpectationRecord = Expectations[number];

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
  return name.startsWith(KEPT_REFERENCE_NAMESPACE,);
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
    const open = subject.indexOf('[', cursor,);
    if (open === (-1))
      break;
    const contentStart = open + 1;
    if (!subject.startsWith(ATTEMPT_TOKEN_PREFIX, contentStart,)) {
      cursor = contentStart;
      continue;
    }
    const close = subject.indexOf(']', contentStart,);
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
}>,): boolean {
  /**
   Markers the subject carries.
   */
  const found = attemptTokensInSubject(subject,);
  /**
   The only marker, when there is exactly one.
   */
  const [only,] = found;
  return (found.length === 1) && (only !== undefined) && tokens.includes(only,);
}

/**
 Judges the kept references a service-kill scenario left, from the observation after recovery and the final state.

 @param input - whether the kill came before the branch move, the reads, and the agents' tokens

 @returns expectations about the unlanded commit, its token, and the final kept references

 @example
 ```ts
 judgeKeptReferences({ beforeTheBranchMoved: true, duringRecovery: [], final: [], tokens: [] });
 ```
 */
export function judgeKeptReferences({
  beforeTheBranchMoved,
  final,
  tokens,
}: Readonly<{
  beforeTheBranchMoved: boolean;
  duringRecovery: readonly KeptReferenceRead[];
  final: readonly KeptReferenceRead[];
  tokens: readonly string[];
}>,): readonly ExpectationRecord[] {
  /**
   The one kept reference read, when there is one.
   */
  const [keptReference,] = final;
  /**
   Its name, empty when it may not be.
   */
  const keptName = keptReference?.name ?? '';
  /**
   Its subject, empty when it may not be.
   */
  const keptSubject = keptReference?.subject ?? '';
  if (beforeTheBranchMoved) {
    return [
      {
        name: 'the-unlanded-commit-is-kept',
        holds: final.length === 1,
        detail: `${String(final.length,)} kept references: ${JSON.stringify(final,)}`,
      },
      {
        name: 'the-kept-commit-carries-an-agents-token',
        holds: (keptName === '')
          ? false
          : tokens.some(function appears(token,) {
            return keptSubject.includes(token,);
          },),
        detail: `the kept reference holds "${keptSubject}"`,
      },
    ];
  }
  return [
    {
      name: 'the-branch-took-the-commit',
      holds: final.length === 0,
      detail: `${String(final.length,)} kept references: ${JSON.stringify(final,)}`,
    },
    {
      name: 'the-kept-commit-carries-an-agents-token',
      holds: (keptName === '')
        ? true
        : tokens.some(function appears(token,) {
          return keptSubject.includes(token,);
        },),
      detail: `the kept reference holds "${keptSubject}"`,
    },
  ];
}

//endregion Kept references

//region Workload

/**
 Recovery that follows a kill: a status through the wrapper, then a follow-up commit.

 @param context - scenario context

 @returns the follow-up expectation

 @example
 ```ts
 await recoverAndCommit(context);
 ```
 */
export async function recoverAndCommit(context: ScenarioContext,): Promise<Expectations> {
  await runWrapper({
    ...context,
    label: 'recovery status',
    args: [
      'status',
      '--short',
    ],
    mustSucceed: true,
  },);
  await writeWorktree({
    ...context,
    path: 'follow-up.txt',
    bytes: synthesizeText({
      random: context.random
        .fork('follow-up',),
      size: FILE_BYTES,
    },),
  },);
  /**
   Follow-up after recovery.
   */
  const followUp = await (await startAttempt({
    ...context,
    label: 'follow-up',
    paths: ['follow-up.txt',],
    mode: 'explicit',
  },)).finished;
  return [allSucceeded({
    name: 'follow-up-commit-succeeds',
    attempts: [followUp,],
  },),];
}

/**
 The references of one namespace in the scenario's repository, as `name object` pairs.

 A kill between the import of a batch's objects and the write of its intent leaves the batch's scratch reference
 (`refs/worktree/cli-git-service/<batch>`) with no intent that names it, and the record the landing writes for it is what
 lets the restarted service keep the commit on `refs/cli-git/kept/<batch>` and then remove the reference.

 @param context - scenario context

 @param namespace - reference namespace to list

 @returns reference names with the objects they name

 @example
 ```ts
 await sideRefs({ context, namespace: 'refs/cli-git/kept/' });
 ```
 */
async function sideRefs({
  context,
  namespace,
}: Readonly<{
  context: ScenarioContext;
  namespace: string;
}>): Promise<readonly (readonly [
  string,
  string,
])[]> {
  return (await realGit({
    repository: context.repository,
    args: [
      'for-each-ref',
      '--format=%(refname) %(objectname)',
      namespace,
    ],
  },))
    .split('\n',)
    .filter(function nonEmpty(line,) {
      return line !== '';
    },)
    .map(function pair(line,) {
      /**
       Name and object of the reference on the line.
       */
      const [name = '', object = '',] = line.split(' ',);
      return [
        name,
        object,
      ] as const;
    },);
}

/**
 Arms the service with a fault, lets two agents commit through it, restarts it when it ended, and recovers.

 @param context - scenario context

 @param point - fault point

 @returns expectations

 @example
 ```ts
 await killServiceAt({ context, point: 'after-ref' });
 ```
 */
async function killServiceAt({
  context,
  point,
}: Readonly<{
  context: ScenarioContext;
  point: string;
}>,): Promise<Expectations> {
  /**
   The scenario's service.
   */
  const { service, } = context.repository;
  await service.restart(point,);
  await Promise.all([
    'victim.txt',
    'bystander.txt',
  ].map(async function rewrite(path,) {
    await writeWorktree({
      ...context,
      path,
      bytes: synthesizeText({
        random: context.random
          .fork(path,),
        size: FILE_BYTES,
      },),
    },);
  },),);
  /**
   The restart, which is the service manager's: it follows the end of the armed process, however long the agents take.
   */
  const restarted = service.restartAfterExit();
  /**
   Both agents start together; the one whose batch reaches the point loses its service.
   */
  const [victim, bystander,] = await Promise.all([
    startAttempt({
      ...context,
      label: 'victim',
      paths: ['victim.txt',],
      mode: 'explicit',
    },),
    startAttempt({
      ...context,
      label: 'bystander',
      paths: ['bystander.txt',],
      mode: 'explicit',
    },),
  ],);
  /**
   Settled agents.
   */
  const settled = await finishAll([
    victim,
    bystander,
  ],);
  /**
   Whether the armed service ended itself at the point.
   */
  const fired = service.log()
    .includes(`test fault at ${point}`,);
  if (fired)
    await restarted;
  /**
   The restart's recovery, then a commit that lands after it.
   */
  const recovered = await recoverAndCommit(context,);
  /**
   The references the kill left on the batch's scratch namespace, read once the run has recovered.
   */
  const scratch = await sideRefs({
    context,
    namespace: SCRATCH_REFERENCE_NAMESPACE,
  },);
  /**
   The references the kill left on the namespace a commit that did not land is kept on.
   */
  const kept = await sideRefs({
    context,
    namespace: KEPT_REFERENCE_NAMESPACE,
  },);
  /**
   Whether the point is before the branch move.
   A batch killed before it has its commit kept; one killed after it has the branch, so nothing is kept.
   */
  const beforeTheBranchMoved = (point === 'after-objects') || (point === 'after-intent');
  /**
   The one kept reference, when there is one.
   */
  const [keptReference,] = kept;
  /**
   Its name, empty when nothing is kept.
   */
  const [keptName = '',] = keptReference ?? [];
  /**
   Subject of the commit the kept reference holds, empty when nothing is kept.
   */
  const keptSubject = (keptName === '')
    ? ''
    : await realGit({
      repository: context.repository,
      args: [
        'log',
        '-1',
        '--format=%s',
        keptName,
      ],
    },);
  return [
    {
      name: 'service-fault-fired',
      holds: fired,
      detail: `the service never reached ${point}: ${service.log()}`,
    },
    allSucceeded({
      name: 'agents-succeed-after-restart',
      attempts: settled,
    },),
    ...recovered,
    {
      name: 'no-scratch-reference-left',
      holds: scratch.length === 0,
      detail: `the restart left ${String(scratch.length,)} scratch references: ${JSON.stringify(scratch,)}`,
    },
    {
      name: beforeTheBranchMoved ? 'the-unlanded-commit-is-kept' : 'the-branch-took-the-commit',
      holds: beforeTheBranchMoved ? (kept.length === 1) : (kept.length === 0),
      detail: `${String(kept.length,)} kept references: ${JSON.stringify(kept,)}`,
    },
    {
      name: 'the-kept-commit-carries-an-agents-token',
      holds: (keptName === '')
        ? (!beforeTheBranchMoved)
        : (keptSubject.includes(victim.token,) || keptSubject.includes(bystander.token,)),
      detail: `the kept reference holds "${keptSubject}"`,
    },
  ];
}

/**
 Builds the scenario for one fault point.

 @param point - fault point

 @param instant - the instant of a batch that the point names

 @returns scenario definition

 @example
 ```ts
 faultScenario({ point: 'after-ref', instant: 'the branch moved' });
 ```
 */
function faultScenario({
  point,
  instant,
}: Readonly<{
  point: string;
  instant: string;
}>,): ScenarioDefinition {
  return {
    name: `sigkill-service-${point}`,
    group: 'concurrency',
    // The agents' commits touch different files, so a retry after the restart never has a branch to lose a race on.
    replayPlumbing: 'unused',
    summary: `SIGKILL the commit service at ${point} (${instant}) while two agents commit, restart it, recover`,
    repository(random,): RepositoryOptions {
      return repositoryOptions({
        seedFiles: seedTexts({
          random,
          paths: [
            'victim.txt',
            'bystander.txt',
            'follow-up.txt',
          ],
        },),
        afterCommitRecords: true,
      },);
    },
    async run(context,): Promise<Expectations> {
      return await killServiceAt({
        context,
        point,
      },);
    },
  };
}

//endregion Workload

/**
 Service fault-point scenarios in the order a batch reaches its points.
 */
export const PHASE_KILL_SCENARIOS: readonly ScenarioDefinition[] = FAULT_POINTS.map(faultScenario,);
