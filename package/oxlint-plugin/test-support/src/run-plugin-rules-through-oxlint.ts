/**
 Runs a plugin's rules over one source through Oxlint's own `RuleTester`, so
 timing tests measure Oxlint's parser and token lookups rather than a copy.

 Each rule runs inside its own parse on this thread, with reports counted and
 suppressed so `RuleTester` accepts the case as valid. Rules keep the source
 code, context, visitors, and hooks Oxlint hands them.

 @module
 */

import { RuleTester, } from 'oxlint/plugins-dev';

//region Types
// Shapes derived from RuleTester so this package needs no plugin type import.

/**
 Rule shape `RuleTester` accepts.
 */
type OxlintRule = Parameters<RuleTester['run']>[1];

/**
 Options one rule receives, in the form Oxlint accepts.
 */
type RuleTesterOptions = NonNullable<RuleTester.ValidTestCase['options']>;

/**
 Options supplied to one rule by name.
 */
export type RuleOptionsByRule = Readonly<Record<string, readonly RuleTesterOptions[number][]>>;

/**
 Rules keyed by name.
 */
type OxlintRules = Readonly<Record<string, OxlintRule>>;

/**
 Counts diagnostics as a rule reports them.
 */
type ReportCounter = {
  count: number;
};

//endregion Types

//region Synchronous execution
// RuleTester normally drives a test framework; these callbacks run it in place.

/**
 Whether RuleTester callbacks already run synchronously.
 */
let synchronous = false;

/**
 Makes RuleTester execute its describe and it blocks immediately on this thread.
 */
function makeRuleTesterSynchronous(): void {
  if (synchronous)
    return;
  RuleTester.describe = function describeNow(_name: string, body: () => void,): void {
    body();
  };
  RuleTester.it = function itNow(_name: string, body: () => void,): void {
    body();
  };
  synchronous = true;
}

//endregion Synchronous execution

//region Report counting
// Wraps a real rule so Oxlint still builds the context, parser, and visitors.

/**
 Context type RuleTester gives a rule.
 */
type RuleContext = Parameters<Extract<OxlintRule, { createOnce: unknown; }>['createOnce']>[0];

/**
 Narrows an extended context value to the rule context shape.

 @param value - value returned by context.extend

 @returns whether value carries every field a rule context exposes
 */
function isRuleContext(value: unknown,): value is RuleContext {
  return ((typeof value) === 'object')
    && (value !== null)
    && ('extend' in value)
    && ((typeof value.extend) === 'function')
    && ('id' in value)
    && ('options' in value)
    && ('report' in value);
}

/**
 Replaces one rule context's report with a counter, keeping every other value.

 @param context - Oxlint's own context for this rule run

 @param reported - counter incremented for each report

 @returns context whose report counts instead of recording a diagnostic

 @throws Error when the extended context lacks the rule context fields
 */
function contextCountingReports({
  context,
  reported,
}: {
  readonly context: RuleContext;
  readonly reported: ReportCounter;
},): RuleContext {
  const counted: unknown = Object.setPrototypeOf(
    {},
    context,
  );
  if (!isRuleContext(counted,))
    throw new Error('derived rule context lacks the fields a rule context exposes',);
  Object.defineProperty(
    counted,
    'report',
    {
      value: function countReport(): void {
        reported.count += 1;
      },
      enumerable: true,
      configurable: true,
      writable: true,
    },
  );
  return counted;
}

/**
 Wraps one rule so its reports are counted and suppressed.

 @param params - rule and counter

 @returns rule with the same visitors and hooks, reporting into the counter

 @throws Error when the rule exposes neither createOnce nor create
 */
function countingRule({
  rule,
  reported,
}: {
  readonly rule: OxlintRule;
  readonly reported: ReportCounter;
},): OxlintRule {
  const meta = rule.meta === undefined ? {} : { meta: rule.meta, };
  if (('createOnce' in rule) && ((typeof rule.createOnce) === 'function')) {
    const createOnce = rule.createOnce;
    return {
      ...meta,
      createOnce(context,) {
        return createOnce.call(
          rule,
          contextCountingReports({
            context,
            reported,
          },),
        );
      },
    };
  }
  if (('create' in rule) && ((typeof rule.create) === 'function')) {
    const create = rule.create;
    return {
      ...meta,
      create(context,) {
        return create.call(
          rule,
          contextCountingReports({
            context,
            reported,
          },),
        );
      },
    };
  }
  throw new Error('rule exposes neither createOnce nor create',);
}

//endregion Report counting

//region Rule execution
// Runs every rule of one plugin through Oxlint's own parser and rule host.

/**
 Runs every rule of one plugin over one source through Oxlint's own parser and
 token lookup surface, returning how many diagnostics the rules reported.

 @param params - source, filename, plugin rules, and per-rule options

 @returns total diagnostics reported across the plugin's rules

 @example
 ```ts
 const reports = runPluginRulesThroughOxlint({
   code: 'const value = 1;\n',
   filename: '/repo/value.ts',
   plugin,
 });
 ```
 */
export function runPluginRulesThroughOxlint({
  code,
  filename,
  plugin,
  optionsByRule,
}: {
  readonly code: string;
  readonly filename: string;
  readonly plugin: { readonly rules: OxlintRules; };
  readonly optionsByRule?: RuleOptionsByRule | undefined;
},): number {
  makeRuleTesterSynchronous();
  const reported: ReportCounter = {
    count: 0,
  };
  for (const [ruleName, rule,] of Object.entries(plugin.rules,)) {
    const configured = optionsByRule?.[ruleName];
    const testCase: RuleTester.ValidTestCase = configured === undefined
      ? {
        code,
        filename,
      }
      : {
        code,
        filename,
        options: [...configured,],
      };
    new RuleTester().run(
      ruleName,
      countingRule({
        rule,
        reported,
      },),
      {
        valid: [testCase,],
        invalid: [],
      },
    );
  }
  return reported.count;
}

//endregion Rule execution
