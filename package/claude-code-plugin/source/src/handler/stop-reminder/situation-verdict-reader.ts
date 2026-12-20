/**
 The Jev response reader: validates a Decisions response body into the situation verdict the stop
 handler acts on. @module
 */

import {
  EVIDENCE_QUESTIONS,
  STEP_DEPENDENCY_QUESTION,
  type SituationEvidence,
  type StepDependencyVote,
} from './evidence-questions.ts';
import {
  ANSWER_COUNT,
  OWNERSHIP_QUESTION,
  QUESTION_NAME,
  REQUESTED_MODEL,
  SERVED_MODEL,
  SITUATIONS,
  type Situation,
  WORK_LABELS,
  type WorkLabel,
} from './situation-questions.ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { isRecord, } from '@monochromatic-dev/type-guard-core/ts';
import {
  DISTRIBUTION_TOLERANCE,
  JudgeResponseError,
  logger,
} from './situation-judge-contract.ts';

//region Response

/**
 Jev's validated reading of one message.
 */
type SituationVerdict = {
  /**
   Corroborating answers, absent for refused questions.
   */
  readonly evidence?: SituationEvidence;
  /**
   Whether the reply's next step depends on a running job; present only when the question was asked and answered.
   */
  readonly stepDependency?: StepDependencyVote;
  /**
   Optional evidence for choosing between the two work reminders.
   */
  readonly ownership?: {
    readonly choice: WorkLabel;
    readonly probability: number;
  };
  /**
   Label Jev chose.
   */
  readonly situation: Situation;

  /**
   Probability Jev assigned to the chosen label.

   Not the response's separate `confidence` field, which auto-mode records as
   independent and does not admit on.
   */
  readonly probability: number;

  /**
   Probability for every label, kept for the verdict log.
   */
  readonly probabilities: Readonly<Record<Situation, number>>;
};

/**
 Reads one probability entry, rejecting values outside zero through one.

 @param entry - parsed `probabilities` element

 @returns label and probability

 @throws JudgeResponseError when the entry is malformed

 @example
 ```ts
 probabilityEntry({ value: 'work_closed', probability: 0.9 }); // ['work_closed', 0.9]
 ```
 */
function probabilityEntry(entry: unknown,): readonly [
  string,
  number,
] {
  if (!isRecord(entry,)) {
    throw new JudgeResponseError('Jev probability entry is not an object',);
  }
  /**
   Label and score pulled from the entry for checking.
   */
  const {
    value,
    probability,
  } = entry;
  if (((typeof value) !== 'string') || ((typeof probability) !== 'number')
    || (probability < 0)
    || (probability > 1)) {
    throw new JudgeResponseError('Jev probability entry needs a text label and a score between zero and one',);
  }
  return [
    value,
    probability,
  ];
}

/**
 Parses a response body as JSON.

 @param raw - response body text

 @returns parsed JSON

 @throws JudgeResponseError when the body is not JSON

 @example
 ```ts
 parseJson('{}'); // {}
 ```
 */
function parseJson(raw: string,): unknown {
  try {
    return JSON.parse(raw,);
  }
  catch (error) {
    tagged({
      tag: parseJson.name,
      l: logger,
    },)
      .warn(`Jev response body is not JSON: ${String(error,)}`,);
    throw new JudgeResponseError(
      'Jev response body is not JSON',
      { cause: error, },
    );
  }
}

/**
 Read one named choice with the distribution for exactly its own labels.

 @param answer - ordered Gateway answer

 @param name - question this answer must identify

 @param labels - accepted response vocabulary

 @returns chosen label and score lookup, or the Gateway's explicit refusal

 @throws JudgeResponseError for misplaced answers or malformed distributions

 @example
 ```ts
 const result = readChoice({ answer, name: QUESTION_NAME, labels: SITUATIONS });
 ```
 */
function readChoice<const Label extends string>({
  answer,
  name,
  labels,
}: {
  readonly answer: unknown;
  readonly name: string;
  readonly labels: readonly Label[];
},): { readonly type: 'refusal' } | {
  readonly type: 'choice';
  readonly choice: Label;
  readonly scoreOf: (label: Label) => number
} {
  if ((!isRecord(answer,)) || (answer.name !== name))
    throw new JudgeResponseError(`Expected the Jev answer for ${name}`,);
  if (answer.type === 'refusal')
    return { type: 'refusal', };
  /**
   Restrict each answer to the options actually supplied for its question.
   */
  const choice = labels.find(function matching(label,) {
    return label === answer.choice;
  },);
  if ((answer.type !== 'choice') || (choice === undefined)
    || (!Array.isArray(answer.probabilities,))
    || (answer.probabilities
      .length
      !== labels.length))
    throw new JudgeResponseError(`Incomplete Jev choice for ${name}`,);
  /**
   A repeated label collapses in the map. Checking each expected key catches cross-question labels too.
   */
  const scores = new Map(answer.probabilities
    .map(probabilityEntry,),);
  if (labels.some(function missing(label,) {
    return !scores.has(label,);
  },))
    throw new JudgeResponseError(`Jev distribution repeats or omits a label for ${name}`,);
  /**
   Rounding of individual Gateway probabilities can move the total slightly away from one.
   */
  const total = [...scores.values(),].reduce(
    function sum(
      running,
      score,
    ) { return running + score; },
    0,
  );
  if (Math.abs(total - 1,) > DISTRIBUTION_TOLERANCE)
    throw new JudgeResponseError(`Jev distribution is not normalized for ${name}`,);
  /**
   @param label - validated choice to look up

   @returns probability assigned by Jev

   @throws JudgeResponseError for a label missing from the distribution

   @example
   ```ts
   scoreOf(choice);
   ```
   */
  function scoreOf(label: Label,): number {
    /**
     Scores are already checked for completeness.
     */
    const score = scores.get(label,);
    if (score === undefined)
      throw new JudgeResponseError(`Jev distribution omits ${label}`,);
    return score;
  }
  return {
    type: 'choice',
    choice,
    scoreOf,
  };
}

/**
 Match each supporting answer to its own question, including its full vocabulary.
 A refusal supplies no vote. An invalid answer makes the response unusable.

 @param answers - slots following the situation and wording answers

 @returns choices and support available for the paired checks

 @throws JudgeResponseError for an invalid slot or distribution

 @example
 ```ts
 readEvidence(answers);
 ```
 */
function readEvidence(answers: readonly unknown[],): SituationEvidence {
  /**
   Each named slot can be written once.
   */
  const evidence: { -readonly [Key in keyof SituationEvidence]: SituationEvidence[Key] } = {};
  for (const [index, question,] of EVIDENCE_QUESTIONS.entries()) {
    /**
     Decode even the answers that cannot affect this particular decision.
     */
    const result = readChoice({
      answer: answers[index],
      name: question.name,
      labels: question.choices
        .map(function option(item,) {
          return item.value;
        },),
    },);
    if (result.type === 'choice') {
      evidence[question.name] = {
        choice: result.choice,
        probability: result.scoreOf(result.choice,),
      };
    }
  }
  return evidence;
}

/**
 Reads the optional running-job dependency answer when the request asked it.

 @param asked - whether the request included the dependency question

 @param answer - the answer slot after the four evidence answers

 @returns an object carrying the vote, or no property on refusal or when not asked

 @throws JudgeResponseError when an asked answer does not match its question or vocabulary

 @example
 ```ts
 readStepDependency({ asked: true, answer });
 ```
 */
function readStepDependency(
  {
    asked,
    answer,
  }: {
    readonly asked: boolean;
    readonly answer: unknown;
  },
): { readonly stepDependency?: StepDependencyVote; } {
  if (!asked)
    return {};
  /**
   Decode the dependency slot against its own question and labels.
   */
  const dependency = readChoice({
    answer,
    name: STEP_DEPENDENCY_QUESTION.name,
    labels: STEP_DEPENDENCY_QUESTION.choices
      .map(function option(item,) {
        return item.value;
      },),
  },);
  if (dependency.type !== 'choice')
    return {};
  return {
    stepDependency: {
      choice: dependency.choice,
      probability: dependency.scoreOf(dependency.choice,),
    },
  };
}

/**
 Validates a Decisions response and returns the verdict, including the optional dependency vote.

 Every requirement mirrors one the auto-mode decoder enforces: serving model,
 answer identity, complete label membership with no repeats, and a normalized
 distribution. A refused situation falls back to local evidence. Refusals of
 additional questions leave the primary judgment available.

 @param raw - response body text

 @param stepDependencyAsked - whether the request included the running-job dependency question

 @returns validated verdict

 @throws JudgeResponseError when the body does not match the contract

 @example
 ```ts
 parseSituationResponseFor({ raw: body }).situation; // 'work_closed'
 ```
 */
export function parseSituationResponseFor(
  {
    raw,
    stepDependencyAsked = false,
  }: {
    readonly raw: string;
    readonly stepDependencyAsked?: boolean;
  },
): SituationVerdict {
  /**
   Parsed body; a non-JSON body is a contract violation, not a crash.
   */
  const parsed = parseJson(raw,);
  if ((!isRecord(parsed,)) || (parsed.model !== SERVED_MODEL)) {
    throw new JudgeResponseError(
      `Expected ${SERVED_MODEL} from LLM Gateway. Check which version ${REQUESTED_MODEL} now serves.`,
    );
  }
  /**
   Answer slots sent for this request: the base six, and the dependency answer when asked.
   */
  const expectedAnswers = ANSWER_COUNT + (stepDependencyAsked ? 1 : 0);
  if ((!Array.isArray(parsed.answers,)) || (parsed.answers
    .length
    !== expectedAnswers))
    throw new JudgeResponseError(`Expected ${String(expectedAnswers,)} ordered Jev answers`,);
  /**
   Decode the named slots in exactly the order they were sent.
   */
  const answers: readonly unknown[] = parsed.answers;
  /**
   Each item is still untrusted until its question and probability distribution match.
   */
  const [situationAnswer, wordingAnswer, ...supporting] = answers;
  /**
   Supporting slots always begin with the four evidence questions, followed by the optional dependency answer.
   */
  const evidenceSlots = supporting.slice(
    0,
    EVIDENCE_QUESTIONS.length,
  );
  /**
   The optional dependency slot follows the evidence answers.
   */
  const dependencySlot = supporting[EVIDENCE_QUESTIONS.length];
  /**
   The primary answer is mandatory even when both evidence pairs agree.
   */
  const primary = readChoice({
    answer: situationAnswer,
    name: QUESTION_NAME,
    labels: SITUATIONS,
  },);
  if (primary.type === 'refusal')
    throw new JudgeResponseError('Jev refused the situation question',);
  /**
   A refusal in the wording slot leaves the primary decision and its original reminder intact.
   */
  const wording = readChoice({
    answer: wordingAnswer,
    name: OWNERSHIP_QUESTION.name,
    labels: WORK_LABELS,
  },);
  /**
   The optional answer can refine a work block only when it was asked; a refusal supplies no vote.
   */
  const dependencyVote = readStepDependency({
    asked: stepDependencyAsked,
    answer: dependencySlot,
  },);
  /**
   Use the label's probability even when the independent confidence field differs.
   */
  const {
    choice,
    scoreOf,
  } = primary;
  return {
    situation: choice,
    evidence: readEvidence(evidenceSlots,),
    ...dependencyVote,
    probability: scoreOf(choice,),
    ...(wording.type === 'refusal' ? {} : {
      ownership: {
        choice: wording.choice,
        probability: wording.scoreOf(wording.choice,),
      },
    }),
    probabilities: {
      announces_own_next_step: scoreOf('announces_own_next_step',),
      leaves_open_work: scoreOf('leaves_open_work',),
      waits_on_background_work: scoreOf('waits_on_background_work',),
      waits_on_user: scoreOf('waits_on_user',),
      pauses_for_handoff: scoreOf('pauses_for_handoff',),
      work_closed: scoreOf('work_closed',),
    },
  };
}

/**
 Validates a Decisions response without the optional running-job question.

 @param raw - response body text

 @returns validated verdict

 {@inheritDoc parseSituationResponseFor}
 */
export function parseSituationResponse(raw: string,): SituationVerdict {
  return parseSituationResponseFor({ raw, },);
}

//endregion Response


export type { SituationVerdict, };
