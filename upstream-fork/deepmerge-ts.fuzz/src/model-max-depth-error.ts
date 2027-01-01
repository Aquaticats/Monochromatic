/**
 Raised when a tree merge reaches `maxDepth` without an `onMaxDepth` handler.

 @example
 ```ts
 throw new ModelMaxDepthError(1);
 ```
 */
export class ModelMaxDepthError extends Error {
  /**
   Depth limit that was reached.
   */
  readonly maxDepth: number;

  /**
   @param maxDepth - Depth limit that was reached.
   */
  constructor(maxDepth: number,) {
    super(`The maximum merge depth of ${String(maxDepth,)} was reached.`,);
    this.name = 'ModelMaxDepthError';
    this.maxDepth = maxDepth;
  }
}
