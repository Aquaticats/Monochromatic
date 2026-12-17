/**
 Model of the OpenSnitch 1.8.0 rule operator that decides one program's answer.

 Every shape and branch follows `daemon/rule/operator.go` and `daemon/rule/loader.go`
 at tag `v1.8.0`:
 a field whose JSON type does not match the Go struct makes the daemon skip the rule at load,
 `Operator.Compile` rejects an unknown type or an empty `data` on some types,
 a `list` operator requires every child to match,
 and an operator kind this command cannot evaluate answers `not known`, never a match.

 @module
 */

import { isRecord, } from './opensnitch-toolchain-rule-directory.ts';
import type {
  IpAddress,
  NetworkCidr
} from './opensnitch-network-address.ts';

/**
 One operator as the daemon parses it from a rule file.
 */
export type OperatorShape = {
  /**
   Operator type: `simple`, `regexp`, `list`, `network`, `lists`, or an unknown name.
   */
  readonly type: string;

  /**
   Compared operand, such as `process.path`.
   */
  readonly operand: string;

  /**
   Compare text, regular expression, list directory, or CIDR.
   */
  readonly data: string;

  /**
   Whether the comparison keeps letter case.
   */
  readonly sensitive: boolean;

  /**
   Child operators of a `list` operator.
   */
  readonly list: readonly OperatorShape[];
};

/**
 Prepared operator whose compilation the daemon would accept or which cannot be decided here.
 */
export type PreparedOperator = {
  /**
   Parsed operator fields,
   with a deprecated JSON string list already expanded into `list`.
   */
  readonly shape: OperatorShape;

  /**
   Effective operand after `Operator.Compile`,
   which overwrites the operand of a `list` operator with `list`.
   */
  readonly operand: string;

  /**
   Compiled expression of a regular expression operator,
   absent when it could not be compiled here.
   */
  readonly regex?: RegExp;

  /**
   Parsed CIDR networks of a network operator,
   one network or the networks of a network alias; empty when an alias lists none.
   */
  readonly networks?: readonly NetworkCidr[];

  /**
   Prepared child operators of a `list` operator.
   */
  readonly children: readonly PreparedOperator[];
};

/**
 Result of preparing one operator.
 */
export type OperatorPreparation = {
  /**
   Whether the daemon would load the rule,
   may load it and match in a way this command cannot decide,
   or skips it at load.
   */
  readonly kind: 'ready' | 'uncertain' | 'skip';

  /**
   Prepared operator,
   absent when the daemon would skip the rule.
   */
  readonly operator?: PreparedOperator;

  /**
   Why the operator is uncertain,
   present when `kind` is `uncertain`.
   */
  readonly reason?: string;
};

/**
 Subject the rules are evaluated against.
 */
export type RuleSubject = {
  /**
   Executable path OpenSnitch reads from `/proc/<pid>/exe`.
   */
  readonly processPath: string;

  /**
   Whitespace-normalized command line OpenSnitch joins from `/proc/<pid>/cmdline`,
   absent when only a program path was given.
   */
  readonly commandLine?: string;

  /**
   Daemon protocol strings possible for the connection:
   one when the address family is known, base and base plus `6` when not.
   */
  readonly protocols: readonly string[];

  /**
   Destination port the daemon reads,
   zero for ICMP.
   */
  readonly destPort: number;

  /**
   Destination host text OpenSnitch reads as `DstHost`,
   empty for a bare IP destination.
   */
  readonly destHost: string;

  /**
   Destination address when the question names one or has a default.
   */
  readonly destAddress?: IpAddress;

  /**
   Decimal UID of the account that asks.
   */
  readonly userId: string;

  /**
   Account name `user.name` simple rules look up and compare.
   */
  readonly accountName: string;
};

/**
 Outcome of evaluating one operator against a subject.
 */
export type OperatorMatch = {
  /**
   Whether the operator matches,
   does not match,
   or cannot be decided for this subject.
   */
  readonly match: 'match' | 'no match' | 'not known';

  /**
   Why the outcome is not known,
   present when `match` is `not known`.
   */
  readonly reason?: string;
};

/**
 Reads a field from a rule record the way Go's JSON decoder reads a struct field:
 exact name first, then a case-insensitive match.

 @param record - Parsed rule or operator object.

 @param name - JSON field name.

 @returns Field value, or `undefined` when the record has no such field.

 @example
 ```ts
 jsonField({ record: { type: 'simple' }, name: 'type' }); // 'simple'
 ```
 */
export function jsonField(
  {
    record,
    name,
  }: {
    readonly record: Readonly<Record<string, unknown>>;
    readonly name: string;
  },
): unknown {
  if (Object.hasOwn(
    record,
    name,
  ))
    return record[name];
  /**
   Lowercase field name Go also accepts.
   */
  const lowered = name.toLowerCase();
  /**
   Entry whose key matches the field name without regard to case.
   */
  const found = Object.entries(record,)
    .find(function matchesField([key,],): boolean {
      return key.toLowerCase() === lowered;
    },);
  return found === undefined ? undefined : found[1];
}

/**
 Reads one string field with Go's decoding rules.

 @param record - Parsed rule or operator object.

 @param name - JSON field name.

 @returns Field value, or the parse failure a wrong JSON type causes.

 @example
 ```ts
 readStringField({ record: { action: 'allow' }, name: 'action' }); // { value: 'allow' }
 ```
 */
export function readStringField(
  {
    record,
    name,
  }: {
    readonly record: Readonly<Record<string, unknown>>;
    readonly name: string;
  },
): { readonly value: string } | { readonly failure: string } {
  /**
   Raw JSON field value.
   */
  const raw = jsonField({
    record,
    name,
  },);
  if ((raw === undefined) || (raw === null))
    return { value: '', };
  if ((typeof raw) !== 'string')
    return { failure: `field ${name} is not a string`, };
  return { value: raw, };
}

/**
 Reads one boolean field with Go's decoding rules.

 @param record - Parsed rule or operator object.

 @param name - JSON field name.

 @returns Field value, or the parse failure a wrong JSON type causes.

 @example
 ```ts
 readBooleanField({ record: { enabled: true }, name: 'enabled' }); // { value: true }
 ```
 */
export function readBooleanField(
  {
    record,
    name,
  }: {
    readonly record: Readonly<Record<string, unknown>>;
    readonly name: string;
  },
): { readonly value: boolean } | { readonly failure: string } {
  /**
   Raw JSON field value.
   */
  const raw = jsonField({
    record,
    name,
  },);
  if ((raw === undefined) || (raw === null))
    return { value: false, };
  if ((typeof raw) !== 'boolean')
    return { failure: `field ${name} is not a boolean`, };
  return { value: raw, };
}

/**
 Reads one operator list field with Go's decoding rules.

 @param record - Parsed rule or operator object.

 @param name - JSON field name.

 @returns Array value, or the parse failure a wrong JSON type causes.

 @example
 ```ts
 readArrayField({ record: { list: [] }, name: 'list' }); // { value: [] }
 ```
 */
function readArrayField(
  {
    record,
    name,
  }: {
    readonly record: Readonly<Record<string, unknown>>;
    readonly name: string;
  },
): { readonly value: readonly unknown[] } | { readonly failure: string } {
  /**
   Raw JSON field value.
   */
  const raw = jsonField({
    record,
    name,
  },);
  if ((raw === undefined) || (raw === null))
    return { value: [], };
  if (!Array.isArray(raw,))
    return { failure: `field ${name} is not an array`, };
  return { value: raw, };
}

/**
 Reads one operator from a rule or a list child.

 @param raw - JSON value of the `operator` field or a child operator.

 @returns Parsed shape, or the parse failure that makes the daemon skip the rule.

 @example
 ```ts
 readOperatorShape({ raw: { type: 'simple', operand: 'process.path', data: '/usr/bin/x' } });
 ```
 */
export function readOperatorShape(
  { raw, }: { readonly raw: unknown; },
): { readonly shape: OperatorShape } | { readonly failure: string } {
  if ((raw === undefined) || (raw === null)) {
    return {
      shape: {
        type: '',
        operand: '',
        data: '',
        sensitive: false,
        list: [],
      },
    };
  }
  if (!isRecord(raw,))
    return { failure: 'operator is not an object', };
  /**
   Operator JSON object.
   */
  const record = raw;
  /**
   String fields read with Go's type rules.
   */
  const type = readStringField({
    record,
    name: 'type',
  },);
  if ('failure' in type)
    return { failure: type.failure, };
  /**
   Parsed operand field.
   */
  const operand = readStringField({
    record,
    name: 'operand',
  },);
  if ('failure' in operand)
    return { failure: operand.failure, };
  /**
   Parsed compare text.
   */
  const data = readStringField({
    record,
    name: 'data',
  },);
  if ('failure' in data)
    return { failure: data.failure, };
  /**
   Parsed case-sensitivity field.
   */
  const sensitive = readBooleanField({
    record,
    name: 'sensitive',
  },);
  if ('failure' in sensitive)
    return { failure: sensitive.failure, };
  /**
   Parsed child operator array.
   */
  const list = readArrayField({
    record,
    name: 'list',
  },);
  if ('failure' in list)
    return { failure: list.failure, };
  /**
   Parsed child operators.
   */
  const children: OperatorShape[] = [];
  for (const child of list.value) {
    /**
     One child operator parsed the same way as a top-level operator.
     */
    const parsed = readOperatorShape({ raw: child, },);
    if ('failure' in parsed)
      return { failure: parsed.failure, };
    children.push(parsed.shape,);
  }
  return {
    shape: {
      type: type.value,
      operand: operand.value,
      data: data.value,
      sensitive: sensitive.value,
      list: children,
    },
  };
}
