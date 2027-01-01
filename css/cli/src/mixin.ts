/**
 Mixin engine: collects `\@mixin` definitions, expands nested `\@apply`
 references between definitions, and splices bodies into documents.
 
 Internal to the package; consumers use `buildCss` or `expandCssMixins`.
 One walk ({@link expandNodes}) serves both nested-definition expansion and
 document expansion, so reference resolution differs but splicing never does.
 Chains of definitions are followed on work lists, never on the call stack.
 */
import {
  type CssNode,
  type CssStylesheet,
  isCssAtRule,
  transformStylesheet,
} from '@monochromatic-dev/css-core-edit/ts';
import {
  atRuleParam,
  type ExpandedBody,
  expandNodes,
  listApplyReferences,
  textOfExpandedBody,
} from './apply-expansion-without-recursion.ts';
import {
  CircularCssMixinError,
  UnknownCssMixinError,
} from './errors.ts';

//region Registry types

/**
 Mixin definitions by name, as written. Bodies are immutable css-edit nodes.
 */
export type CssMixinRegistry = ReadonlyMap<string, readonly CssNode[]>;

/**
 Every definition by name with its references expanded.
 */
export type ExpandedMixinRegistry = ReadonlyMap<string, ExpandedBody>;

/**
 One definition on the path being expanded.
 */
type Step = {
  /**
   Definition name.
   */
  readonly name: string;
  /**
   Its body as written.
   */
  readonly body: readonly CssNode[];
  /**
   Names its body applies, in the order they have to resolve.
   */
  readonly references: readonly string[];
  /**
   Position of the next reference to resolve.
   */
  next: number;
};

//endregion Registry types

//region Helpers

/**
 Whether a node list has any non-trivia content; a mixin body of pure
 whitespace counts as missing.
 
 @param nodes - Candidate body nodes.
 
 @returns Whether structural content exists.
 */
function hasStructuralContent(nodes: readonly CssNode[],): boolean {
  return nodes.some(function isStructural(node,) {
    return node.kind !== 'trivia';
  },);
}

/**
 Refuses an `\@apply` that names nothing.
 
 @param mixinName - Name an `\@apply` asked for.
 
 @throws When the name is empty.
 */
function requireMixinName(mixinName: string,): void {
  if (!mixinName)
    throw new Error('Mixin name is required: @apply --name;',);
}

/**
 Looks up a definition by name.
 
 @param definitions - Registry to look in.
 
 @param mixinName - Referenced name.
 
 @param message - Failure description when the name is not registered.
 
 @returns Registered definition.
 
 @throws UnknownCssMixinError when the name is not registered.
 */
function definitionNamed<const Definition,>({
  definitions,
  mixinName,
  message,
}: {
  readonly definitions: ReadonlyMap<string, Definition>;
  readonly mixinName: string;
  readonly message: string;
},): Definition {
  /**
   Entry for this name.
   */
  const definition = definitions.get(mixinName,);
  if (definition === undefined)
    throw new UnknownCssMixinError({
      message,
      mixinName,
    },);
  return definition;
}

//endregion Helpers

//region Collection

/**
 Collects `\@mixin` definitions out of a stylesheet: definitions land in the
 returned registry and disappear from the returned tree (leading blank space
 pruned, comments kept).
 
 @param root - Parsed stylesheet to strip.
 
 @returns Stylesheet without definitions plus the collected registry.
 
 @throws When a `\@mixin` has no name or no body (definitions require content).
 
 @example
 ```ts
 const { root, mixins, } = collectMixins({ root: parsed.root, },);
 mixins.has('--card',); // => true
 ```
 */
export function collectMixins({
  root,
}: {
  readonly root: CssStylesheet;
},): {
  readonly root: CssStylesheet;
  readonly mixins: CssMixinRegistry;
} {
  /**
   Definitions found during the strip pass.
   */
  const collected = new Map<string, readonly CssNode[]>();

  /**
   Stylesheet with every definition removed.
   */
  const stripped = transformStylesheet({
    root,
    visit: function collectMixinNode(node,) {
      if ((!isCssAtRule(node,)) || (node.name !== 'mixin'))
        return node;

      /**
       Mixin identifier from the definition prelude.
       */
      const mixinName = atRuleParam(node,);
      if (!mixinName)
        throw new Error('@mixin requires a name: @mixin --name { ... }',);

      if ((node.block === undefined)
        || (!hasStructuralContent(node.block
          .children,)))
        throw new Error('mixin definition must include body',);

      collected.set(
        mixinName,
        node.block
          .children,
      );
      return [];
    },
    pruneTriviaBeforeRemoved: true,
  },);

  return {
    root: stripped,
    mixins: collected,
  };
}

//endregion Collection

//region Expansion

/**
 Expands nested `\@apply` references inside every mixin body, returning a
 registry whose entries contain no `\@apply` at-rules.
 
 Definition chains are followed with an explicit path, so their length is not
 limited by the call stack. Each mixin expands exactly once, and a cycle
 surfaces as the exact reference chain. Every definition is checked, used or
 not.
 
 @param mixins - Raw registry from {@link collectMixins}.
 
 @returns Registry with fully expanded bodies.
 
 @throws UnknownCssMixinError when a nested `\@apply` references an
 unregistered mixin.
 
 @throws CircularCssMixinError when definitions reference each other in a
 cycle.
 
 @throws When an `\@apply` carries no mixin name.
 
 @example
 ```ts
 const expanded = expandMixinRegistry({ mixins, },);
 ```
 */
export function expandMixinRegistry({
  mixins,
}: {
  readonly mixins: CssMixinRegistry;
},): ExpandedMixinRegistry {
  /**
   Fully expanded bodies, filled as their references finish.
   */
  const expanded = new Map<string, ExpandedBody>();
  /**
   Definitions being expanded, the one that applies the next first.
   */
  const path: Step[] = [];
  /**
   Names on `path`, so that finding a cycle does not search the whole path.
   */
  const onPath = new Set<string>();

  /**
   Puts a definition on the path.
   
   @param name - Definition to expand next.
   
   @param body - Its body as written.
   */
  function enter({
    name,
    body,
  }: {
    readonly name: string;
    readonly body: readonly CssNode[];
  },): void {
    path.push({
      name,
      body,
      references: listApplyReferences(body,),
      next: 0,
    },);
    onPath.add(name,);
  }

  for (const [rootName, rootBody,] of mixins) {
    if (!expanded.has(rootName,))
      enter({
        name: rootName,
        body: rootBody,
      },);

    for (let step = path.at(-1,); step !== undefined; step = path.at(-1,)) {
      /**
       Next name this definition applies, absent once all are expanded.
       */
      const referenced = step.references[step.next];
      step.next += 1;
      if (referenced === undefined) {
        path.pop();
        onPath.delete(step.name,);
        expanded.set(
          step.name,
          expandNodes({
            nodes: step.body,
            resolve: function resolveExpanded(mixinName,) {
              return definitionNamed({
                definitions: expanded,
                mixinName,
                message: `Unknown mixin referenced in nested @apply: ${mixinName}`,
              },);
            },
          },),
        );
        continue;
      }
      requireMixinName(referenced,);
      if (expanded.has(referenced,))
        continue;
      if (onPath.has(referenced,))
        throw new CircularCssMixinError({
          trail: [
            ...path.map(function nameOf({ name, },) {
              return name;
            },),
            referenced,
          ],
        },);
      enter({
        name: referenced,
        body: definitionNamed({
          definitions: mixins,
          mixinName: referenced,
          message: `Unknown mixin referenced in nested @apply: ${referenced}`,
        },),
      },);
    }
  }

  return expanded;
}

/**
 Replaces every `\@apply` in a document with the referenced mixin body and
 writes the result out.
 
 @param root - Stylesheet containing `\@apply` references.
 
 @param mixins - Registry from {@link expandMixinRegistry}.
 
 @returns Sheet text with references replaced.
 
 @throws When an `\@apply` carries no mixin name.
 
 @throws UnknownCssMixinError when a reference is not in the registry.
 
 @example
 ```ts
 const css = expandApplyRules({ root, mixins: expanded, },);
 ```
 */
export function expandApplyRules({
  root,
  mixins,
}: {
  readonly root: CssStylesheet;
  readonly mixins: ExpandedMixinRegistry;
},): string {
  /**
   Looks a referenced name up in the registry.
   
   @param mixinName - Referenced name.
   
   @returns That definition's expansion.
   
   @throws UnknownCssMixinError when the name is not registered.
   */
  function resolveFromRegistry(mixinName: string,): ExpandedBody {
    return definitionNamed({
      definitions: mixins,
      mixinName,
      message: `Unknown mixin: ${mixinName}`,
    },);
  }

  // Every reference is checked before any is replaced, including one inside
  // the block of an `@apply`, which the replacement then drops.
  for (const mixinName of listApplyReferences(root.children,)) {
    requireMixinName(mixinName,);
    resolveFromRegistry(mixinName,);
  }

  return textOfExpandedBody(expandNodes({
    nodes: root.children,
    resolve: resolveFromRegistry,
  },),);
}

//endregion Expansion
