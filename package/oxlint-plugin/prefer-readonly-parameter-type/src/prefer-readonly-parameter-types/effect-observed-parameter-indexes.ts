/**
 Callback parameter positions carrying receiver-reachable state in one view call.
 
 @module
 */

import type { CallExpression, } from 'typescript/ast';
import {
  type Checker,
  SignatureKind,
  type Type,
} from 'typescript/sync';

import {
  asParameterIndex,
  type ParameterIndex,
} from './effect-slot-identity.ts';

/**
 Sentinel when the member does not describe what an argument position receives.
 */
export const OBSERVED_POSITIONS_UNAVAILABLE: unique symbol = Symbol(
  'member signature does not describe observer parameter positions',
);

/**
 Collects callback parameter positions carrying receiver-reachable state.
 
 Read from the member's own instantiated signature, never from how the observer
 annotates itself. TypeScript instantiates the member with the receiver's type
 arguments, so inside that signature the types exposing receiver state are the
 identical `Type` instances rather than merely equivalent ones. Both those
 arguments and the receiver type count: `forEach` hands the whole array to a
 third parameter, reaching the same state without any element parameter.
 
 The observer's own annotations cannot be used for this. A pre-declared
 function passed by reference, `states.map(operations.render)`, annotates its
 parameter independently, producing a structurally identical but distinct type
 that matches nothing. Matching against it silently found no position, and
 discharging on that emptiness dropped a real mutation.
 
 @param checker - TypeScript checker resolving parameter types.
 
 @param call - Read-only view call whose member signature is authoritative.
 
 @param argumentIndex - Position of observer among call arguments.
 
 @param elementTypes - Types the receiver view is instantiated over.
 
 @param receiverType - Receiver collection type.
 
 @returns positions exposing receiver state, or sentinel when undescribed.
 
 @example
 ```ts
 observedParameterIndexes({ checker, call, argumentIndex, elementTypes, receiverType });
 ```
 */
export function observedParameterIndexes({
  checker,
  call,
  argumentIndex,
  elementTypes,
  receiverType,
}: {
  readonly checker: Checker;
  readonly call: CallExpression;
  readonly argumentIndex: number;
  readonly elementTypes: readonly Type[];
  readonly receiverType: Type;
},): readonly ParameterIndex[] | typeof OBSERVED_POSITIONS_UNAVAILABLE {
  /**
   Member parameter symbol receiving observer at this position.
   */
  const memberParameter = checker.getResolvedSignature(call,)
    ?.getParameters()[argumentIndex];
  if (memberParameter === undefined)
    return OBSERVED_POSITIONS_UNAVAILABLE;
  /**
   Callback type the member declares for this position.
   */
  const declaredObserverType = checker.getTypeOfSymbolAtLocation(
    memberParameter,
    call.expression,
  );
  if (declaredObserverType === undefined)
    return OBSERVED_POSITIONS_UNAVAILABLE;
  // An optional member parameter, `toSorted(compareFn?)`, types as a union with
  // `undefined`, which exposes no call signature at all. Strip it first, or every
  // optional-observer member would look undescribed and stay opaque.
  /**
   Declared callback type with any optionality removed.
   */
  const presentObserverType = checker.getNonNullableType(
    declaredObserverType,
  );
  if (presentObserverType === undefined)
    return OBSERVED_POSITIONS_UNAVAILABLE;
  /**
   Call signature the member declares for this position.
   */
  const [declaredSignature,] = checker.getSignaturesOfType(
    presentObserverType,
    SignatureKind.Call,
  );
  if (declaredSignature === undefined)
    return OBSERVED_POSITIONS_UNAVAILABLE;
  return declaredSignature
    .getParameters()
    .flatMap(function reachableParameter(
      parameterSymbol,
      observerParameterIndex,
    ): readonly ParameterIndex[] {
      /**
       Instantiated member callback parameter type at this call.
       */
      const parameterType = checker.getTypeOfSymbolAtLocation(
        parameterSymbol,
        call.expression,
      );
      // An unresolved parameter type counts as reachable: failing to prove a
      // position safe must widen what propagates, never narrow it.
      /**
       Whether this position exposes state reachable from the receiver.
       */
      const reachable = (parameterType === undefined)
        || (parameterType === receiverType)
        || elementTypes.includes(parameterType,);
      return reachable
        ? [asParameterIndex(observerParameterIndex,),]
        : [];
    },);
}
