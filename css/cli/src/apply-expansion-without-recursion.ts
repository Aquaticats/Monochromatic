/**
 Walks over css-edit nodes that replace `\@apply` with mixin bodies, kept on
 work lists of their own rather than the call stack.
 
 Mixin chains and the nesting they expand to have no bound: definition number
 n can apply number n + 1, inside a rule, for as long as the sheet goes on.
 Every walk here takes one step per node or per part, so it costs in
 proportion to what it reads plus what it writes, at any depth.
 
 Internal to the package.
 */
import {
  type CssAtRule,
  type CssNode,
  isCssAtRule,
  rawTextOfTokens,
} from '@monochromatic-dev/css-core-edit/ts';

//region Types

/**
 Expansion of a node list: its text, or text and other expansions in order.
 
 A definition's expansion is shared by reference wherever it is applied, so a
 chain of definitions takes room in proportion to the chain, not to its
 square. A list never holds a single part: {@link expandNodes} returns that
 part itself, so walking a list costs no more than the text it yields.
 */
export type ExpandedBody = string | readonly ExpandedBody[];

/**
 One node list being walked.
 */
type Frame = {
  /**
   Nodes of the list.
   */
  readonly nodes: readonly CssNode[];
  /**
   Position of the next node to take.
   */
  next: number;
};

//endregion Types

//region Helpers

/**
 Trimmed prelude text of an at-rule, used as the mixin identifier for both
 `\@mixin` definitions and `\@apply` references.
 
 @param node - At-rule carrying the identifier.
 
 @returns Trimmed prelude text; empty when the at-rule has no prelude.
 
 @example
 ```ts
 atRuleParam(applyNode); // => '--card'
 ```
 */
export function atRuleParam(node: CssAtRule,): string {
  return rawTextOfTokens({ tokens: node.preludeTokens, },)
    .trim();
}

//endregion Helpers

//region References

/**
 Lists the names the `\@apply` rules in a node list ask for, in the order they
 have to resolve: what an at-rule holds in its block comes before the at-rule
 itself, and siblings come in source order.
 
 @param nodes - Nodes to search, blocks included.
 
 @returns Referenced names; an empty name stands for an `\@apply` without one.
 
 @example
 ```ts
 listApplyReferences(root.children); // => ['--flex', '--card']
 ```
 */
export function listApplyReferences(nodes: readonly CssNode[],): readonly string[] {
  /**
   Names found so far.
   */
  const names: string[] = [];
  /**
   Lists still being walked, innermost last. `afterBlock` is the name an
   `\@apply` with a block records once its block has been walked.
   */
  const frames: (Frame & { readonly afterBlock?: string; })[] = [{
    nodes,
    next: 0,
  },];

  for (let frame = frames.at(-1,); frame !== undefined; frame = frames.at(-1,)) {
    /**
     Node at this list's cursor, absent once the list is done.
     */
    const node = frame.nodes[frame.next];
    frame.next += 1;
    if (node === undefined) {
      frames.pop();
      if (frame.afterBlock !== undefined)
        names.push(frame.afterBlock,);
      continue;
    }
    if ((node.kind !== 'rule') && (node.kind !== 'atRule'))
      continue;
    /**
     Name this node asks for, when it is an `\@apply`.
     */
    const applied = isCssAtRule(node,) && (node.name === 'apply') ? atRuleParam(node,) : undefined;
    if (node.block !== undefined) {
      frames.push({
        nodes: node.block
          .children,
        next: 0,
        ...(applied === undefined ? {} : { afterBlock: applied, }),
      },);
    }
    else if (applied !== undefined)
      names.push(applied,);
  }

  return names;
}

//endregion References

//region Expansion

/**
 Expands a node list: its own text stays byte for byte, and every `\@apply`,
 with any block it carries, gives way to what `resolve` returns for its name.
 
 @param nodes - Nodes to expand, blocks included.
 
 @param resolve - Maps a referenced name to that definition's expansion.
 
 @returns Expansion of the whole list.
 
 @example
 ```ts
 const body = expandNodes({ nodes: root.children, resolve: (name,) => registry.get(name,) ?? '' },);
 ```
 */
export function expandNodes({
  nodes,
  resolve,
}: {
  readonly nodes: readonly CssNode[];
  readonly resolve: (name: string,) => ExpandedBody;
},): ExpandedBody {
  /**
   Parts of the expansion, text and references in order.
   */
  const parts: ExpandedBody[] = [];
  /**
   Text read since the last reference, joined into one part at the next one.
   */
  const text: string[] = [];
  /**
   Lists still being walked, innermost last, each with the text that closes it.
   */
  const frames: (Frame & { readonly close: string; })[] = [{
    nodes,
    next: 0,
    close: '',
  },];

  /**
   Moves the text read so far into the parts.
   */
  function endText(): void {
    /**
     Joined text, empty when nothing was read.
     */
    const joined = text.join('',);
    if (joined !== '')
      parts.push(joined,);
    text.length = 0;
  }

  for (let frame = frames.at(-1,); frame !== undefined; frame = frames.at(-1,)) {
    /**
     Node at this list's cursor, absent once the list is done.
     */
    const node = frame.nodes[frame.next];
    frame.next += 1;
    if (node === undefined) {
      frames.pop();
      text.push(frame.close,);
      continue;
    }
    if ((node.kind === 'trivia') || (node.kind === 'declaration')) {
      text.push(rawTextOfTokens({ tokens: node.tokens, },),);
      continue;
    }
    if (isCssAtRule(node,) && (node.name === 'apply')) {
      endText();
      /**
       Name this `\@apply` asks for.
       */
      const mixinName = atRuleParam(node,);
      parts.push(resolve(mixinName,),);
      continue;
    }
    if (node.kind === 'atRule') {
      /**
       At-keyword representation, byte-exact including the `@`.
       */
      const [, atRaw,] = node.atToken;
      text.push(atRaw,);
    }
    text.push(rawTextOfTokens({ tokens: node.preludeTokens, },),);
    if (node.block === undefined) {
      /**
       Statement terminator, absent when the source wrote none.
       */
      const semicolon = node.kind === 'atRule' ? node.semicolonToken : undefined;
      if (semicolon !== undefined)
        text.push(semicolon[1],);
      continue;
    }
    /**
     Braces of the block.
     */
    const {
      openToken,
      closeToken,
      children,
    } = node.block;
    text.push(openToken[1],);
    frames.push({
      nodes: children,
      next: 0,
      close: closeToken[1],
    },);
  }
  endText();

  /**
   The only part, when there is just one.
   */
  const [first,] = parts;
  if (first === undefined)
    return '';
  return parts.length === 1 ? first : parts;
}

/**
 Writes an expansion out as text.
 
 @param body - Expansion to write.
 
 @returns Its text.
 
 @example
 ```ts
 textOfExpandedBody(['.a {', body, '}',],); // => '.a {…}'
 ```
 */
export function textOfExpandedBody(body: ExpandedBody,): string {
  /**
   Text in order.
   */
  const out: string[] = [];
  /**
   Parts still to write, the next one last.
   */
  const pending: ExpandedBody[] = [body,];

  for (let part = pending.pop(); part !== undefined; part = pending.pop()) {
    if ((typeof part) === 'string') {
      out.push(part,);
      continue;
    }
    // One part at a time: a spread call would be limited by the call stack.
    for (const inner of part.toReversed())
      pending.push(inner,);
  }

  return out.join('',);
}

//endregion Expansion
