/**
 Message content text extraction shared by agent harness integrations.
 
 @module
 */

//region Types

/**
 Minimal text block shape accepted from unknown message content.
 */
type TextBlockLike = {
  /**
   Content block discriminator.
   */
  readonly type: 'text';
  /**
   Text emitted by the block.
   */
  readonly text: string;
};

//endregion Types

//region Type guards

/**
 Detects well-shaped text content blocks in unknown message content.
 
 @param value - content block candidate
 
 @returns whether value is a text block carrying string text
 
 @example
 ```ts
 isTextBlock({ type: 'text', text: 'done' }); // true
 ```
 */
function isTextBlock(value: unknown,): value is TextBlockLike {
  if ((value === null) || ((typeof value) !== 'object'))
    return false;
  return ('type' in value)
    && (value.type === 'text')
    && ('text' in value)
    && ((typeof value.text) === 'string');
}

//endregion Type guards

//region Extraction

/**
 Extracts joined text from message content under the caller's empty-block policy.
 
 String content is returned unchanged. For block arrays, only well-shaped
 `type: 'text'` blocks with string `text` contribute; all other or ill-shaped
 blocks are omitted. Kept blocks are joined in source order with `separator`.
 
 @param content - message content string or block array
 
 @param emptyText - `'keep'` keeps empty text blocks as blank lines; `'skip'` drops them
 
 @param separator - string placed between kept blocks, newline by default
 
 @returns joined block text, or the original string content
 
 @example
 ```ts
 messageContentText({
   content: [{ type: 'text', text: 'first' }, { type: 'text', text: 'second' }],
   emptyText: 'keep',
 }); // 'first\nsecond'
 ```
 */
function messageContentText(
  {
    content,
    emptyText,
    separator = '\n',
  }: {
    readonly content: string | readonly unknown[];
    readonly emptyText: 'keep' | 'skip';
    readonly separator?: string;
  },
): string {
  if ((typeof content) === 'string')
    return content;

  /**
   Text pieces kept for the single final join, in source order.
   */
  const parts: string[] = [];
  for (const block of content) {
    if (!isTextBlock(block,))
      continue;
    if ((emptyText === 'skip') && (block.text === ''))
      continue;
    parts.push(block.text,);
  }

  return parts.join(separator,);
}

//endregion Extraction

export { messageContentText, };
