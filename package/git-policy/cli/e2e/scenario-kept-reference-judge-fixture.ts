/**
 The judgement the service phase-kill scenarios make of the kept references a kill leaves:
 the recovered commit must be kept and readable,
 carry exactly one agent token,
 and be pruned only for the rule that a branch reached it.

 @module
 */

import {
  KEPT_REFERENCE_NAMESPACE,
  KEPT_REFERENCE_PRUNED_WHY_REACHED_BRANCH,
  KEPT_REFERENCE_RESCUE_SUFFIX,
  type KeptReferenceRead,
  type PrunedKeptReference,
} from './scenario-kept-reference-fixture.ts';

//region Constants

/**
 Prefix of every attempt token the harness puts in a commit message.
 */
const ATTEMPT_TOKEN_PREFIX = 'E2E-TOKEN-';

//endregion Constants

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

//region Types

/**
 One scenario expectation.
 */
export type KeptReferenceExpectation = Readonly<{
  /**
   Expectation name the report shows.
   */
  name: string;
  /**
   Whether the expectation held.
   */
  holds: boolean;
  /**
   What was observed.
   */
  detail: string;
}>;

/**
 What one kill left for the kept-reference judgement.
 */
export type KeptReferenceVerdictInput = Readonly<{
  /**
   Whether the kill came before the branch move.
   */
  beforeTheBranchMoved: boolean;
  /**
   Kept references read after recovery.
   */
  duringRecovery: readonly KeptReferenceRead[];
  /**
   Kept references read at the end.
   */
  final: readonly KeptReferenceRead[];
  /**
   Pruned kept reference log records.
   */
  pruned?: readonly PrunedKeptReference[];
  /**
   Commit IDs any local branch, remote-tracking reference or tag reaches.
   */
  reachable?: ReadonlySet<string>;
  /**
   Tokens of the agents that could have built the kept commit.
   */
  tokens: readonly string[];
}>;

/**
 What became of the commit the recovery kept.
 */
type Preserved = Readonly<{
  /**
   Whether the commit is accounted for.
   */
  holds: boolean;
  /**
   What was observed.
   */
  detail: string;
}>;

//endregion Types

//region Helpers

/**
 What happened to the recovered reference once the branch moved onward.

 @param target - the kept reference read after recovery

 @param final - kept references read at the end

 @param pruned - pruned kept reference log records

 @param reachable - commit IDs any local branch, remote-tracking reference or tag reaches

 @returns whether the commit is accounted for and why

 @example
 ```ts
 preservedOf({ target, final: [], pruned: [], reachable: new Set() });
 ```
 */
function preservedOf({
  target,
  final,
  pruned,
  reachable,
}: Readonly<{
  target: KeptReferenceRead;
  final: readonly KeptReferenceRead[];
  pruned: readonly PrunedKeptReference[];
  reachable: ReadonlySet<string>;
}>): Preserved {
  if (final.length === 1) {
    /**
     The one kept reference still standing at the end.
     */
    const [only,] = final;
    /**
     Whether it is the same readable reference read after recovery.
     */
    const same = (only !== undefined)
      && (only.name === target.name)
      && (only.object === target.object)
      && (only.subject !== undefined)
      && (only.subject !== '')
      && (pruned.length === 0);
    return {
      holds: same,
      detail: same
        ? `${target.name} at ${target.object} holds "${only?.subject ?? ''}"`
        : `the kept reference changed or a pruning record unexpectedly appeared after recovery: ${JSON.stringify(only ?? null,)}; pruned ${JSON.stringify(pruned,)}`,
    };
  }
  if (final.length > 0)
    return {
      holds: false,
      detail: `${String(final.length,)} kept references at the end: ${JSON.stringify(final,)}`,
    };
  /**
   Pruning records that name the recovered reference and commit.
   */
  const matching = pruned.filter(function sameReference(record,) {
    return (record.reference === target.name)
      && (record.commit === target.object);
  },);
  /**
   The one matching pruning record, when there is one.
   */
  const [record,] = matching;
  if ((matching.length !== 1) || (record === undefined))
    return {
      holds: false,
      detail: `${target.name} at ${target.object} is gone without its pruning record: ${JSON.stringify(pruned,)}`,
    };
  if (record.why !== KEPT_REFERENCE_PRUNED_WHY_REACHED_BRANCH)
    return {
      holds: false,
      detail: `${target.name} at ${target.object} was pruned as ${record.why}`,
    };
  if (!reachable.has(target.object,))
    return {
      holds: false,
      detail: `${target.name} at ${target.object} was recorded as pruned for reached-a-branch, but no local branch, remote-tracking reference or tag reaches ${target.object}`,
    };
  return {
    holds: true,
    detail: `${target.name} at ${target.object} was pruned once a branch reached it`,
  };
}

//endregion Helpers

//region Judging

/**
 Judges the kept references a service-kill scenario left, from the observation after recovery and the final state.

 @param beforeTheBranchMoved - whether the kill came before the branch move

 @param duringRecovery - kept references read after recovery

 @param final - kept references read at the end

 @param pruned - pruned kept reference log records

 @param reachable - commit IDs any local branch, remote-tracking reference or tag reaches

 @param tokens - tokens of the agents that could have built the kept commit

 @returns expectations about the unlanded commit, its token, and the final kept references

 @example
 ```ts
 judgeKeptReferences({ beforeTheBranchMoved: true, duringRecovery: [], final: [], tokens: [] });
 ```
 */
export function judgeKeptReferences({
  beforeTheBranchMoved,
  duringRecovery,
  final,
  pruned = [],
  reachable = new Set<string>(),
  tokens,
}: KeptReferenceVerdictInput,): readonly KeptReferenceExpectation[] {
  if (!beforeTheBranchMoved) {
    /**
     Whether no kept reference was expected after the branch moved and none stands.
     */
    const none = (duringRecovery.length === 0)
      && (final.length === 0)
      && (pruned.length === 0);
    return [
      {
        name: 'the-branch-took-the-commit',
        holds: none,
        detail: `${String(final.length,)} kept references at the end: ${JSON.stringify(final,)}; ${String(pruned.length,)} pruned kept records: ${JSON.stringify(pruned,)}`,
      },
      {
        name: 'the-kept-commit-carries-an-agents-token',
        holds: none,
        detail: none
          ? 'the branch took the commit and no kept reference stands'
          : `unexpected kept state after the branch moved: ${JSON.stringify(final,)}`,
      },
    ];
  }
  /**
   The commit the recovery kept: the one reference read then, or the first final one when recovery was not observed.
   */
  const target = duringRecovery.length === 1 ? duringRecovery[0] : final[0];
  if (duringRecovery.length !== 1)
    return [
      {
        name: 'the-unlanded-commit-is-kept',
        holds: false,
        detail: `${String(duringRecovery.length,)} kept references seen during recovery: ${JSON.stringify(duringRecovery,)}`,
      },
      {
        name: 'the-kept-commit-carries-an-agents-token',
        holds: false,
        detail: 'no single kept reference was seen after recovery',
      },
    ];
  if (target === undefined)
    return [
      {
        name: 'the-unlanded-commit-is-kept',
        holds: false,
        detail: 'the recovered reference cannot be read',
      },
      {
        name: 'the-kept-commit-carries-an-agents-token',
        holds: false,
        detail: 'no kept reference was read after recovery',
      },
    ];
  /**
   Whether the recovered commit's subject is readable.
   */
  const readable = (target.unreadable === undefined)
    && (target.subject !== undefined)
    && (target.subject !== '');
  /**
   Subject the recovered commit carries, empty when unreadable.
   */
  const subject = target.subject ?? '';
  /**
   Whether the recovered reference carries a kept reference name.
   */
  const namedKept = isKeptReferenceName(target.name,);
  /**
   Whether the recovered commit's subject carries exactly one of the agents' tokens.
   */
  const tokenHolds = namedKept
    && readable
    && subjectCarriesOneOfAttemptTokens({
      subject,
      tokens,
    },);
  if ((!namedKept) || (!readable))
    return [
      {
        name: 'the-unlanded-commit-is-kept',
        holds: false,
        detail: !namedKept
          ? `the recovered reference is not a kept reference name: ${JSON.stringify(target,)}`
          : `the kept reference ${target.name} names ${target.object} that cannot be read: ${target.unreadable ?? 'no commit subject'}`,
      },
      {
        name: 'the-kept-commit-carries-an-agents-token',
        holds: tokenHolds,
        detail: `the kept reference holds "${subject}"`,
      },
    ];
  /**
   What happened to the recovered commit once the branch moved onward.
   */
  const preserved = preservedOf({
    target,
    final,
    pruned,
    reachable,
  },);
  return [
    {
      name: 'the-unlanded-commit-is-kept',
      holds: preserved.holds,
      detail: preserved.detail,
    },
    {
      name: 'the-kept-commit-carries-an-agents-token',
      holds: tokenHolds,
      detail: `the kept reference holds "${subject}"`,
    },
  ];
}

//endregion Judging
