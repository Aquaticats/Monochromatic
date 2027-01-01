/**
 Case categories of the differential check.
 
 @module
 */

import {
  type Arbitrary,
  sample,
  tuple,
} from 'fast-check';

import {
  graphSpecArbitrary,
  materialize,
} from './alias-graph.ts';
import { mergeArgumentsArbitrary, } from './argument-arbitraries.ts';
import { exoticArgumentsArbitrary, } from './exotic-arbitraries.ts';
import {
  callEntry,
  callCustom,
  type Call,
  type DifferentialCase,
  type Library,
} from './mutation-differential-calls.ts';
import {
  intoPlanArbitrary,
  optionsPlanArbitrary,
} from './options-arbitraries.ts';
import {
  buildIntoOptions,
  buildOptions,
} from './options-build.ts';

/**
 Seed shared by every category, so baseline and mutant see the same cases.
 */
const SEED = 20_260_924;

/**
 Build a category from a generator and a call shape.

 @param name - Category name in the report.

 @param arbitrary - Case generator.

 @param call - Call shape for one drawn case.

 @returns Category drawing fresh cases per library.

 @example
 ```ts
 defineCase({ arbitrary, call, name: 'graph-deepmerge', });
 ```
 */
function defineCase<const TCase,>(
  {
    name,
    arbitrary,
    call,
  }: {
    readonly name: string;
    readonly arbitrary: Arbitrary<TCase>;
    readonly call: (options: {
      readonly library: Library;
      readonly value: TCase;
    },) => Call;
  },
): DifferentialCase {
  return {
    calls: async function drawCalls({
      library,
      runs,
    },): Promise<readonly Call[]> {
      /**
       Sampled values for the requested run count.
       */
      const values = await sample(
        arbitrary,
        {
          numRuns: runs,
          seed: SEED,
        },
      );
      return values.map(function toCall(value,) {
        return call({
          library,
          value,
        },);
      },);
    },
    name,
  };
}

/**
 The six categories of the audit's differential check.
 */
export const CASES: readonly DifferentialCase[] = [
  defineCase({
    arbitrary: graphSpecArbitrary({
      exoticLeaves: true,
      recordRoots: false,
    },),
    call: function graphMerge({
      library,
      value,
    },) {
      /**
       Fresh graph inputs.
       */
      const inputs = materialize(value,);
      return {
        inputs,
        run: function run(): readonly unknown[] {
          return [
            callEntry({
              args: inputs,
              library,
              name: 'deepmerge',
            },),
            ...inputs,
          ];
        },
      };
    },
    name: 'graph-deepmerge',
  },),
  defineCase({
    arbitrary: graphSpecArbitrary({
      exoticLeaves: true,
      recordRoots: true,
    },),
    call: function graphInto({
      library,
      value,
    },) {
      /**
       Fresh graph inputs; the first is the target.
       */
      const inputs = materialize(value,);
      return {
        inputs,
        run: function run(): readonly unknown[] {
          return [
            callEntry({
              args: inputs,
              library,
              name: 'deepmergeInto',
            },),
            ...inputs,
          ];
        },
      };
    },
    name: 'graph-into',
  },),
  defineCase({
    arbitrary: tuple(
      graphSpecArbitrary({
        exoticLeaves: true,
        recordRoots: false,
      },),
      optionsPlanArbitrary({ fast: false, },),
    ),
    call: function graphCustom({
      library,
      value: [spec, plan,],
    },) {
      /**
       Fresh graph inputs.
       */
      const inputs = materialize(spec,);
      return {
        inputs,
        run: function run(): readonly unknown[] {
          return [
            callCustom({
              args: inputs,
              library,
              name: 'deepmergeCustom',
              options: buildOptions(plan,),
            },),
            ...inputs,
          ];
        },
      };
    },
    name: 'graph-custom',
  },),
  defineCase({
    arbitrary: tuple(
      graphSpecArbitrary({
        exoticLeaves: true,
        recordRoots: true,
      },),
      intoPlanArbitrary({ fast: false, },),
    ),
    call: function graphIntoCustom({
      library,
      value: [spec, plan,],
    },) {
      /**
       Fresh graph inputs; the first is the target.
       */
      const inputs = materialize(spec,);
      return {
        inputs,
        run: function run(): readonly unknown[] {
          return [
            callCustom({
              args: inputs,
              library,
              name: 'deepmergeIntoCustom',
              options: buildIntoOptions(plan,),
            },),
            ...inputs,
          ];
        },
      };
    },
    name: 'graph-into-custom',
  },),
  defineCase({
    arbitrary: exoticArgumentsArbitrary,
    call: function exoticAll({
      library,
      value,
    },) {
      return {
        inputs: value,
        run: function run(): readonly unknown[] {
          return [
            callEntry({
              args: value,
              library,
              name: 'deepmerge',
            },),
            callEntry({
              args: value,
              library,
              name: 'deepmergeFastUnsafe',
            },),
            callEntry({
              args: [
                {},
                ...value,
              ],
              library,
              name: 'deepmergeInto',
            },),
            callEntry({
              args: [
                {},
                ...value,
              ],
              library,
              name: 'deepmergeIntoFastUnsafe',
            },),
            ...value,
          ];
        },
      };
    },
    name: 'exotic-all',
  },),
  defineCase({
    arbitrary: tuple(
      mergeArgumentsArbitrary({
        edgeCalls: false,
        exotic: true,
      },),
      optionsPlanArbitrary({ fast: true, },),
    ),
    call: function treeFastCustom({
      library,
      value: [values, plan,],
    },) {
      return {
        inputs: values,
        run: function run(): readonly unknown[] {
          return [
            callCustom({
              args: values,
              library,
              name: 'deepmergeFastUnsafeCustom',
              options: buildOptions(plan,),
            },),
            callEntry({
              args: [
                {},
                ...values,
              ],
              library,
              name: 'deepmergeIntoFastUnsafe',
            },),
            ...values,
          ];
        },
      };
    },
    name: 'tree-fast-custom',
  },),
];
