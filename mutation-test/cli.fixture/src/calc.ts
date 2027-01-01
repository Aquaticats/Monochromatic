/**
 Half-tested arithmetic helpers for mutation-test integration runs.
 
 `clampedSum` is fully tested, so its active mutants must be killed;
 its `>` to `>=` swap is equivalent at a tie and is suppressed;
 `describeSign` is tested on negative and positive inputs, which kills its
 `===` to `!==` swap and most conditionals, while its `<` to `<=` swap,
 forced-false zero-branch conditional, and emptied `'zero'` string survive.
 
 @example
 ```ts
 clampedSum({ a: 2, b: 3, max: 4 });
 // 4
 ```
 */

/**
 Adds two numbers, clamping the result to a maximum.
 
 @param options - Operands and inclusive maximum.
 
 @returns Clamped sum.
 
 @example
 ```ts
 clampedSum({ a: 1, b: 2, max: 10 });
 // 3
 ```
 */
export function clampedSum(options: {
  readonly a: number;
  readonly b: number;
  readonly max: number;
},): number {
  /**
   Unclamped sum of both operands.
   */
  const sum = options.a + options.b;
  // mutation-test-disable-next-line equality:>= -- at a sum equal to the maximum both branches return that maximum
  return sum > options.max ? options.max : sum;
}

/**
 Describes a number's sign as text.
 
 The zero branch is never tested, so its forced-false conditional and
 emptied `'zero'` string survive; negative and positive inputs kill the
 forced-true zero branch and the `===` swap.
 
 @param value - Number under inspection.
 
 @returns Sign description.
 
 @example
 ```ts
 describeSign(-2);
 // 'negative'
 ```
 */
export function describeSign(value: number,): string {
  if (value < 0)
    return 'negative';

  if (value === 0)
    return 'zero';

  return 'positive';
}
