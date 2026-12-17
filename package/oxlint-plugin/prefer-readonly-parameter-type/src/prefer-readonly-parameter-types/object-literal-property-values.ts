/**
 Value each object-literal property contributes to the value it builds.
 
 Provenance and reach both descend an authored object literal, and one of them
 omitted shorthand properties while the other handled them. A property assignment
 and a spread carry their subexpression, and a shorthand carries the name it
 reads; a method or accessor carries a body rather than a value, which callable
 analysis answers separately.
 
 @module
 */

import type { Node, } from 'typescript/ast';
import {
  isPropertyAssignment,
  isShorthandPropertyAssignment,
  isSpreadAssignment,
} from 'typescript/ast/is';

//region Property values
// Every property form that contributes a value expression to its literal.

/**
 Names the value expression one object-literal property contributes.
 
 @param property - Object-literal property candidate.
 
 @returns initializer, shorthand name, or spread expression, empty for a method or accessor.
 
 @example
 ```ts
 propertyValueNodes({ property });
 ```
 */
export function propertyValueNodes({
  property,
}: {
  readonly property: Node;
},): readonly Node[] {
  if (isPropertyAssignment(property,))
    return [property.initializer,];
  if (isShorthandPropertyAssignment(property,))
    return [property.name,];
  if (isSpreadAssignment(property,))
    return [property.expression,];
  return [];
}

//endregion Property values
