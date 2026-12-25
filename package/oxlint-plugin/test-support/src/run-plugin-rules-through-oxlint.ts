/**
 Runs a plugin's rules over one source through Oxlint's own `RuleTester`, so
 timing tests measure Oxlint's parser and token lookups rather than a copy.

 Each rule runs inside its own parse on this thread, with reports counted and
 suppressed so `RuleTester` accepts the case as valid.

 @module
 */

import { RuleTester, } from 'oxlint/plugins-dev';

/**
 Rule shape `RuleTester` accepts.
 */
type OxlintRule = Parameters<RuleTester['run']>[1];

/**
 Options one rule receives, as Oxlint accepts them.
 */
type RuleOptions = NonNullable<RuleTester.ValidTestCase['options']>;

/**
 Options supplied to one rule by name.
 */
export type RuleOptionsByRule = Readonly<Record<string, readonly RuleOptions[number][]>>;

/**
 Context type RuleTester hands a rule.
 */
type RuleContext = Parameters<Extract<OxlintRule, { createOnce: unknown; }>['createOnce']>[0];

/**
 Diagnostic counter a wrapped rule reports into.
 */
type ReportCount = {
  /**
   Counted diagnostics reported so far.
   */
  value: number;
};

RuleTester.describe = function describeNow(_name: string, body: () => void,): void {
  body();
};
RuleTester.it = function itNow(_name: string, body: () => void,): void {
  body();
};

/**
 Narrows a derived context value to the rule context type.

 @param value - object inheriting a rule context

 @returns whether value is an object
 */
function isContext(value: unknown,): value is RuleContext {
  return ((typeof value) === 'object') && (value !== null);
}

/**
 Derives a context whose report counts diagnostics instead of recording them.

 @param params - host context and report counter

 @returns context inheriting every host field with a counting report

 @throws Error when the derived object is not a context
 */
function countingContext({
  context,
  count,
}: {
  readonly context: RuleContext;
  readonly count: ReportCount;
},): RuleContext {
  /**
   Object inheriting every host context field so the rule reads them unchanged.
   */
  const counted: unknown = Object.setPrototypeOf({}, context,);
  if (!isContext(counted,))
    throw new Error('derived rule context is not an object',);
  Object.defineProperty(
    counted,
    'report',
    {
      value: function countReport(): void {
        count.value += 1;
      },
      enumerable: true,
      configurable: true,
      writable: true,
    },
  );
  return counted;
}

/**
 Wraps one rule so its reports count and suppress diagnostics.

 @param params - rule under test and its report counter

 @returns rule with the same visitors and hooks

 @throws Error when the rule exposes neither createOnce nor create
 */
function countingRule({
  rule,
  count,
}: {
  readonly rule: OxlintRule;
  readonly count: ReportCount;
},): OxlintRule {
  /**
   Metadata fragment copied onto the wrapper without inventing a missing block.
   */
  const meta = rule.meta === undefined ? {} : { meta: rule.meta, };
  if (('createOnce' in rule) && ((typeof rule.createOnce) === 'function')) {
    /**
     Original per-file rule entry point bound to the wrapper.
     */
    const createOnce = rule.createOnce;
    return {
      ...meta,
      createOnce(context,) {
        return createOnce.call(
          rule,
          countingContext({
            context,
            count,
          },),
        );
      },
    };
  }
  if (('create' in rule) && ((typeof rule.create) === 'function')) {
    /**
     Original per-node rule entry point bound to the wrapper.
     */
    const create = rule.create;
    return {
      ...meta,
      create(context,) {
        return create.call(
          rule,
          countingContext({
            context,
            count,
          },),
        );
      },
    };
  }
  throw new Error('rule exposes neither createOnce nor create',);
}

/**
 Runs every rule of one plugin over one source through Oxlint's own parser and
 token lookups, returning the total diagnostics reported.

 @param params - source, filename, plugin rules, and per-rule options

 @returns total diagnostics reported across the plugin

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
  readonly plugin: { readonly rules: Readonly<Record<string, OxlintRule>>; };
  readonly optionsByRule?: RuleOptionsByRule;
},): number {
  /**
   Running total of diagnostics reported by every wrapped rule.
   */
  const count: ReportCount = { value: 0, };
  for (const [ruleName, rule,] of Object.entries(plugin.rules,)) {
    /**
     Options configured for this rule, or absence when the caller supplied none.
     */
    const configured = optionsByRule?.[ruleName];
    /**
     RuleTester case carrying the source and this rule's options.
     */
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
    /**
     Tester whose run method is called through its own binding.
     
     The lint of a function that calls `new RuleTester().run(...)` directly
     never ends with this repository's configuration; what is known is in
     `doc/troubleshooting/linting-a-function-that-calls-rule-tester-run-never-ends.md`.
     */
    const tester = new RuleTester();
    /**
     Run method extracted from the tester, so that the function holds no direct call.
     */
    const run = tester.run;
    run.call(
      tester,
      ruleName,
      countingRule({
        rule,
        count,
      },),
      {
        valid: [testCase,],
        invalid: [],
      },
    );
  }
  return count.value;
}
