// plans and cases for inspect-language.
import {
  offsetOf,
  ts,
  tsMain,
  rust,
  rustMain
} from './inspect-language.disposable-fixtures.ts';
/**
 One plan per language. `fixed` removes the type error and shifts every later position by one line.
 */
type PlanStep = {
  readonly label: string;
  readonly do: string;
  readonly file?: string;
  readonly [field: string]: unknown;
};
/**
 The LanguagePlan type.
 */
export type LanguagePlan = {
  readonly project: string;
  readonly steps: readonly PlanStep[];
};
/**
 The plan function.

 @returns The plan result.
 */
function plan({
  project,
  file,
  text,
  call,
  external,
  wrong,
  right,
  warm,
  settle
}: {
  readonly project: string;
  readonly file: string;
  readonly text: string;
  readonly call: string;
  readonly external: string;
  readonly wrong: string;
  readonly right: string;
  readonly warm: number;
  readonly settle: number;
}): LanguagePlan {
  /**
   The fixed value.
   */
  const fixed = `// reloaded\n${  text.replace(
    wrong,
    right
  )}`;
  /**
   The broken value.
   */
  const broken = `// reloaded twice\n${  text}`;
  return {
    project,
    steps: [
      {
        label: 'open',
        do: 'open',
        file
      },
      {
        label: 'ready',
        do: 'ready',
        seconds: warm
      },
      {
        label: 'hover',
        do: 'request',
        kind: 'hover',
        at: offsetOf({
          text,
          needle: call,
          within: 1
        }),
        until: 'hover',
        seconds: warm
      },
      {
        label: 'definition',
        do: 'request',
        kind: 'definition',
        at: offsetOf({
          text,
          needle: call,
          within: 1
        }),
        until: 'locations',
        seconds: warm
      },
      {
        label: 'references',
        do: 'request',
        kind: 'references',
        at: offsetOf({
          text,
          needle: call,
          within: 1
        }),
        until: 'locations',
        seconds: warm
      },
      {
        label: 'external',
        do: 'request',
        kind: 'definition',
        at: offsetOf({
          text,
          needle: external,
          within: 1
        }),
        until: 'locations',
        seconds: warm
      },
      {
        label: 'blank',
        do: 'request',
        kind: 'hover',
        at: offsetOf({
          text,
          needle: '\n\n',
          within: 1
        }),
        until: 'empty',
        seconds: warm
      },
      {
        label: 'hints',
        do: 'hints',
        first: 0,
        visible: 40,
        minimum: 1,
        seconds: warm
      },
      {
        label: 'diagnostics',
        do: 'diagnostics',
        minimum: 1,
        maximum: 100,
        seconds: warm
      },
      {
        label: 'reload',
        do: 'reload',
        text: fixed
      },
      {
        label: 'hover-reloaded',
        do: 'request',
        kind: 'hover',
        at: offsetOf({
          text: fixed,
          needle: call,
          within: 1
        }),
        until: 'hover',
        seconds: warm
      },
      {
        label: 'definition-reloaded',
        do: 'request',
        kind: 'definition',
        at: offsetOf({
          text: fixed,
          needle: call,
          within: 1
        }),
        until: 'locations',
        seconds: warm
      },
      {
        label: 'hints-reloaded',
        do: 'hints',
        first: 0,
        visible: 40,
        minimum: 1,
        seconds: warm
      },
      // An empty set is published at the reload itself, so the fix is judged only after the servers had time to answer.
      {
        label: 'settle',
        do: 'sleep',
        milliseconds: settle
      },
      {
        label: 'diagnostics-fixed',
        do: 'diagnostics',
        minimum: 0,
        maximum: 0,
        seconds: 1
      },
      {
        label: 'stale',
        do: 'stale',
        at: offsetOf({
          text: fixed,
          needle: call,
          within: 1
        }),
        text: broken,
        settle: 4_000
      },
      {
        label: 'hover-restored',
        do: 'request',
        kind: 'hover',
        at: offsetOf({
          text: broken,
          needle: call,
          within: 1
        }),
        until: 'hover',
        seconds: warm
      },
      {
        label: 'diagnostics-restored',
        do: 'diagnostics',
        minimum: 1,
        maximum: 100,
        seconds: warm
      },
      {
        label: 'close',
        do: 'close'
      },
    ],
  };
}
/**
 The LanguageCase type.
 */
export type LanguageCase = {
  readonly name: string;
  readonly plan: LanguagePlan;
  readonly definition: string;
  readonly external: string;
  readonly externalOutside: boolean;
  readonly hover: string;
  readonly diagnostic: string;
  readonly compilerSource?: string;
};
/**
 The cases value.
 */
export const cases: LanguageCase[] = [
  {
    name: 'typescript',
    plan: plan({
      project: ts,
      file: 'src/main.ts',
      text: tsMain,
      call: 'greet("wörld")',
      external: 'max(1, 2)',
      wrong: '"not a number"',
      right: '7',
      warm: 60,
      settle: 5_000
    }),
    definition: 'src/greet.ts',
    external: 'lib.es5.d.ts',
    externalOutside: false,
    hover: 'greet',
    diagnostic: '2322',
  },
  {
    name: 'rust',
    plan: plan({
      project: rust,
      file: 'src/main.rs',
      text: rustMain,
      call: 'area(2, 3)',
      external: 'String::new',
      wrong: '"not a number"',
      right: '7',
      warm: 120,
      settle: 15_000
    }),
    definition: 'src/shape.rs',
    external: 'string.rs',
    externalOutside: true,
    hover: 'area',
    diagnostic: 'E0308',
    compilerSource: 'rustc',
  },
];
