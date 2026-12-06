/**
 Where a push run's scan baseline comes from, and which of the offered commits may serve as one.

 A push scans the tree-to-tree delta from a validated-tree watermark: the head commit of the newest ancestor of this run's
 head that an earlier successful `push` run of this same workflow already proved, and whose committed workflow revision
 carries the semantics marker. Only a successful run establishes such a baseline, so a cancelled, failed or timed-out run
 can never hide its changes from later runs; a revision from before the marker scanned only its own push range, so its head
 is not a validated tree. With no suitable candidate the run scans the current tree, the only coverage-safe answer.

 The candidates come from one source, behind the interface {@link BaselineCandidateSource}, because the next round replaces
 "a successful `push` run of this exact workflow" with a per-check record read through the jobs API. Everything below the
 interface asks the same questions of any source: is this commit here, does this head descend from it, did its revision
 carry the marker, and how far is it from the head.

 @module
 */

import { runChild, } from './forbidden-strings-scan-child-processes.ts';
import {
  commitDescends,
  commitDistance,
  commitPresent,
  committedFileText,
} from './forbidden-strings-scan-git-baseline-questions.ts';

/**
 The workflow file whose committed revision decides whether a run's head tree is a validated tree.
 */
export const WORKFLOW_FILE_PATH = '.github/workflows/forbidden-strings.yml';

/**
 The marker a committed workflow revision carries when its push runs scan the tree-to-tree delta from their baseline.

 Any change to what a push run covers must bump this marker in the same commit, so a revision that covers less can never
 stand as a baseline for one that covers more. `doc/decision/forbidden-strings-ci-scan-watermark.md` states the rule.
 */
export const VALIDATED_TREE_MARKER = 'validated-tree-watermark-v1';

/**
 The file name GitHub lists this workflow's runs under.
 */
const WORKFLOW_FILE_NAME = 'forbidden-strings.yml';

/**
 How many runs of this workflow the listing is asked for, newest first.
 */
const CANDIDATE_RUN_LIMIT = 50;

/**
 The event whose runs establish a baseline: only a push to the branch proves the head tree.
 */
const BASELINE_EVENT = 'push';

/**
 The conclusion only a run that carried its whole scan through has.
 */
const BASELINE_CONCLUSION = 'success';

/**
 Where the commits that may serve as a baseline are read, and what each one is asked.

 The scan asks one implementation for the head commits of runs that may have proved a tree; which runs those are is the
 implementation's business, and a later round answers it from a per-check record instead of the run list.
 */
export type BaselineCandidateSource = {
  /**
   Lists the head commits of the runs that may have validated a tree, newest first.
   
   @returns One commit name per run; a run whose head is no longer in the checkout may appear here and is checked below
   
   @throws {@link BaselineUnavailableError} When the list cannot be read at all
   */
  readonly listCandidateHeads: () => Promise<readonly string[]>;
};

/**
 The run list could not be read, so no run's head is known to be a validated tree.

 The scan answers this the way it answered a failing `gh run list` before: it says so in a notice and scans the current
 tree, because the current tree is the only coverage-safe scope when validation state is unknown.
 */
export class BaselineUnavailableError extends Error {
  /**
   Creates the failure.

   @param message - What was asked and what answered
   */
  public constructor(message: string,) {
    super(message,);
    this.name = 'BaselineUnavailableError';
  }
}

/**
 Reads the candidate heads from this workflow's run list through `gh`, filtered the way the run list filters them.

 Dropping any one of the filters lets a run that proved nothing into the candidate list: a cancelled run never proved its
 head, another workflow's run proves nothing about this scan, and a pull-request run proved only its own pull-request
 diff. The filters therefore stay named here, in one command line.

 @param repository - The repository, `owner/name` as GitHub's own variables give it

 @param branch - The branch whose runs count

 @returns A source that lists the run heads

 @example
 ```ts
 const source = ghRunListCandidateSource({ repository, branch, });
 const heads = await source.listCandidateHeads();
 ```
 */
export function ghRunListCandidateSource(
  {
    repository,
    branch,
  }: {
    readonly repository: string;
    readonly branch: string;
  },
): BaselineCandidateSource {
  return {
    async listCandidateHeads(): Promise<readonly string[]> {
      /**
       What `gh run list` printed.
       */
      const outcome = await runChild({
        file: 'gh',
        args: [
          'run',
          'list',
          '--repo',
          repository,
          '--workflow',
          WORKFLOW_FILE_NAME,
          '--branch',
          branch,
          '--event',
          BASELINE_EVENT,
          '--status',
          BASELINE_CONCLUSION,
          '--limit',
          String(CANDIDATE_RUN_LIMIT,),
          '--json',
          'headSha',
          '--jq',
          '.[].headSha',
        ],
        cwd: process.cwd(),
        stdout: 'capture',
        stderr: 'capture',
      },);
      if (outcome.status !== 0) {
        throw new BaselineUnavailableError(
          `\`gh run list\` ended with status ${String(outcome.status,)}${outcome.stderr === '' ? '' : `: ${outcome.stderr
            .trimEnd()}`}`,
        );
      }
      return outcome.stdout
        .toString('utf8',)
        .split('\n',)
        .filter(function isCommitName(line: string,) {
          return line !== '';
        },);
    },
  };
}

/**
 One commit that may serve as the scan's baseline.
 */
export type ValidatedBaseline = {
  /**
   The commit whose tree an earlier successful run proved.
   */
  readonly commit: string;
};

/**
 Chooses the validated baseline nearest to the head, or says there is none.

 @param candidates - The head commits the source listed, newest first

 @param head - This run's own commit

 @param cwd - The checkout the questions are asked of

 @returns The nearest ancestor whose revision carries the marker, or nothing when there is none

 @throws {@link Error} When Git cannot answer a question about a candidate it holds

 @example
 ```ts
 const baseline = await selectValidatedBaseline({ candidates, head, cwd, });
 ```
 */
export async function selectValidatedBaseline(
  {
    candidates,
    head,
    cwd,
  }: {
    readonly candidates: readonly string[];
    readonly head: string;
    readonly cwd: string;
  },
): Promise<MaybeBaseline> {
  /**
   What each candidate answered: its distance from the head when it may serve as a baseline, and nothing when it may not.
   */
  const answers = await Promise.all(candidates.map(function ask(candidate: string,) {
    return candidateDistance({
      candidate,
      head,
      cwd,
    },);
  },),);
  /**
   Every candidate that may serve, with its distance.
   */
  const serving = answers.filter(function serves(answer: CandidateAnswer,): answer is BaselineDistance {
    return answer.serves;
  },);
  if (serving.length === 0)
    return {};
  /**
   The nearest serving commit, which is the one this run's delta starts from.
   */
  const [nearest,] = [...serving,].toSorted(function nearerFirst(
    left: BaselineDistance,
    right: BaselineDistance,
  ) {
    return left.distance - right.distance;
  },);
  if (nearest === undefined)
    return {};
  return { commit: nearest.commit, };
}

/**
 One candidate's answer: it may serve as a baseline at that distance, or it may not.
 */
type CandidateAnswer =
  | { readonly serves: false }
    | BaselineDistance;

/**
 A candidate that may serve as the baseline, and how many commits separate it from the head.
 */
type BaselineDistance = {
  /**
   Whether this answer names a baseline; always true, so a reader narrows on it as the other arm of
   {@link CandidateAnswer}.
   */
  readonly serves: true;
  /**
   The commit whose tree an earlier successful run proved.
   */
  readonly commit: string;
  /**
   How many commits separate it from this run's head.
   */
  readonly distance: number;
};

/**
 Asks one candidate whether it may serve as the scan's baseline, and how far it sits from the head.

 @param candidate - The head commit an earlier run reported

 @param head - This run's own commit

 @param cwd - The checkout the questions are asked of

 @returns That it may not serve, or its distance from the head

 @example
 ```ts
 const answer = await candidateDistance({ candidate, head, cwd });
 ```
 */
async function candidateDistance(
  {
    candidate,
    head,
    cwd,
  }: {
    readonly candidate: string;
    readonly head: string;
    readonly cwd: string;
  },
): Promise<CandidateAnswer> {
  // A head that is not in this checkout may belong to a rewritten or pruned history, and proves nothing here.
  if (!(await commitPresent({
    commit: candidate,
    cwd,
  },)))
    return { serves: false, };
  if (!(await commitDescends({
    ancestor: candidate,
    descendant: head,
    cwd,
  },)))
    return { serves: false, };
  /**
   That revision's own copy of the workflow, which says whether its push runs proved their head tree.
   */
  const revision = await committedFileText({
    commit: candidate,
    path: WORKFLOW_FILE_PATH,
    cwd,
  },);
  if (!revision.text
    .includes(VALIDATED_TREE_MARKER,))
    return { serves: false, };
  return {
    serves: true,
    commit: candidate,
    distance: await commitDistance({
      from: candidate,
      to: head,
      cwd,
    },),
  };
}

/**
 The answer to "which commit is the baseline": one, or none at all.
 */
export type MaybeBaseline = {
  /**
   The validated baseline, absent when no listed run proved a tree.
   */
  readonly commit?: string;
};
