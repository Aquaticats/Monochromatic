/**
 Answers in Gateway order. The fixture deliberately names its own choices so the tests catch a
 change to either end of the contract.

 @module
 */

//region Gateway evidence fixtures

/** Known values for each independent question. */
const VALUES = {
  pending_duty: ['active', 'blocked', 'settled',],
  job_state: ['running', 'owed', 'other',],
  status_source: ['artifact', 'actual', 'neither',],
  surrounding_report: ['delivered', 'remaining', 'unclear',],
} as const;

/** A missing selection is an explicit refusal, never a vote for either action. */
export type Selections = {
  readonly [Name in keyof typeof VALUES]?: (typeof VALUES)[Name][number];
};

/**
 Supply ordered evidence with a score for each offered label.

 @param selected - chosen labels, defaulting to refusal

 @param probability - support shared by chosen answers in this control

 @returns synthetic answers from the Gateway

 @example
 ```ts
 evidenceAnswers({ selected: { pending_duty: 'active', job_state: 'owed' } });
 ```
 */
export function evidenceAnswers({
  selected = {},
  probability = 1,
}: {
  readonly selected?: Selections;
  readonly probability?: number;
} = {},): readonly object[] {
  return Object.entries(VALUES,).map(function answer([name, options,],) {
    const choice = Object.entries(selected,).find(([key,],) => key === name)?.[1];
    if (choice === undefined)
      return { name, type: 'refusal', };
    const rest = (1 - probability) / (options.length - 1);
    return {
      name,
      type: 'choice',
      choice,
      probabilities: options.map(value => ({ value, probability: value === choice ? probability : rest, })),
    };
  },);
}

//endregion Gateway evidence fixtures
