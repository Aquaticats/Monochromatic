/**
 Sampled values and object-entry helpers for declared-type generation.
 
 @module
 */

import { SYMBOL_NAMES, } from './declared-type-ast.ts';

/**
 A drawn value and TypeScript source that evaluates to an equal value.
 */
export type Sampled = {
  readonly value: unknown;
  readonly source: string
};

/**
 Runtime symbols keyed by the constant names the generated file declares.
 */
export const RUNTIME_SYMBOLS: Readonly<Record<string, symbol>> = Object.fromEntries(SYMBOL_NAMES.map(function toSymbol(name: string,) {
  return [
    name,
    Symbol(name,),
  ];
},),);

/**
 Most elements per sampled array, Set, or Map.
 */
export const MAX_ELEMENTS = 3;

/**
 Most extra keys an index signature contributes.
 */
export const MAX_INDEX_KEYS = 2;

/**
 One drawn object entry: runtime key, key source, and sampled value.
 */
export type Entry = {
  readonly key: PropertyKey;
  readonly keySource: string;
  readonly sampled: Sampled
};

/**
 Drawn key paired with its sampled value, before it becomes an entry or Map pair.
 */
export type KeyedSample<Key,> = readonly [
  Key,
  Sampled
];

/**
 Uniqueness selector of keyed samples.

 @param keyed - Key and sample.

 @returns Key.

 @example
 ```ts
 keyOfPair(['a', sampled,]); // 'a'
 ```
 */
export function keyOfPair<const Key,>(keyed: KeyedSample<Key>,): Key {
  return keyed[0];
}

/**
 Scalar sample whose source is its JSON form.

 @param value - Scalar value.

 @returns Sampled scalar.

 @example
 ```ts
 scalar(1); // { value: 1, source: '1' }
 ```
 */
export function scalar(value: unknown,): Sampled {
  return {
    source: value === undefined ? 'undefined' : JSON.stringify(value,),
    value,
  };
}

/**
 Entry for a declared property or an index-signature key.

 @param key - String key or symbol constant name.

 @param symbolKey - Whether `key` names a symbol constant.

 @param sampled - Sampled value.

 @returns Entry with runtime key and source key.

 @throws When `key` names no runtime symbol.

 @example
 ```ts
 entryOf({ key: 'a', symbolKey: false, sampled, });
 ```
 */
export function entryOf({
  key,
  symbolKey,
  sampled,
}: {
  readonly key: string;
  readonly symbolKey: boolean;
  readonly sampled: Sampled
},): Entry {
  if (!symbolKey)
    return {
      key,
      keySource: JSON.stringify(key,),
      sampled,
    };
  /**
   Runtime symbol for the constant name.
   */
  const symbol = RUNTIME_SYMBOLS[key];
  if (symbol === undefined)
    throw new Error(`no runtime symbol for ${key}`,);
  return {
    key: symbol,
    keySource: `[${key}]`,
    sampled,
  };
}

/**
 Assemble drawn entries into an object and its literal source.

 @param entries - Present entries in order.

 @returns Sampled object.

 @example
 ```ts
 objectOf([entry,]);
 ```
 */
export function objectOf(entries: readonly Entry[],): Sampled {
  return {
    source: `{ ${entries.map(function property(entry: Entry,) {
      return `${entry.keySource}: ${entry.sampled
        .source}`;
    },)
      .join(', ',)} }`,
    value: Object.defineProperties(
      {},
      Object.fromEntries(entries.map(function toDescriptor(entry: Entry,) {
        return [
          entry.key,
          {
            configurable: true,
            enumerable: true,
            value: entry.sampled
              .value,
            writable: true,
          },
        ];
      },),),
    ),
  };
}

/**
 Extra keys an index signature may contribute, never colliding with declared props.

 @param keyKind - Signature key kind.

 @returns Key names; `SYM_INDEX` names a symbol constant.

 @example
 ```ts
 indexKeys('template'); // ['k1', 'kz']
 ```
 */
export function indexKeys(keyKind: 'number' | 'string' | 'symbol' | 'template',): readonly string[] {
  return {
    number: [
      '0',
      '1',
    ],
    string: [
      'x',
      'y',
    ],
    symbol: ['SYM_INDEX',],
    template: [
      'k1',
      'kz',
    ],
  }[keyKind];
}
