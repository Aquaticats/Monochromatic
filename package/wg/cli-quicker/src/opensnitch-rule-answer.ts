/**
 What OpenSnitch 1.8.0 would answer for one program path or command line.

 The walk follows `daemon/rule/loader.go` at tag `v1.8.0`:
 rule files load in file-name order into a map keyed by each rule's own `name`,
 only enabled rules enter `activeRules`,
 `sort.Strings` orders those names bytewise,
 and `FindFirstMatch` returns on the first matching `reject`, `deny`, or `precedence` rule
 while remembering the last matching rule otherwise.

 @module
 */

import { basename, } from 'node:path';

import {
  jsonField,
  type OperatorShape,
  type PreparedOperator,
  readBooleanField,
  readOperatorShape,
  readStringField,
  type RuleSubject,
} from './opensnitch-rule-operator.ts';
import { prepareOperator, } from './opensnitch-rule-operator-compile.ts';
import {
  describeOperator,
  evaluateOperator,
} from './opensnitch-rule-operator-evaluate.ts';
import type { RuleDirectoryEntry, } from './opensnitch-toolchain-rule-directory.ts';

/**
 Fields of OpenSnitch's `Rule` struct that this command ignores but Go's decoder still type-checks.
 */
const IGNORED_STRING_FIELDS: readonly string[] = [
  'created',
  'updated',
  'description',
  'duration',
];

/**
 Rule loaded from the daemon directory in the form the walk needs.
 */
export type LoadedRule = {
  /**
   Map key the daemon stores the rule under,
   its JSON `name` field.
   */
  readonly key: string;

  /**
   Name printed to a person,
   naming the file when the rule has no name.
   */
  readonly displayName: string;

  /**
   Action text as stored: `allow`, `deny`, `reject`, or another value.
   */
  readonly action: string;

  /**
   Whether a matching rule returns before later rules are read.
   */
  readonly precedence: boolean;

  /**
   Prepared operator,
   present when the daemon would load and compile the rule as modelled here.
   */
  readonly operator?: PreparedOperator;

  /**
   Operator text for output,
   also present when the rule is uncertain.
   */
  readonly description: string;

  /**
   Whether the walk can decide this rule,
   or only say the answer is not known when it reaches it.
   */
  readonly status: 'ready' | 'uncertain';

  /**
   Why the rule is uncertain,
   present when `status` is `uncertain`.
   */
  readonly reason?: string;
};

/**
 Enabled rules in the daemon's walk order plus the files that could not be read.
 */
export type OpenSnitchRuleSet = {
  /**
   Enabled rules sorted bytewise by their map key.
   */
  readonly rules: readonly LoadedRule[];

  /**
   Rule files whose content this run could not read,
   which the daemon may hold as loaded rules.
   */
  readonly unreadable: readonly RuleDirectoryEntry[];
};

/**
 What the daemon answers for one subject.
 */
export type RuleAnswer = {
  /**
   Answer word printed for the subject.
   */
  readonly verdict: 'allow' | 'deny' | 'reject' | 'ask' | 'not known';

  /**
   Rule that decided the answer,
   absent for `ask` and when an unreadable file decides at most uncertainty.
   */
  readonly rule?: LoadedRule;

  /**
   Operator text of the deciding rule,
   present when a rule decided or stood in the way.
   */
  readonly description?: string;

  /**
   Why no decision could be made,
   or that no rule matches.
   */
  readonly reason?: string;
};

/**
 Parsed fields of one rule file.
 */
type ParsedRuleFile = {
  /**
   Rule name used as the daemon's map key.
   */
  readonly name: string;

  /**
   Rule action text.
   */
  readonly action: string;

  /**
   Whether a match ends the walk.
   */
  readonly precedence: boolean;

  /**
   Parsed operator shape.
   */
  readonly shape: OperatorShape;
};

/**
 Parses one rule file with Go's decoding rules,
 reporting a wrong JSON field type as the load failure the daemon logs.

 @param rule - Parsed JSON object of the rule file.

 @returns Parsed rule fields, or the failure that makes the daemon skip the rule.

 @example
 ```ts
 parseRuleFile({ rule: { name: 'allow-x', action: 'allow', enabled: true } });
 ```
 */
function parseRuleFile(
  { rule, }: { readonly rule: Readonly<Record<string, unknown>>; },
): { readonly parsed: ParsedRuleFile } | { readonly failure: string } {
  for (const field of IGNORED_STRING_FIELDS) {
    /**
     Type check of one ignored string field.
     */
    const text = readStringField({
      record: rule,
      name: field,
    },);
    if ('failure' in text)
      return { failure: text.failure, };
  }
  /**
   Type check of the ignored `nolog` field.
   */
  const nolog = readBooleanField({
    record: rule,
    name: 'nolog',
  },);
  if ('failure' in nolog)
    return { failure: nolog.failure, };
  /**
   Parsed rule name.
   */
  const name = readStringField({
    record: rule,
    name: 'name',
  },);
  if ('failure' in name)
    return { failure: name.failure, };
  /**
   Parsed rule action.
   */
  const action = readStringField({
    record: rule,
    name: 'action',
  },);
  if ('failure' in action)
    return { failure: action.failure, };
  /**
   Parsed precedence flag.
   */
  const precedence = readBooleanField({
    record: rule,
    name: 'precedence',
  },);
  if ('failure' in precedence)
    return { failure: precedence.failure, };
  /**
   Type check of the enabled flag.
   */
  const enabled = readBooleanField({
    record: rule,
    name: 'enabled',
  },);
  if ('failure' in enabled)
    return { failure: enabled.failure, };
  if (!enabled.value)
    return { failure: 'rule is disabled', };
  /**
   Parsed operator shape of the rule.
   */
  const operator = readOperatorShape({
    raw: jsonField({
      record: rule,
      name: 'operator',
    },),
  },);
  if ('failure' in operator)
    return { failure: operator.failure, };
  return {
    parsed: {
      name: name.value,
      action: action.value,
      precedence: precedence.value,
      shape: operator.shape,
    },
  };
}

/**
 Describes an operator shape this command could not prepare.

 @param shape - Parsed operator.

 @returns One line naming type, operand, and compare text.

 @example
 ```ts
 describeUncertainShape({ shape });
 ```
 */
function describeUncertainShape({ shape, }: { readonly shape: OperatorShape; },): string {
  return `${shape.type} ${shape.operand} '${shape.data}'`;
}

/**
 Orders two rule names bytewise, as Go's `sort.Strings` does.

 @param left - One rule name.

 @param right - Another rule name.

 @returns Negative when `left` sorts first.

 @example
 ```ts
 bytewiseCompare({ left: '000-allow', right: 'reject' }); // negative
 ```
 */
function bytewiseCompare(
  {
    left,
    right,
  }: {
    readonly left: string;
    readonly right: string;
  },
): number {
  return Buffer.compare(
    Buffer.from(
      left,
      'utf8',
    ),
    Buffer.from(
      right,
      'utf8',
    ),
  );
}

/**
 Builds the daemon's enabled rule set from the files read from its rules directory.

 @param entries - Rule directory entries in file-name order.

 @returns Enabled rules in walk order and any rule file that could not be read.

 @example
 ```ts
 buildRuleSet({ entries: await readRuleDirectory({ rulesDirectory }) });
 ```
 */
export function buildRuleSet(
  { entries, }: { readonly entries: readonly RuleDirectoryEntry[]; },
): OpenSnitchRuleSet {
  /**
   Rules by the map key the daemon stores them under,
   where a later file of the same name replaces an earlier one as `loadRule` does.
   */
  const byName = new Map<string, LoadedRule>();
  /**
   Files whose content could not be read by this run.
   */
  const unreadable: RuleDirectoryEntry[] = [];
  for (const entry of entries) {
    if (entry.rule === undefined) {
      if (entry.readFailure !== undefined)
        unreadable.push(entry,);
      continue;
    }
    /**
     Parsed rule fields or load failure.
     */
    const parsed = parseRuleFile({ rule: entry.rule, },);
    if ('failure' in parsed)
      continue;
    /**
     Preparation of the rule's operator.
     */
    const prepared = prepareOperator({ shape: parsed.parsed
      .shape, },);
    if (prepared.kind === 'skip')
      continue;
    byName.set(
      parsed.parsed
        .name,
      {
        key: parsed.parsed
          .name,
        displayName: parsed.parsed
          .name
          === ''
          ? `unnamed rule in ${basename(entry.path,)}`
          : parsed.parsed
            .name,
        action: parsed.parsed
          .action,
        precedence: parsed.parsed
          .precedence,
        description: prepared.operator === undefined
          ? describeUncertainShape({ shape: parsed.parsed
            .shape, },)
          : describeOperator({ operator: prepared.operator, },),
        status: prepared.kind === 'ready' ? 'ready' : 'uncertain',
        ...(prepared.operator === undefined ? {} : { operator: prepared.operator, }),
        ...(prepared.reason === undefined ? {} : { reason: prepared.reason, }),
      },
    );
  }
  return {
    rules: [...byName.values(),].toSorted(
      function byKey(
        left,
        right,
      ): number {
        return bytewiseCompare({
          left: left.key,
          right: right.key,
        },);
      },
    ),
    unreadable,
  };
}

/**
 Answers what the daemon would do for one program subject.

 @param ruleSet - Enabled rules in the daemon's walk order.

 @param subject - Program path and optional command line.

 @returns Allow, deny, reject, ask, or that the answer is not known.

 @example
 ```ts
 answerSubject({ ruleSet, subject: { processPath: '/usr/bin/scp' } });
 ```
 */
export function answerSubject(
  {
    ruleSet,
    subject,
  }: {
    readonly ruleSet: OpenSnitchRuleSet;
    readonly subject: RuleSubject;
  },
): RuleAnswer {
  /**
   First rule file this run could not read.
   */
  const [unreadable,] = ruleSet.unreadable;
  if (unreadable !== undefined) {
    /**
     Other unreadable rule files beyond the first.
     */
    const others = ruleSet.unreadable
      .length
      - 1;
    return {
      verdict: 'not known',
      reason: `${unreadable.readFailure ?? `could not read ${unreadable.path}`}; `
        + `run this command as root to read the daemon's rules${
         others > 0 ? `; ${String(others,)} more rule file(s) could not be read` : ''}`,
    };
  }
  /**
   Last matching non-precedence rule the walk has seen.
   */
  const state: { last?: LoadedRule; } = {};
  for (const rule of ruleSet.rules) {
    if (rule.status === 'uncertain') {
      return {
        verdict: 'not known',
        rule,
        description: rule.description,
        reason: rule.reason ?? 'rule cannot be decided here',
      };
    }
    if (rule.operator === undefined) {
      return {
        verdict: 'not known',
        rule,
        description: rule.description,
        reason: 'rule operator is not available here',
      };
    }
    /**
     Match outcome of the rule's operator for this subject.
     */
    const outcome = evaluateOperator({
      operator: rule.operator,
      subject,
    },);
    if (outcome.match === 'no match')
      continue;
    if (outcome.match === 'not known') {
      return {
        verdict: 'not known',
        rule,
        description: rule.description,
        reason: outcome.reason ?? 'rule cannot be decided here',
      };
    }
    if (rule.action === 'allow') {
      if (rule.precedence) {
        return {
          verdict: 'allow',
          rule,
          description: rule.description,
        };
      }
      state.last = rule;
      continue;
    }
    if (rule.action === 'deny') {
      return {
        verdict: 'deny',
        rule,
        description: rule.description,
      };
    }
    if (rule.action === 'reject') {
      return {
        verdict: 'reject',
        rule,
        description: rule.description,
      };
    }
    return {
      verdict: 'not known',
      rule,
      description: rule.description,
      reason: `action ${JSON.stringify(rule.action,)} is not one of allow, deny, reject`,
    };
  }
  /**
   Last definite match of the walk, when there was one.
   */
  const {last} = state;
  if (last !== undefined) {
    return {
      verdict: 'allow',
      rule: last,
      description: last.description,
    };
  }
  return {
    verdict: 'ask',
    reason: 'no rule matches',
  };
}
