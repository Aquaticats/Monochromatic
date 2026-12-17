/**
 Element-flow derivation for default-library read-only view calls.
 
 @module
 */

import type {
  CallExpression,
  Expression,
  Node,
} from 'typescript/ast';
import type {
  Checker,
  Project,
  Type,
} from 'typescript/sync';

import { callableDeclaration, } from './effect-call-resolution.ts';
import { expressionOrigins, } from './effect-binding-origins.ts';
import { expressionElementOrigins, } from './effect-element-origin.ts';
import { typeDefinitelyCallable, } from './effect-definitely-callable.ts';
import {
  defaultLibraryMember,
  NOT_DEFAULT_LIBRARY_MEMBER,
} from './effect-member-result-relation.ts';
import { effectOriginLocation, } from './effect-origin-location.ts';
import {
  OBSERVED_POSITIONS_UNAVAILABLE,
  observedParameterIndexes,
} from './effect-observed-parameter-indexes.ts';
import { viewResultUnaccounted, } from './effect-view-result-gate.ts';
import {
  expressionCanCarryMutableState,
  typeCanCarryMutableState,
} from './effect-primitive-origin.ts';
import type { EffectSlot, } from './effect-slot-identity.ts';
import {
  callableKey,
  type EffectCallableDeclaration,
  type ElementApplication,
  type MutableEffectSummary,
  NO_SLOT_ORIGIN,
  OWNED_CALLABLE_UNAVAILABLE,
  type SlotOrigins,
} from './effect-summary-model.ts';

//region View-call shapes
// The sentinel for a view call that leaves reachable user code unproven, one
// argument at its own position, one observer backed by an owned implementation,
// and the sentinel for a member that describes no argument position.

/**
 Sentinel when a read-only view call leaves reachable user code unproven.
 */
export const READONLY_VIEW_UNDISCHARGED: unique symbol = Symbol(
  'read-only view call has unanalyzable reachable user code',
);

/**
 One call argument whose semantic type resolved, kept at its own position.
 */
type TypedArgument = {
  readonly argument: Expression;
  readonly argumentType: Type;
  readonly argumentIndex: number;
};

/**
 One observer argument backed by an owned implementation.
 */
type OwnedObserver = TypedArgument & {
  readonly declaration: EffectCallableDeclaration;
};

//endregion View-call shapes

//region Element-flow relations
// The relations one default-library read-only view call derives, answering only
// the reachable-user-code question.

/**
 Derives element-flow relations for one default-library read-only view call.
 
 Answers only the reachable-user-code question; the caller has already proven
 that the member cannot restructure the receiver. Every path that cannot be
 derived returns the undischarged sentinel so the receiver stays opaque:
 a member observing elements with no caller-supplied observer, such as `join`
 or a bare `toSorted()`, supplies nothing to analyze, and an observer whose
 implementation is not owned source cannot be analyzed at all.
 
 @param project - TypeScript project resolving observer declarations.
 
 @param checker - TypeScript checker resolving receiver and parameter types.
 
 @param bindingOriginBySymbolId - Current callable parameter and alias origins.
 
 @param call - Read-only view call expression.
 
 @param receiver - Receiver expression rooted at a caller parameter.
 
 @param receiverSlot - Caller slot owning receiver.
 
 @param analysisRoot - Optional external implementation root.
 
 @returns derived relations, or sentinel when reachable code stays unproven.
 
 @example
 ```ts
 readonlyViewElementApplications({ project, checker, call, receiver, receiverSlot });
 ```
 */
export function readonlyViewElementApplications({
  project,
  checker,
  bindingOriginBySymbolId,
  call,
  receiver,
  receiverSlot,
  analysisRoot,
  body,
}: {
  readonly project: Project;
  readonly checker: Checker;
  readonly bindingOriginBySymbolId: ReadonlyMap<number, SlotOrigins>;
  readonly call: CallExpression;
  readonly receiver: Expression;
  readonly receiverSlot: EffectSlot;
  readonly analysisRoot?: string;
  readonly body?: Node;
},): readonly ElementApplication[] | typeof READONLY_VIEW_UNDISCHARGED {
  /**
   Receiver collection type carrying the element type argument.
   */
  const receiverType = checker.getTypeAtLocation(receiver,);
  if ((receiverType === undefined) || (!receiverType.isTypeReference()))
    return READONLY_VIEW_UNDISCHARGED;
  // Every type argument counts, not just the first. `ReadonlyArray<T>` puts its
  // element at 0, but `ReadonlyMap<K, V>` puts the key there and the value that
  // callbacks receive at 1, so reading only position 0 misses map values.
  /**
   Types the read-only view is instantiated over.
   */
  const elementTypes = checker.getTypeArguments(receiverType,);
  if (elementTypes.length === 0)
    return READONLY_VIEW_UNDISCHARGED;
  // A member that builds a collection result routes it through
  // `ArraySpeciesCreate`, which reads `constructor[Symbol.species]` and calls
  // whatever it returns. That user code then receives everything the result
  // holds, which for `filter`, `slice`, `concat`, `flat` and an identity `map`
  // is the receiver's own elements. Measured in
  // `doc/decision/prefer-readonly-effect-model-split.md`.
  //
  // Whether a member consults species is not derivable: `toReversed`, `with`
  // and `toSpliced` build new arrays without it. So the derivable and
  // conservative test is what the result could carry. A result holding only
  // primitives keeps receiver state out of the channel however it is built,
  // which is what rescues `map` with a primitive-returning observer.
  //
  // Species is not the only way state leaves through the result. A member can
  // simply hand an element back, `find` and `findLast` returning `T | undefined`,
  // and that element is the receiver's own. Both routes are the same question,
  // what the result exposes, so both go through one predicate.
  //
  // This over-restricts members that return the receiver itself, `sort`, and
  // members that never construct, `reduce` accumulating into an array, since
  // neither is distinguishable here. Both directions fail closed.
  /**
   Instantiated result type of this call.
   */
  const resultType = checker.getTypeAtLocation(call,);
  if (resultType === undefined)
    return READONLY_VIEW_UNDISCHARGED;
  if (viewResultUnaccounted({
    project,
    checker,
    call,
    resultType,
    elementTypes,
    ...(body === undefined) ? {} : { body, },
  },))
    return READONLY_VIEW_UNDISCHARGED;
  /**
   Every argument paired with its resolved type.
   */
  const typedArguments = [...call.arguments,]
    .flatMap(function typedArgument(
      argument,
      argumentIndex,
    ): readonly TypedArgument[] {
      /**
       Argument type, absent when the checker cannot resolve it.
       */
      const argumentType = checker.getTypeAtLocation(argument,);
      return (argumentType === undefined)
        ? []
        : [{
          argument,
          argumentType,
          argumentIndex,
        },];
    },);
  /**
   Argument count at the call site.
   */
  const argumentCount = call.arguments
    .length;
  if (typedArguments.length !== argumentCount)
    return READONLY_VIEW_UNDISCHARGED;
  /**
   Arguments that are definitely callable at runtime.
   */
  const observers = typedArguments
    .filter(function callableArgument({ argumentType, },): boolean {
      return typeDefinitelyCallable({
        checker,
        type: argumentType,
      },);
    },);
  if (observers.length === 0)
    return READONLY_VIEW_UNDISCHARGED;
  // Anything else passed alongside the observers reaches the member by a route
  // the element-flow derivation does not describe, `map`'s `thisArg` being the
  // standing example, so state arriving that way leaves the call underived.
  /* "Arriving" is the whole of it. Asking whether the argument's type can carry state asked
   * something wider: a fold's `[]` seed is an object, so the type test said yes, while the
   * value holds nothing at the moment of the call and nothing the receiver owns can arrive
   * through it. What the observer puts in afterwards is the observer's effect. */
  if (typedArguments
    .some(function unobservedArgument({ argument, },): boolean {
      if (observers
        .some(function isObserver(observer,): boolean {
          return observer.argument === argument;
        },))
        return false;
      if (!expressionCanCarryMutableState({
        checker,
        node: argument,
      },))
        return false;
      /**
       Caller parameters this argument already holds when the call is made.
       */
      const arriving = expressionOrigins({
        project,
        bindingOriginBySymbolId,
        node: argument,
      },);
      return arriving.size > 0;
    },))
    return READONLY_VIEW_UNDISCHARGED;
  /**
   Owned declarations behind every observer argument.
   */
  const ownedObservers = observers
    .flatMap(function ownedObserver({
      argument,
      argumentType,
      argumentIndex,
    },): readonly OwnedObserver[] {
      /**
       Observer implementation, absent when it is not owned source.
       */
      const declaration = callableDeclaration({
        project,
        node: argument,
        ...(analysisRoot === undefined) ? {} : { analysisRoot, },
      },);
      return (declaration === OWNED_CALLABLE_UNAVAILABLE)
        ? []
        : [{
          argument,
          argumentType,
          argumentIndex,
          declaration,
        },];
    },);
  if (ownedObservers.length !== observers.length)
    return READONLY_VIEW_UNDISCHARGED;
  /**
   Positions the member hands receiver state to, per observer.
   */
  const observedPositions = ownedObservers
    .map(function positionsFor({ argumentIndex, },) {
      return observedParameterIndexes({
        checker,
        call,
        argumentIndex,
        elementTypes,
        receiverType,
      },);
    },);
  if (observedPositions
    .some(function undescribed(positions,): boolean {
      return positions === OBSERVED_POSITIONS_UNAVAILABLE;
    },))
    return READONLY_VIEW_UNDISCHARGED;
  /**
   Default-library member this call selected, absent when it cannot be named.
   */
  const member = defaultLibraryMember({
    project,
    checker,
    call,
  },);
  if (member === NOT_DEFAULT_LIBRARY_MEMBER)
    return READONLY_VIEW_UNDISCHARGED;
  /**
   Repository-relative path and one-based line locating this call.
   */
  const callSiteLocation = effectOriginLocation({ node: call, },);
  return ownedObservers
    .map(function application(
      { declaration, },
      observerIndex,
    ): ElementApplication {
      /**
       Positions for this observer, already proven described above.
       */
      const positions = observedPositions[observerIndex];
      return {
        receiverSlot,
        callbackKey: callableKey(declaration,),
        observerParameterIndexes: (positions === undefined)
          || (positions === OBSERVED_POSITIONS_UNAVAILABLE)
          ? []
          : positions,
        memberName: member.memberName,
        callSiteLocation,
      };
    },);
}

//endregion Element-flow relations

//region Recording on a parameter
// Recording those relations for a view call made on one parameter.

/**
 Records element-flow relations for a read-only view call on a parameter.
 
 @param project - TypeScript project resolving observer declarations.
 
 @param checker - TypeScript checker resolving receiver and parameter types.
 
 @param bindingOriginBySymbolId - Current callable parameter and alias origins.
 
 @param call - Read-only view call expression.
 
 @param receiver - Receiver expression whose element origins are required.
 
 @param summary - Caller summary receiving derived relations.
 
 @param analysisRoot - Optional external implementation root.
 
 @returns whether call was fully derived and needs no opaque fallback.
 
 @mutates summary - Appends derived element-flow relations.
 
 @example
 ```ts
 recordReadonlyViewApplications({ project, checker, bindingOriginBySymbolId, call, receiver, summary });
 ```
 */
export function recordReadonlyViewApplications({
  project,
  checker,
  bindingOriginBySymbolId,
  call,
  receiver,
  summary,
  analysisRoot,
  body,
}: {
  readonly project: Project;
  readonly checker: Checker;
  readonly bindingOriginBySymbolId: ReadonlyMap<number, SlotOrigins>;
  readonly call: CallExpression;
  readonly receiver: Expression;
  readonly summary: MutableEffectSummary;
  readonly analysisRoot?: string;
  readonly body?: Node;
},): boolean {
  // The element question rather than the value question, and the two differ exactly
  // where this derivation is needed most. A receiver that is a container another
  // member built, `rows.filter(keep).reduce(fold, 0)` in either its chained or its
  // bound spelling, is a value no parameter holds, so asking which parameter owns it
  // answers nothing and this returns before deriving anything. The call then falls to
  // the receiver claim, which cannot answer for a member carrying an observer, and the
  // parameter stayed opaque for a fold that reads a length. Asking where the receiver's
  // elements came from answers the parameter, which is what the observer derivation is
  // about: the observer receives elements, never the container.
  //
  // Widening only, never narrowing: for a receiver that is a parameter the element walk
  // finds no declaration initializer to follow and falls back to exactly the value
  // origins, which is why every container fixture reads identically across the change.
  /**
   Caller parameters owning receiver elements, when receiver can carry mutable state.
   */
  const receiverOrigins = expressionCanCarryMutableState({
    checker,
    node: receiver,
  },)
    ? expressionElementOrigins({
      project,
      bindingOriginBySymbolId,
      node: receiver,
    },)
    : NO_SLOT_ORIGIN;
  if (receiverOrigins.size === 0)
    return false;
  /**
   Relations derived for every parameter the receiver can hold.
   */
  const derived: ElementApplication[] = [];
  /* One derivation per origin, accumulated before anything is recorded. Discharge
   * depends on the call and the receiver's type rather than on which parameter the
   * receiver came from, so these agree in practice; a disagreement must still leave
   * the whole call to the opaque boundary instead of recording a partial answer for
   * the origins that happened to derive. */
  for (const receiverSlot of receiverOrigins) {
    /**
     Derived relations for one origin, or sentinel when user code stays unproven.
     */
    const applications = readonlyViewElementApplications({
      project,
      checker,
      bindingOriginBySymbolId,
      call,
      receiver,
      receiverSlot,
      ...(body === undefined) ? {} : { body, },
      ...(analysisRoot === undefined) ? {} : { analysisRoot, },
    },);
    if (applications === READONLY_VIEW_UNDISCHARGED)
      return false;
    applications.forEach(function collect(application,): void {
      derived.push(application,);
    },);
  }
  derived.forEach(function record(application,): void {
    summary.elementApplications
      .push(application,);
  },);
  return true;
}
//endregion Recording on a parameter
