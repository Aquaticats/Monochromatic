// Fixture: lists whose last item ends with a closing parenthesis, with the trailing comma after it.
// Expected: zero stylistic/comma-dangle violations.

export type OneLineTuple = [(string | number),];
export type BrokenTuple = [
  string,
  (string | number),
];
export type DoublyParenthesizedTuple = [((string)),];
export type NestedTuple = [[(string),],];
export type CommentedTuple = [(string), /* kept */];
export const arrowDefault = (first = (1 + 2),) => first;
export function annotatedParameter(first: (string | number),): void {
  first.toString();
}
export type AnnotatedFunctionType = (first: (string),) => void;
export type DefaultedTypeParameter<Item = (string | number),> = Item;
export type ConstrainedTypeParameter<Item extends (string | number),> = Item;
export enum Valued {
  Sum = (1 + 2),
}
