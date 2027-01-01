/**
 The one owner of the question "which runtime expression is inside these transparent wrappers?".

 Parentheses and TypeScript-only wrappers change no runtime value, so rules
 that inspect the value beneath them strip the same wrapper node types. The
 answer lives here once, so a wrapper type added or removed reaches every
 caller.

 @module
 */

//region Wrapper kinds

/**
 Wrapper node kinds that carry the expression they wrap in their `expression`
 property without changing its runtime value.
 */
const TRANSPARENT_WRAPPER_TYPES: ReadonlySet<string> = new Set([
  'ParenthesizedExpression',
  'TSAsExpression',
  'TSSatisfiesExpression',
  'TSTypeAssertion',
  'TSNonNullExpression',
  'TSInstantiationExpression',
]);

//endregion Wrapper kinds

//region Unwrapping

/**
 Narrows an expression to a transparent wrapper node with an expression child.
 
 @param expression - expression candidate to inspect
 
 @returns whether `expression` is a transparent wrapper carrying an object child
 
 @example
 ```ts
 isTransparentWrapper(wrapper); // true for `value as string`
 ```
 */
function isTransparentWrapper<
  Expression extends { readonly type: string; },
  >(
  expression: Expression,
  ): expression is Expression & { readonly expression: Expression; } {
  if (!TRANSPARENT_WRAPPER_TYPES.has(expression.type,))
    return false;
  return ('expression' in expression)
    && ((typeof expression.expression) === 'object')
    && (expression.expression !== null);
}

/**
 Returns expression with transparent wrappers removed.
 
 Strips every transparent wrapper in a loop, so deep wrapper chains keep a flat
 stack. Callers pass the host's expression type and receive the same type back.
 
 @param expression - expression that may be wrapped by parentheses or TS-only casts
 
 @returns runtime expression inside transparent wrappers
 
 @example
 ```ts
 unwrapExpression({ expression: callback });
 ```
 */
export function unwrapExpression<
  Expression extends { readonly type: string; },
  >({
    expression,
  }: {
    readonly expression: Expression;
  },): Expression {
  /**
   Expression cursor advancing inward one transparent wrapper at a time.
   */
  const cursor = { current: expression, };
  while (isTransparentWrapper(cursor.current,)) {
    /**
     Inner expression of the transparent wrapper at the cursor.
     */
    const inner = cursor.current
      .expression;
    cursor.current = inner;
  }
  return cursor.current;
}

//endregion Unwrapping
