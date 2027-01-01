// Judges one guard run and builds the verdicts a case can get.
import type {
  GuardCaseVerdict,
  GuardTestCase,
  GuardTestObservation,
  PassJudgement,
  RemovalJudgement
} from './run-guard-cases.types.ts';

/**
 The reason a case with a red baseline gets.
 */
export const BASELINE_RED_REASON = 'its test is red with the safeguard in place';

/**
 The reason a case whose test stays green without its safeguard gets.
 */
export const STAYS_GREEN_REASON = 'its test stays green without the safeguard';

/**
 The reason a case whose test stays red after restoration gets.
 */
export const RESTORED_RED_REASON = 'its test stays red after the safeguard is restored';

/**
 The reason a case gets when a run printed no test summary, so its test cannot have shown anything.
 */
export const NEVER_RAN_REASON = 'its test never ran: the run ended before it, as when the code does not compile';

/**
 The reason a case that passed all three phases gets.
 */
export const PASSED_REASON = 'its test passes with the safeguard, fails without it, and passes again after restoration';

/**
 The reason a control case that passed its baseline gets.
 */
export const BASELINE_PASS_REASON = 'its baseline test passes';

/**
 The sentinel for a run that matched one test.
 */
const NO_MATCH_PROBLEM: unique symbol = Symbol('run matched one test');

/**
 The reason a matched-test count adds to a red verdict.
 
 @returns the reason, or its absence sentinel
 
 @param observation - one run's observation
 
 @internal
 */
function matchProblemReason(observation: GuardTestObservation): string | typeof NO_MATCH_PROBLEM {
  if (observation.match === 'unread') return NEVER_RAN_REASON;
  if (observation.match === 'none') return 'its test name matches no test';
  if (observation.match === 'several') return 'its test name matches more than one test';
  return NO_MATCH_PROBLEM;
}

/**
 The failure texts a case expects to see when its safeguard is removed.
 
 @returns the expected texts, with an empty expectation represented as an empty string
 
 @param item - guard case
 
 @internal
 */
export function expectedTextsOf(item: GuardTestCase): readonly string[] {
  if (item.failure === undefined) return [''];
  return (typeof item.failure) === 'string' ? [item.failure] : item.failure;
}

/**
 Whether a removed run printed every or at least one expected failure text.
 
 @returns the missing expected texts; empty when the case accepted the removal
 
 @param input - guard case, removed run observation, and failure text mode
 
 @internal
 */
function missingFailureTexts(input: {
  readonly item: GuardTestCase;
  readonly observation: GuardTestObservation;
  readonly failureMode: 'some' | 'every';
}): readonly string[] {
  /**
   The texts this case expects when its safeguard is removed.
   */
  const expected = expectedTextsOf(input.item);
  /**
   The expected texts the run did not print.
   */
  const missing = expected.filter(function missingText(text) {
    return !input.observation
      .output
      .includes(text);
  });
  if (input.failureMode === 'every') return missing.length === 0 ? [] : missing;
  return missing.length < expected.length ? [] : expected;
}

/**
 Judges a baseline or restored run that must pass.
 
 @returns whether the run passed and, when red, why
 
 @param input - run observation and the reason a failed test gets
 
 @internal
 */
export function judgePass(input: {
  readonly observation: GuardTestObservation;
  readonly redReason: string;
}): PassJudgement {
  /**
   The reason the run matched no one test.
   */
  const problem = matchProblemReason(input.observation);
  if (problem !== NO_MATCH_PROBLEM) return {
    accepted: false,
    reason: problem
  };
  if (input.observation
    .passed) return {
      accepted: true
    };
  return {
    accepted: false,
    reason: input.redReason
  };
}

/**
 Judges a removed-guard run that must fail with its expected text.
 
 @returns whether the run accepted the removal and, when red, why
 
 @param input - guard case, removed run observation, and failure text mode
 
 @internal
 */
export function judgeRemoved(input: {
  readonly item: GuardTestCase;
  readonly observation: GuardTestObservation;
  readonly failureMode: 'some' | 'every';
}): RemovalJudgement {
  /**
   The reason the run matched no one test.
   */
  const problem = matchProblemReason(input.observation);
  if (problem !== NO_MATCH_PROBLEM) return {
    accepted: false,
    reason: problem
  };
  if (input.observation
    .passed) return {
      accepted: false,
      reason: STAYS_GREEN_REASON
    };
  /**
   The expected failure texts the run did not print.
   */
  const missing = missingFailureTexts(input);
  if (missing.length === 0) return {
    accepted: true
  };
  /**
   The missing expected texts, quoted for the verdict.
   */
  const quoted = missing.map(function quotedText(text) {
    return JSON.stringify(text);
  })
    .join(', ');
  return {
    accepted: false,
    reason: `its test fails without the safeguard but does not print the expected text ${quoted}`
  };
}

/**
 Builds one red verdict.
 
 @returns red verdict
 
 @param input - guard case name and what did not match
 
 @internal
 */
export function redVerdict(input: {
  readonly name: string;
  readonly reason: string;
}): GuardCaseVerdict {
  return {
    guardCase: input.name,
    verdict: 'red',
    reason: input.reason
  };
}

/**
 Builds one passed verdict.
 
 @returns passed verdict
 
 @param input - guard case name and what passed
 
 @internal
 */
export function passedVerdict(input: {
  readonly name: string;
  readonly reason: string;
}): GuardCaseVerdict {
  return {
    guardCase: input.name,
    verdict: 'passed',
    reason: input.reason
  };
}

/**
 Turns a pass judgement into the case's verdict.
 
 @returns passed verdict or the red verdict with its reason
 
 @param input - guard case name and pass judgement
 
 @internal
 */
export function verdictForPass(input: {
  readonly name: string;
  readonly judgement: PassJudgement;
}): GuardCaseVerdict {
  return input.judgement
    .accepted
    ? passedVerdict({
      name: input.name,
      reason: PASSED_REASON
    })
    : redVerdict({
      name: input.name,
      reason: input.judgement
        .reason
    });
}
