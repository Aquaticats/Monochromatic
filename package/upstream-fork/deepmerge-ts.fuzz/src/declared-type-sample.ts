/**
 Value sampler for declared types: a fast-check arbitrary per type tree that
 draws only values assignable to the emitted type, each paired with its
 TypeScript source.

 The source is type-directed: Sets and Maps get explicit type arguments from
 the union member the value was actually drawn from, so an input never
 depends on how TypeScript infers a collection's element type under a union
 context (that inference produced false failures). Union members are chosen
 per draw, optional properties are sometimes omitted (never set to
 `undefined`, since the repo compiles with `exactOptionalPropertyTypes`),
 index signatures contribute zero to two extra keys of their key kind, and
 wrappers adjust optionality the way `Partial` and `Required` do.

 Symbol keys use {@link RUNTIME_SYMBOLS}, whose names match the `unique
 symbol` constants the generated file declares.

 @module
 */

import {
  array,
  boolean,
  constant,
  constantFrom,
  oneof,
  tuple,
  uniqueArray,
  type Arbitrary,
} from 'fast-check';

import {
  type Entry,
  entryOf,
  indexKeys,
  keyOfPair,
  type KeyedSample,
  MAX_ELEMENTS,
  MAX_INDEX_KEYS,
  objectOf,
  scalar,
  type Sampled,
} from './declared-type-sample-entry.ts';
import { LEAF_INTEGER, } from './declared-type-leaf.ts';
import {
  emitType,
  type ObjectNode,
  type PropNode,
  type TypeNode,
} from './declared-type-ast.ts';

/**
 A drawn value and TypeScript source that evaluates to an equal value.
 
 @internal
 */
export type { Sampled, } from './declared-type-sample-entry.ts';

/**
 Runtime symbols keyed by the constant names the generated file declares.
 
 @internal
 */
export { RUNTIME_SYMBOLS, } from './declared-type-sample-entry.ts';

/**
 Entries of one object type, honoring wrappers and index signatures.

 @param node - Object type.

 @returns Arbitrary of present entries.

 @example
 ```ts
 const entries = sampleEntries(node);
 ```
 */
function sampleEntries(node: ObjectNode,): Arbitrary<readonly Entry[]> {
  /**
   One arbitrary per declared property; omitted ones yield an empty list.
   */
  const props = node.props
    .map(function sampleProp(prop: PropNode,): Arbitrary<readonly Entry[]> {
    /**
     Whether this property may be omitted under the wrapper.
     */
      const omittable = (node.wrapper === 'partial') || (prop.optional && (node.wrapper !== 'required'));
    /**
     Present entry arbitrary.
     */
      const present = sampleValue(prop.type,)
        .map(function toEntry(sampled: Sampled,): readonly Entry[] {
          return [entryOf({
            key: prop.key,
            sampled,
            symbolKey: prop.symbolKey,
          },),];
        },);
      return omittable ? oneof(
        constant<readonly Entry[]>([],),
        present,
      ) : present;
    },);
  /**
   Extra index-signature entries.
   */
  const extras: Arbitrary<readonly Entry[]> = node.index
    .keyKind
    === 'none'
    ? constant([],)
    : uniqueArray(
      tuple(
        constantFrom(...indexKeys(node.index
          .keyKind,),),
        sampleValue(node.index
          .value,),
      ),
      {
        maxLength: MAX_INDEX_KEYS,
        selector: keyOfPair,
      },
    )
      .map(function toEntries(pairs: readonly KeyedSample<string>[],) {
        return pairs.map(function toEntry([key, sampled,]: KeyedSample<string>,) {
          return entryOf({
            key,
            sampled,
            symbolKey: key === 'SYM_INDEX',
          },);
        },);
      },);
  return tuple(
    tuple(...props,),
    extras,
  )
    .map(function flatten([declared, extra,]: readonly [
      readonly (readonly Entry[])[],
      readonly Entry[]
    ],) {
      return [
        ...declared.flat(),
        ...extra,
      ];
    },);
}

/**
 Sampler for arrays, tuples, and Sets.

 @param node - Collection type.

 @returns Arbitrary of conforming collections.

 @example
 ```ts
 const samples = sampleCollection({ kind: 'set', element: { kind: 'number', }, readonly: false, });
 ```
 */
function sampleCollection(node: Extract<TypeNode, { readonly kind: 'array' | 'set' | 'tuple'; }>,): Arbitrary<Sampled> {
  /**
   Element samples: one per tuple slot, or up to a few for arrays and Sets.
   */
  const items = node.kind === 'tuple'
    ? tuple(...node.elements
      .map(sampleValue,),)
    : array(
      sampleValue(node.element,),
      { maxLength: MAX_ELEMENTS, },
    );
  return items.map(function toCollection(samples: readonly Sampled[],): Sampled {
    /**
     Element sources joined for a literal.
     */
    const inner = samples.map(function sourceOf(sample: Sampled,) {
      return sample.source;
    },)
      .join(', ',);
    /**
     Element values.
     */
    const values = samples.map(function valueOf(sample: Sampled,) {
      return sample.value;
    },);
    if (node.kind === 'set')
      return {
        source: `new Set<${emitType(node.element,)}>([${inner}])`,
        value: new Set(values,),
      };
    return {
      source: `[${inner}]`,
      value: values,
    };
  },);
}

/**
 Sampler for Maps, with unique keys of the declared key kind.

 @param node - Map type.

 @returns Arbitrary of conforming Maps.

 @example
 ```ts
 const samples = sampleMap({ kind: 'map', keyKind: 'string', value: { kind: 'number', }, readonly: false, });
 ```
 */
function sampleMap(node: Extract<TypeNode, { readonly kind: 'map'; }>,): Arbitrary<Sampled> {
  /**
   Keys of the declared key kind.
   */
  const keys = node.keyKind === 'string' ? constantFrom<number | string>(
    'k',
    'm',
  ) : constantFrom<number | string>(
    1,
    2,
  );
  return uniqueArray(
    tuple(
      keys,
      sampleValue(node.value,),
    ),
    {
      maxLength: MAX_ELEMENTS,
      selector: keyOfPair,
    },
  )
    .map(function toMap(entries: readonly KeyedSample<number | string>[],): Sampled {
      return {
        source: `new Map<${node.keyKind}, ${emitType(node.value,)}>([${entries.map(function entrySource([key, sampled,]: KeyedSample<number | string>,) {
        return `[${JSON.stringify(key,)}, ${sampled.source}]`;
      },)
          .join(', ',)}])`,
        value: new Map(entries.map(function entryValue([key, sampled,]: KeyedSample<number | string>,) {
          return [
            key,
            sampled.value,
          ];
        },),),
      };
    },);
}

/**
 Sampler producing values assignable to a declared type, with their source.

 @param node - Declared type.

 @returns Arbitrary of conforming samples.

 @throws When a new node kind has no sampler branch.

 @example
 ```ts
 const samples = sampleValue({ kind: 'number', });
 ```
 */
export function sampleValue(node: TypeNode,): Arbitrary<Sampled> {
  if ((node.kind === 'number') || (node.kind === 'brand'))
    return LEAF_INTEGER.map(function toScalar(value: unknown,): Sampled {
      return scalar(value,);
    },);
  if (node.kind === 'string')
    return constantFrom(
      'a',
      'b',
      'zz',
    )
      .map(function toScalar(value: unknown,): Sampled {
        return scalar(value,);
      },);
  if (node.kind === 'boolean')
    return boolean()
      .map(function toScalar(value: unknown,): Sampled {
        return scalar(value,);
      },);
  if ((node.kind === 'null') || (node.kind === 'undefined'))
    return constant(scalar(node.kind === 'null' ? null : undefined,),);
  if (node.kind === 'literal')
    return constant(scalar(node.value,),);
  if (node.kind === 'date') {
    return LEAF_INTEGER.map(function toDate(offset: number,): Sampled {
      return {
        source: `new Date(${String(Math.abs(offset,),)})`,
        value: new Date(Math.abs(offset,),),
      };
    },);
  }
  if (node.kind === 'regexp') {
    return constantFrom(
      'x',
      'y',
    )
      .map(function toRegExp(pattern: string,): Sampled {
        return {
          source: `new RegExp(${JSON.stringify(pattern,)}, "gu")`,
        // oxlint-disable-next-line no-restricted-syntax/no-regex -- a RegExp object is the leaf value under test; its one-letter pattern is never matched against input.
          value: new RegExp(
            pattern,
            'gu',
          ),
        };
      },);
  }
  if ((node.kind === 'array') || (node.kind === 'tuple')
    || (node.kind === 'set'))
    return sampleCollection(node,);
  if (node.kind === 'map')
    return sampleMap(node,);
  if (node.kind === 'union')
    return oneof(...node.members
      .map(sampleValue,),);
  if (node.kind === 'record') {
    return tuple(...node.keys
      .map(function entry(key: string,) {
        return sampleValue(node.value,)
          .map(function toEntry(sampled: Sampled,) {
            return entryOf({
              key,
              sampled,
              symbolKey: false,
            },);
          },);
      },),)
      .map(function toObject(entries: readonly Entry[],): Sampled {
        return objectOf(entries,);
      },);
  }
  if (node.kind === 'box') {
    return sampleValue(node.inner,)
      .map(function toBox(inner: Sampled,) {
        return objectOf([
          entryOf({
            key: 'v',
            sampled: inner,
            symbolKey: false,
          },),
          entryOf({
            key: 'tag',
            sampled: scalar('s',),
            symbolKey: false,
          },),
        ],);
      },);
  }
  if (node.kind === 'intersection') {
    return tuple(
      sampleEntries(node.left,),
      sampleEntries(node.right,),
    )
      .map(function combine([left, right,]: readonly [
        readonly Entry[],
        readonly Entry[]
      ],) {
        return objectOf([
          ...left,
          ...right,
        ],);
      },);
  }
  // LeafNode's kind is itself a union, so the chain cannot narrow node to never; check the last kind explicitly.
  if (node.kind !== 'object')
    throw new Error(`sampleValue: unhandled node ${JSON.stringify(node,)}`,);
  return sampleEntries(node,)
    .map(function toObject(entries: readonly Entry[],): Sampled {
      return objectOf(entries,);
    },);
}
