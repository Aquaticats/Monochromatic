// Builds the log text that shows what a test said when its guard-case answer was not the one expected.
import type { GuardCasePhase } from './run-guard-cases.types.ts';

/**
 How many trailing characters of an unexpected test run's output the log shows.
 4_000 holds the whole 3514-byte nextest failure capture in package/git-policy/cli.container-tests/fixtures/rented-try/try-tests-red.txt, panic messages included, while keeping a run of more than a hundred cases bounded.
 */
const UNEXPECTED_OUTPUT_CHARACTERS = 4_000;

/**
 Builds the report for one unexpected guard-case answer.
 
 @returns header naming the case, phase, and test, followed by the output's end and a cut notice when cut
 
 @param input - case name, test name, phase, and observed test output
 
 @internal
 */
export function unexpectedAnswerReport(input: {
  readonly name: string;
  readonly test: string;
  readonly phase: GuardCasePhase;
  readonly output: string;
}): string {
  /**
   The name, test name, phase, and output from the input.
   */
  const {
    name,
    test,
    phase,
    output
  } = input;
  /**
   Whether the output is longer than the shown tail.
   */
  const cut = output.length > UNEXPECTED_OUTPUT_CHARACTERS;
  /**
   The output text shown under the header.
   */
  const shown = cut
    ? output.slice(-UNEXPECTED_OUTPUT_CHARACTERS)
    : output;
  /**
   What the header says about how much of the output follows.
   */
  const extent = cut
    ? `showing the last ${UNEXPECTED_OUTPUT_CHARACTERS} of ${output.length} characters`
    : 'its whole output';
  /**
   The line identifying the case, phase, and test whose answer was unexpected.
   */
  const header = `guard case "${name}" (test ${test}) got an unexpected answer in phase ${phase}; ${extent}:`;
  return `${header}\n${shown}`;
}

/**
 Logs the report for one unexpected guard-case answer.
 
 @param input - case, phase, and observation whose answer was unexpected
 
 @internal
 */
export function logUnexpectedAnswer(input: {
  readonly item: {
    readonly name: string;
    readonly test: string;
  };
  readonly phase: GuardCasePhase;
  readonly observation: {
    readonly output: string;
  };
}): void {
  /**
   The case, phase, and observation from the input.
   */
  const {
    item,
    phase,
    observation
  } = input;
  console.log(unexpectedAnswerReport({
    name: item.name,
    test: item.test,
    phase,
    output: observation.output
  }));
}
