/**
 The one owner of the question "is this comment a TSDoc block?".

 Both the TSDoc plugin and the stylistic comment-layout rules ask this of every
 comment, so the answer lives here once and accepts any host comment wrapper
 carrying the two fields the check reads.

 @module
 */

/**
 Minimal comment shape the TSDoc block check reads.
 */
export type TsdocCommentShape = {
  /**
   Host comment kind; only `Block` can be a TSDoc block.
   */
  readonly type: string;
  /**
   Comment text without delimiters; TSDoc blocks start with `*`.
   */
  readonly value: string;
};

/**
 Checks whether a block comment is a TSDoc comment (starts with `*`).
 
 @param comment - comment node carrying host kind and body text
 
 @returns true for `/** ... *\/` style comments
 
 @example
 ```ts
 isTsdocBlock(commentNode);
 ```
 */
export function isTsdocBlock(comment: TsdocCommentShape,): boolean {
  return (comment.type === 'Block')
    && comment.value
      .startsWith('*',);
}
