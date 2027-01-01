/**
 Parses and wraps the conditions an import carries around the rules it inlines.

 @module
 */

//region Import conditions

/**
 One at-rule wrapping the rules an `\@import` pulls in, so a conditioned
 import inlines under the condition the author wrote.
 */
type ConditionWrapper = {
  /**
   Wrapper at-rule name: `layer`, `supports`, or `media`.
   */
  readonly name: string;
  /**
   Wrapper prelude; empty for the anonymous `layer` form.
   */
  readonly params: string;
};

/**
 Sentinel returned by {@link readParenthesizedGroup} when the text does not
 start with a balanced group. A unique Symbol encodes genuine absence
 without a banned nullish union; identity comparison narrows the result back
 to the group.
 */
const NO_PARENTHESIZED_GROUP = Symbol('import condition text opens no balanced parenthesized group',);

/**
 Sentinel returned by {@link readLayerCondition} when no layer condition
 leads the text.
 */
const NO_LAYER_CONDITION = Symbol('layer keyword absent from the import prelude trailing text',);

/**
 Sentinel returned by {@link readSupportsCondition} when no supports
 condition leads the text.
 */
const NO_SUPPORTS_CONDITION = Symbol('supports keyword absent from the import prelude trailing text',);

/**
 Reads a balanced parenthesized group from the start of a text.
 
 @param text - Text starting with `(`.
 
 @returns Group contents without its parentheses plus the text after the
 group, or {@link NO_PARENTHESIZED_GROUP} when no balanced group starts the
 text.
 */
function readParenthesizedGroup(text: string,): {
  readonly content: string;
  readonly rest: string;
} | typeof NO_PARENTHESIZED_GROUP {
  for (let depth = 0, index = 0; index < text.length; index += 1) {
    /**
     Character the depth scan reads.
     */
    const character = text.charAt(index,);
    if (character === '(')
      depth += 1;
    else if (character === ')') {
      depth -= 1;
      // Depth returns to zero: the group that opened at the start closes here.
      if (depth === 0) {
        return {
          content: text.slice(
            1,
            index,
          ),
          rest: text.slice(index + 1,),
        };
      }
    }
  }
  return NO_PARENTHESIZED_GROUP;
}

/**
 Whether text starts with a whole keyword rather than a longer identifier.
 
 @param text - Text to inspect.
 
 @param keyword - Keyword to look for.
 
 @returns Whether the keyword stands alone at the start of the text.
 */
function startsWithWholeKeyword({
  text,
  keyword,
}: {
  readonly text: string;
  readonly keyword: string;
},): boolean {
  if (!text.startsWith(keyword,))
    return false;

  /**
   Character directly after the keyword, empty at the end of the text.
   */
  const nextCharacter = text.charAt(keyword.length,);
  return (nextCharacter === '')
    || (nextCharacter === '(')
    || (nextCharacter.trim() === '');
}

/**
 Reads a leading `layer` or `layer(<name>)` import condition.
 
 @param text - Trailing import condition text.
 
 @returns Layer name (empty for the anonymous form) plus the condition text
 after it, or {@link NO_LAYER_CONDITION} when no layer condition leads the
 text.
 */
function readLayerCondition(text: string,): {
  readonly name: string;
  readonly rest: string;
} | typeof NO_LAYER_CONDITION {
  if (!startsWithWholeKeyword({
    text,
    keyword: 'layer',
  },))
    return NO_LAYER_CONDITION;

  /**
   Text after the keyword, before any space between them.
   */
  const afterKeyword = text.slice('layer'.length,);
  if (!afterKeyword.startsWith('(',)) {
    return {
      name: '',
      rest: afterKeyword.trim(),
    };
  }

  /**
   Layer name and the condition text after its group.
   */
  const group = readParenthesizedGroup(afterKeyword,);
  if (group === NO_PARENTHESIZED_GROUP)
    return NO_LAYER_CONDITION;

  /**
   Layer name inside the parentheses, trimmed of the space around it.
   */
  const name = group.content
    .trim();
  /**
   Condition text after the layer group.
   */
  const rest = group.rest
    .trim();
  return {
    name,
    rest,
  };
}

/**
 Reads a leading `supports(<condition>)` import condition.
 
 @param text - Trailing import condition text.
 
 @returns `@supports` prelude plus the condition text after it, or
 {@link NO_SUPPORTS_CONDITION} when no supports condition leads the text.
 */
function readSupportsCondition(text: string,): {
  readonly params: string;
  readonly rest: string;
} | typeof NO_SUPPORTS_CONDITION {
  if (!startsWithWholeKeyword({
    text,
    keyword: 'supports',
  },))
    return NO_SUPPORTS_CONDITION;

  /**
   Parenthesized supports condition and the text after it.
   */
  const group = readParenthesizedGroup(text.slice('supports'.length,),);
  if (group === NO_PARENTHESIZED_GROUP)
    return NO_SUPPORTS_CONDITION;

  /**
   Supports condition text inside the parentheses.
   */
  const condition = group.content
    .trim();
  /**
   Supports condition wrapped back in the parentheses the wrapper emits.
   */
  const params = `(${condition})`;
  /**
   Condition text after the supports group.
   */
  const rest = group.rest
    .trim();
  return {
    params,
    rest,
  };
}

/**
 Splits trailing import conditions into the at-rules that must wrap the
 inlined rules, in the order CSS reads them: `layer`, then `supports`, then a
 media query list.
 
 @param conditionText - Trailing import condition text.
 
 @returns Wrapper at-rules outermost first; empty for an unconditional import.

 @example
 ```ts
 conditionWrappers('layer(base) print');
 ```
 */
export function conditionWrappers(conditionText: string,): ConditionWrapper[] {
  if (conditionText === '')
    return [];

  /**
   Layer condition leading the text, when one does.
   */
  const layer = readLayerCondition(conditionText,);
  if (layer !== NO_LAYER_CONDITION) {
    return [
      {
        name: 'layer',
        params: layer.name,
      },
      ...conditionWrappers(layer.rest,),
    ];
  }

  /**
   Supports condition leading the text, when one does.
   */
  const supports = readSupportsCondition(conditionText,);
  if (supports !== NO_SUPPORTS_CONDITION) {
    return [
      {
        name: 'supports',
        params: supports.params,
      },
      ...conditionWrappers(supports.rest,),
    ];
  }

  return [
    {
      name: 'media',
      params: conditionText,
    },
  ];
}

/**
 Renders one wrapper at-rule around a body of CSS text.
 
 @param wrapper - Wrapper at-rule to emit.
 
 @param body - CSS text the wrapper encloses.
 
 @returns At-rule text with the body inside its block.
 */
function wrapperText({
  wrapper,
  body,
}: {
  readonly wrapper: ConditionWrapper;
  readonly body: string;
},): string {
  /**
   Space-separated prelude, empty for the anonymous layer form.
   */
  const prelude = wrapper.params === '' ? '' : ` ${wrapper.params}`;
  /**
   Imported rules without the blank space their file ended with, so the
   wrapper closes on the line after its last rule.
   */
  const enclosedBody = body.trim();
  if (enclosedBody === '')
    return `@${wrapper.name}${prelude} {}`;
  return `@${wrapper.name}${prelude} {\n${enclosedBody}\n}`;
}

/**
 Wraps inlined CSS text in the at-rules the import conditions name.
 
 @param css - Inlined CSS text.
 
 @param wrappers - Wrapper at-rules outermost first.
 
 @returns CSS text enclosed by every wrapper, innermost condition deepest.

 @example
 ```ts
 wrapInConditions({ css: '.a {}', wrappers: conditionWrappers('print') });
 ```
 */
export function wrapInConditions({
  css,
  wrappers,
}: {
  readonly css: string;
  readonly wrappers: readonly ConditionWrapper[];
},): string {
  return wrappers.reduceRight(
    function wrapOne(
      innerCss,
      wrapper,
    ) {
      return wrapperText({
        wrapper,
        body: innerCss,
      },);
    },
    css,
  );
}

//endregion Import conditions
