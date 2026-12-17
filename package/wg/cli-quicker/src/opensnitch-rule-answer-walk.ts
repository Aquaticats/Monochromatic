/**
 The OpenSnitch 1.8.0 rule walk, including branches for conditions this command cannot decide.

 The walk follows `FindFirstMatch` in `daemon/rule/loader.go` at tag `v1.8.0`:
 reject, deny, and precedence rules end the walk on a match,
 while the last matching allow is remembered otherwise.
 A condition this command cannot decide branches:
 the branch where it does not match keeps walking,
 and the branch where it matches applies its action.
 When every branch ends in the same verdict that verdict is the answer,
 and `not known` appears only when the branches disagree.

 @module
 */

import {
  evaluateOperator,
} from './opensnitch-rule-operator-evaluate.ts';
import type {
  LoadedRule,
  OpenSnitchRuleSet,
  RuleAnswer,
} from './opensnitch-rule-answer.ts';
import type { RuleSubject, } from './opensnitch-rule-operator.ts';

/**
 One state of the rule walk when a condition may match or may not match.
 */
export type WalkState =
  | {
    /**
     No rule has ended the walk yet in this branch.
     */
    readonly kind: 'undecided';

    /**
     Last matching non-precedence allow rule in this branch.
     */
    readonly last?: LoadedRule;
  }
    | {
    /**
     A rule ended the walk in this branch.
     */
      readonly kind: 'done';

    /**
     Answer this branch gives.
     */
      readonly answer: RuleAnswer;
    };

/**
 Answer state after a rule matches.

 @param rule - Matching rule.

 @returns Done answer or undecided state carrying the rule.

 @example
 ```ts
 advanceMatchedRule({ rule });
 ```
 */
function advanceMatchedRule({ rule, }: { readonly rule: LoadedRule; },): WalkState {
  if (rule.action === 'allow') {
    if (rule.precedence) {
      return {
        kind: 'done',
        answer: {
          verdict: 'allow',
          rule,
          description: rule.description,
        },
      };
    }
    return {
      kind: 'undecided',
      last: rule,
    };
  }
  if (rule.action === 'deny') {
    return {
      kind: 'done',
      answer: {
        verdict: 'deny',
        rule,
        description: rule.description,
      },
    };
  }
  if (rule.action === 'reject') {
    return {
      kind: 'done',
      answer: {
        verdict: 'reject',
        rule,
        description: rule.description,
      },
    };
  }
  return {
    kind: 'done',
    answer: {
      verdict: 'not known',
      rule,
      description: rule.description,
      reason: `action ${JSON.stringify(rule.action,)} is not one of allow, deny, reject`,
    },
  };
}

/**
 Key that recognises equivalent walk states so uncertain rules do not multiply them.

 @param state - One walk state.

 @returns Stable key.

 @example
 ```ts
 walkStateKey({ state });
 ```
 */
function walkStateKey({ state, }: { readonly state: WalkState; },): string {
  if (state.kind === 'done') {
    /**
     Key of the rule in this answer, empty when no rule decided it.
     */
    const ruleKey = state.answer
      .rule
      ?.key
      ?? '';
    return [
      'done',
      state.answer
        .verdict,
      ruleKey,
      state.answer
        .reason
        ?? '',
    ].join('\u0000',);
  }
  return [
    'undecided',
    state.last
      ?.key
      ?? '',
  ].join('\u0000',);
}

/**
 Keeps the first state of each kind and last rule, preserving order.

 @param states - States after one rule.

 @returns Distinct states in order.

 @example
 ```ts
 distinctWalkStates({ states });
 ```
 */
function distinctWalkStates({ states, }: { readonly states: readonly WalkState[]; },): readonly WalkState[] {
  /**
   Keys already kept.
   */
  const seen = new Set<string>();
  /**
   States kept in order.
   */
  const kept: WalkState[] = [];
  for (const state of states) {
    /**
     Key of this state.
     */
    const key = walkStateKey({ state, },);
    if (seen.has(key,))
      continue;
    seen.add(key,);
    kept.push(state,);
  }
  return kept;
}

/**
 Outcome of matching one rule for the subject.

 @param rule - Rule to match.

 @param subject - Subject to match.

 @returns Match, no match, or why it cannot be decided.

 @example
 ```ts
 matchOneRule({ rule, subject });
 ```
 */
function matchOneRule(
  {
    rule,
    subject,
  }: {
    readonly rule: LoadedRule;
    readonly subject: RuleSubject;
  },
): {
  readonly match: 'match' | 'no match' | 'not known';
  readonly reason?: string
} {
  if (rule.status === 'uncertain') {
    return {
      match: 'not known',
      reason: rule.reason ?? 'rule cannot be decided here',
    };
  }
  if (rule.operator === undefined) {
    return {
      match: 'not known',
      reason: 'rule operator is not available here',
    };
  }
  return evaluateOperator({
    operator: rule.operator,
    subject,
  },);
}

/**
 Answers what the daemon would do for one program subject.

 @param ruleSet - Enabled rules in the daemon's walk order.

 @param subject - Program path, command line and connection question.

 @returns Allow, deny, reject, ask, or that the answer is not known.

 @example
 ```ts
 answerSubject({ ruleSet, subject });
 ```
 */
export function answerSubject(
  {
    ruleSet,
    subject,
  }: {
    readonly ruleSet: OpenSnitchRuleSet;
    readonly subject: RuleSubject;
  },
): RuleAnswer {
  /**
   First rule file this run could not read.
   */
  const [unreadable,] = ruleSet.unreadable;
  if (unreadable !== undefined) {
    /**
     Other unreadable rule files beyond the first.
     */
    const others = ruleSet.unreadable
      .length
      - 1;
    return {
      verdict: 'not known',
      reason: `${unreadable.readFailure ?? `could not read ${unreadable.path}`}; `
        + `run this command as root to read the daemon's rules${
         others > 0 ? `; ${String(others,)} more rule file(s) could not be read` : ''}`,
    };
  }
  /**
   Walk states in branch order,
   with the not-matching branch of an uncertain rule before its matching branch.
   */
  const walk: { states: WalkState[]; } = {
    states: [{ kind: 'undecided', },],
  };
  /**
   First uncertain rule met,
   named when the branches disagree.
   */
  const firstUnknown: {
    rule?: LoadedRule;
    reason?: string;
  } = {};
  for (const rule of ruleSet.rules) {
    /**
     Match outcome of this rule for the subject.
     */
    const outcome = matchOneRule({
      rule,
      subject,
    },);
    if ((outcome.match === 'not known') && (firstUnknown.rule === undefined)) {
      firstUnknown.rule = rule;
      firstUnknown.reason = outcome.reason ?? 'rule cannot be decided here';
    }
    /**
     States after this rule,
     expanding each undecided state for an uncertain condition.
     */
    const next: WalkState[] = [];
    for (const state of walk.states) {
      if (state.kind === 'done') {
        next.push(state,);
        continue;
      }
      if (outcome.match === 'no match') {
        next.push(state,);
        continue;
      }
      if (outcome.match === 'match') {
        next.push(advanceMatchedRule({ rule, },),);
        continue;
      }
      next.push(
        state,
        advanceMatchedRule({ rule, },),
      );
    }
    walk.states = [...distinctWalkStates({ states: next, },),];
  }
  /**
   Answer of every remaining branch.
   */
  const outcomes: RuleAnswer[] = walk.states
    .map(function finishState(state,): RuleAnswer {
      if (state.kind === 'done')
        return state.answer;
      if (state.last !== undefined) {
        /**
         Last matching allow rule in this branch.
         */
        const { last, } = state;
        return {
          verdict: 'allow',
          rule: last,
          description: last.description,
        };
      }
      return {
        verdict: 'ask',
        reason: 'no rule matches',
      };
    },);
  /**
   Distinct verdicts branches can give, in branch order.
   */
  const verdicts = [...new Set(outcomes
    .map(function verdictOf(outcome,): RuleAnswer['verdict'] {
      return outcome.verdict;
    },),),];
  /**
   First branch's answer.
   */
  const [first] = outcomes;
  if ((verdicts.length === 1) && (first !== undefined))
    return first;
  /**
   Rule whose unknown condition makes the branches disagree.
   */
  const uncertainRule = firstUnknown.rule;
  /**
   Possible verdicts joined for the diagnostic.
   */
  const possible = verdicts.join(', ',);
  return {
    verdict: 'not known',
    ...(uncertainRule === undefined
      ? {}
      : {
        rule: uncertainRule,
        description: uncertainRule.description,
      }),
    reason: uncertainRule === undefined
      ? `branches give different answers (${possible})`
      : `rule ${uncertainRule.displayName} cannot be decided here: ${firstUnknown.reason ?? 'condition is not known'}; possible answers: ${possible}`,
  };
}
