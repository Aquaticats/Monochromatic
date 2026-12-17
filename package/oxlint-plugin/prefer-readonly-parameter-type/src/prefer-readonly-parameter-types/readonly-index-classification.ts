/**
 Classification of one index signature, shared by array and object classifiers.
 
 The two classifiers disagreed about a non-readonly index: one reported the index
 slot as a writable cause, and the array classifier omitted it because the mutable
 array cause already names the writable receiver. One helper now answers the index
 question, with reporting of the mutable slot supplied by the caller.
 
 @module
 */

import type {
  Checker,
  IndexInfo,
  Project,
  Type,
} from 'typescript/sync';

import {
  mutableReadonlyClassification,
  prefixReadonlyClassification,
  type ReadonlyClassification,
} from './readonly-classification-model.ts';
import { writableIndexOwners, } from './readonly-writable-declaration.ts';

//region Index classification
// The single classification of one semantically reachable index signature.

/**
 Classifies one index signature, optionally reporting its own slot as writable.
 
 @param checker - Semantic checker rendering index key type text.
 
 @param project - TypeScript project resolving writable index declaration owners.
 
 @param indexInfo - Index signature being classified.
 
 @param classify - Recursive classifier for indexed value type.
 
 @param reportMutableIndex - Whether a non-readonly index reports its own writable slot.
 
 @returns writable index cause, prefixed value classification, or readonly value result.
 
 @example
 ```ts
 classifyIndexMember({
   checker,
   project,
   indexInfo,
   classify,
   reportMutableIndex: true,
 });
 ```
 */
export function classifyIndexMember({
  checker,
  project,
  indexInfo,
  classify,
  reportMutableIndex,
}: {
  readonly checker: Checker;
  readonly project: Project;
  readonly indexInfo: IndexInfo;
  readonly classify: (type: Type) => ReadonlyClassification;
  readonly reportMutableIndex: boolean;
}): ReadonlyClassification {
  /**
   Access segment naming the semantic index key type.
   */
  const segment = {
    kind: 'index' as const,
    keyType: checker.typeToString(indexInfo.keyType,),
  };
  if (reportMutableIndex && (!indexInfo.isReadonly)) {
    return mutableReadonlyClassification({
      kind: 'index',
      segments: [segment,],
      declarationOwners: writableIndexOwners({
        indexInfo,
        project,
      },),
    },);
  }
  return prefixReadonlyClassification({
    classification: classify(indexInfo.valueType,),
    segment,
  },);
}

//endregion Index classification
