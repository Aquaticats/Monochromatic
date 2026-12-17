/**
 Deep readonly classification for standard collection and tuple shapes.
 
 @module
 */

import type {
  Checker,
  Project,
  Type,
  TypeReference,
} from 'typescript/sync';

import { combineClassifications, } from './readonly-classification-combine.ts';
import {
  mutableReadonlyClassification,
  prefixReadonlyClassification,
  type ReadonlyClassification,
} from './readonly-classification-model.ts';
import { classifyIndexMember, } from './readonly-index-classification.ts';

//region Collection vocabulary
// The sentinel for a type this module does not handle, the standard readonly
// generic owners, and the callback one reached collection value is
// classified with.

/**
 Sentinel when type is not a collection shape handled by this module.
 */
export const READONLY_COLLECTION_CLASSIFICATION_UNAVAILABLE: unique symbol = Symbol(
  'readonly collection classification unavailable',
);

/**
 Standard readonly generic collections classified through reachable type arguments.
 */
const READONLY_GENERIC_COLLECTION_OWNERS: ReadonlySet<string> = new Set([
  'ReadonlyMap',
  'ReadonlySet',
]);

/**
 Classifier callback for recursively reached collection values.
 */
type NestedReadonlyClassifier = (type: Type) => ReadonlyClassification;

//endregion Collection vocabulary

//region Per-shape classification
// One classifier per collection shape: mutable array, readonly array, generic
// collection, and tuple.

/**
 Classifies mutable array container and nested indexed values.
 
 @param checker - Semantic checker exposing index types.
 
 @param type - Standard mutable array type.
 
 @param classify - Recursive classifier for element values.
 
 @returns combined container and element classification.
 */
function classifyMutableArray({
  checker,
  project,
  type,
  classify,
}: {
  readonly checker: Checker;
  readonly project: Project;
  readonly type: Type;
  readonly classify: NestedReadonlyClassifier;
}): ReadonlyClassification {
  return combineClassifications([
    mutableReadonlyClassification({
      kind: 'array',
      segments: [],
      declarationOwners: [],
    },),
    ...checker
      .getIndexInfosOfType(type,)
      .map(function classifyMutableArrayIndex(indexInfo,): ReadonlyClassification {
        return classifyIndexMember({
          checker,
          project,
          indexInfo,
          classify,
          reportMutableIndex: false,
        },);
      },),
  ],);
}

/**
 Classifies readonly array indexed values.
 
 @param checker - Semantic checker exposing index types.
 
 @param type - Standard readonly array type.
 
 @param classify - Recursive classifier for element values.
 
 @returns combined nested element classification.
 */
function classifyReadonlyArray({
  checker,
  project,
  type,
  classify,
}: {
  readonly checker: Checker;
  readonly project: Project;
  readonly type: Type;
  readonly classify: NestedReadonlyClassifier;
}): ReadonlyClassification {
  return combineClassifications(checker
    .getIndexInfosOfType(type,)
    .map(function classifyReadonlyArrayIndex(indexInfo,): ReadonlyClassification {
      return classifyIndexMember({
        checker,
        project,
        indexInfo,
        classify,
        reportMutableIndex: false,
      },);
    },),);
}

/**
 Classifies readonly generic collection key and value arguments.
 
 @param checker - Semantic checker exposing type arguments.
 
 @param type - Readonly map or set reference.
 
 @param owner - Standard collection owner name.
 
 @param classify - Recursive classifier for reachable values.
 
 @returns combined key and value classification.
 */
function classifyReadonlyGeneric({
  checker,
  type,
  owner,
  classify,
}: {
  readonly checker: Checker;
  readonly type: TypeReference;
  readonly owner: string;
  readonly classify: NestedReadonlyClassifier;
}): ReadonlyClassification {
  return combineClassifications(checker
    .getTypeArguments(type,)
    .map(function classifyCollectionArgument(
      argument,
      index,
    ): ReadonlyClassification {
      return prefixReadonlyClassification({
        classification: classify(argument,),
        segment: {
          kind: 'index',
          keyType: owner === 'ReadonlyMap'
            ? (index === 0 ? 'key' : 'value')
            : 'value',
        },
      },);
    },),);
}

/**
 Classifies tuple mutability and every indexed element.
 
 @param checker - Semantic checker exposing tuple arguments.
 
 @param type - Semantic tuple type.
 
 @param classify - Recursive classifier for tuple elements.
 
 @returns combined tuple and element classification.
 */
function classifyTuple({
  checker,
  type,
  classify,
}: {
  readonly checker: Checker;
  readonly type: Type;
  readonly classify: NestedReadonlyClassifier;
}): ReadonlyClassification {
  if (!type.isTupleType())
    return { kind: 'deep-readonly', };
  /**
   Element causes addressed by tuple position.
   */
  const tupleElementResults = checker
    .getTypeArguments(type,)
    .map(function classifyTupleElement(
      element,
      index,
    ): ReadonlyClassification {
      return prefixReadonlyClassification({
        classification: classify(element,),
        segment: {
          kind: 'index',
          keyType: String(index,),
        },
      },);
    },);
  return combineClassifications([
    ...type
      .getTarget()
      .readonly
      ? []
      : [mutableReadonlyClassification({
        kind: 'tuple',
        segments: [],
        declarationOwners: [],
      },),],
    ...tupleElementResults,
  ],);
}

//endregion Per-shape classification

//region The entry point
// The dispatch that classifies a collection shape and returns the sentinel for
// an ordinary object.

/**
 Classifies collection shape or returns unavailable sentinel for ordinary objects.
 
 @param checker - Semantic checker owning collection type.
 
 @param type - Current type candidate.
 
 @param owner - Declared type owner name.
 
 @param classify - Recursive classifier for reachable values.
 
 @returns complete collection classification or unavailable sentinel.
 
 @example
 ```ts
 classifyReadonlyCollection({ checker, type, owner, classify });
 ```
 */
export function classifyReadonlyCollection({
  checker,
  project,
  type,
  owner,
  classify,
}: {
  readonly checker: Checker;
  readonly project: Project;
  readonly type: Type;
  readonly owner: string;
  readonly classify: NestedReadonlyClassifier;
}): ReadonlyClassification | typeof READONLY_COLLECTION_CLASSIFICATION_UNAVAILABLE {
  if (checker.isArrayType(type,) && (owner === 'Array')) {
    return classifyMutableArray({
      checker,
      project,
      type,
      classify,
    },);
  }
  if (READONLY_GENERIC_COLLECTION_OWNERS.has(owner,) && type.isTypeReference()) {
    return classifyReadonlyGeneric({
      checker,
      type,
      owner,
      classify,
    },);
  }
  if (owner === 'ReadonlyArray') {
    return classifyReadonlyArray({
      checker,
      project,
      type,
      classify,
    },);
  }
  if (type.isTupleType()) {
    return classifyTuple({
      checker,
      type,
      classify,
    },);
  }
  return READONLY_COLLECTION_CLASSIFICATION_UNAVAILABLE;
}
//endregion The entry point
