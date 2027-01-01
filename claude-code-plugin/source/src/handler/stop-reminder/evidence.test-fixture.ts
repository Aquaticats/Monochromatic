/**
 Answers in Gateway order. The fixture deliberately names its own choices so the tests catch a
 change to either end of the contract.

 @module
 */

//region Gateway evidence fixtures

/**
 Known values for each independent question.
 */
const VALUES = {
  pending_duty: [
    'active',
    'blocked',
    'settled',
  ],
  job_state: [
    'running',
    'owed',
    'other',
  ],
  status_source: [
    'artifact',
    'actual',
    'neither',
  ],
  surrounding_report: [
    'delivered',
    'remaining',
    'unclear',
  ],
  user_need: [
    'answer',
    'own_steps',
    'nothing',
  ],
} as const;

/**
 A missing selection is an explicit refusal, never a vote for either action.
 */
export type Selections = {
  readonly pending_duty?: (typeof VALUES.pending_duty)[number];
  readonly job_state?: (typeof VALUES.job_state)[number];
  readonly status_source?: (typeof VALUES.status_source)[number];
  readonly surrounding_report?: (typeof VALUES.surrounding_report)[number];
  readonly user_need?: (typeof VALUES.user_need)[number];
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
  /**
   An unselected name has an explicit refusal on the wire.
   */
  const votes = new Map<string, string>(Object.entries(selected,),);
  return Object.entries(VALUES,)
    .map(function answer([name, options,],) {
    /**
     The selected label for this slot, if the fixture supplies one.
     */
      const choice = votes.get(name,);
      if (choice === undefined)
        return {
          name,
          type: 'refusal',
        };
    /**
     Distribute the remaining support evenly across the other options.
     */
      const rest = (1 - probability) / (options.length - 1);
      return {
        name,
        type: 'choice',
        choice,
        probabilities: options.map(function score(value,) {
          return {
            value,
            probability: value === choice ? probability : rest,
          };
        },),
      };
    },);
}

//endregion Gateway evidence fixtures
