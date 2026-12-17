/**
 Shared TSDoc visitor factories for oxlint rule implementations.
 
 Provides reusable visitor constructors so each rule file does not duplicate
 node-type enumeration, ignored-file preambles, or comment location arithmetic.
 
 @module
 */

import type { ForeignBorrowed, } from '@monochromatic-dev/ownership-marker-foreign-borrowed/ts';
import type {
  BeforeHook,
  Comment,
  Context,
  ESTree,
  LineColumn,
  Span,
  VisitorWithHooks,
} from '@oxlint/plugins';
import type { ReadonlyDeep, } from 'type-fest';

import {
  parseTsdocForNode,
  shouldIgnoreFile,
  type NO_TSDOC,
  type TsdocParseResult,
} from '../tsdoc-utils.ts';

export {
  getCommentLines,
  stripCommentLineMarker,
} from '../comment-text.ts';

//region Visitor parameter shapes
// One params type per helper below, so every visitor constructor takes the
// single destructured object the coding standards ask for.

/**
 Parameters for {@link shouldSkipIgnoredFile}.
 */
export type IgnoredFileBeforeHookParams = {
  /**
   Oxlint rule context carrying filename.
   */
  readonly context: Context;
};

/**
 Parameters for {@link commentLineReportLoc}.
 */
export type CommentLineReportLocParams = {
  /**
   TSDoc comment whose start line anchors the diagnostic.
   */
  readonly comment: ReadonlyDeep<Comment>;
  /**
   Zero-based line offset from the comment start line.
   */
  readonly lineOffset: number;
  /**
   Report column, defaulting to the start of the line.
   */
  readonly column?: number;
};

//endregion Visitor parameter shapes

//region File exclusion
// Whether the file under lint is one the TSDoc rules are told to leave alone.

/**
 Checks whether current file is excluded from TSDoc validation, delegating
 to {@link shouldIgnoreFile}.
 
 @param params - rule context carrying current filename
 
 @returns whether visitor should skip current file
 
 @example
 ```ts
 if (shouldSkipIgnoredFile({ context })) return false;
 ```
 */
export function shouldSkipIgnoredFile(params: ForeignBorrowed<IgnoredFileBeforeHookParams>,): boolean {
  /**
   Rule context carrying current filename.
   */
  const { context, } = params;
  return shouldIgnoreFile(context.filename,);
}

/**
 Builds the before hook that stops a visitor for files the TSDoc rules ignore.
 
 @param context - rule context carrying current filename
 
 @returns visitor fragment carrying the ignored-file before hook
 
 @example
 ```ts
 const hooks = ignoredFileBeforeHooks(context);
 ```
 */
function ignoredFileBeforeHooks(context: Context,): { readonly before: BeforeHook; } {
  return {
    before(): boolean {
      if (shouldSkipIgnoredFile({ context, }))
        return false;
      return true;
    },
  };
}

//endregion File exclusion

//region Report locations
// Building mutable report locations from a comment's span, whole or anchored to
// one line inside it.

/**
 Builds a fresh report location from a comment's span.
 
 `context.report` needs a mutable `Ranged` / location, but rule handlers
 receive deeply-readonly comments; copying the numeric positions into a
 new object crosses that readonly boundary without an assertion.
 
 @param comment - TSDoc comment whose span locates the diagnostic
 
 @returns location object accepted by `context.report({ loc })`
 
 @example
 ```ts
 context.report({ loc: commentReportLoc(comment), messageId: 'x' });
 ```
 */
export function commentReportLoc(comment: ReadonlyDeep<Comment>,): {
  start: LineColumn;
  end: LineColumn;
} {
  return {
    start: {
      line: comment.loc
        .start
        .line,
      column: comment.loc
        .start
        .column,
    },
    end: {
      line: comment.loc
        .end
        .line,
      column: comment.loc
        .end
        .column,
    },
  };
}

/**
 Builds a report location anchored to one line inside a comment.
 
 @param params - comment, relative line offset, and optional column
 
 @returns location object with a copied mutable start position
 
 @example
 ```ts
 context.report({ loc: commentLineReportLoc({ comment, lineOffset: index }) });
 ```
 */
export function commentLineReportLoc(
  params: CommentLineReportLocParams,
): { start: LineColumn; } {
  /**
   Comment location inputs for the copied report location.
   */
  const {
    comment,
    lineOffset,
    column = 0,
  } = params;
  return {
    start: {
      line: comment.loc
        .start
        .line
        + lineOffset,
      column,
    },
  };
}

//endregion Report locations

//endregion Visitor parameter shapes

//region Rule visitors
// Constructors for the visitors the rules use: raw nodes, nodes with parsed
// TSDoc, and function-like nodes with parsed TSDoc.

/**
 Builds a node check that locates TSDoc for the node and calls the handler only
 when TSDoc is present.
 
 @param context - rule context passed to the TSDoc lookup
 
 @param handler - called with the node and located TSDoc facts
 
 @param locate - TSDoc lookup step returning facts or the absence marker
 
 @returns node check that skips nodes without TSDoc
 
 @example
 ```ts
 const check = createTsdocCheck({ context, handler, locate: findTsdocComment });
 ```
 */
function createTsdocCheck<
  Node extends Span,
  Located extends object,
  >({
    context,
    handler,
    locate,
  }: {
    readonly context: Context;
    readonly handler: (
      node: ForeignBorrowed<Node>,
      located: Located,
    ) => void;
    readonly locate: (
      params: ForeignBorrowed<{
        readonly node: Span;
        readonly context: Context;
      }>,
    ) => Located | typeof NO_TSDOC;
  },): (node: ForeignBorrowed<Node>) => void {
  return function check(node: ForeignBorrowed<Node>,): void {
    /**
     TSDoc facts located for this node, or the absence marker.
     */
    const located = locate({
      node,
      context,
    },);
    if ((typeof located) === 'symbol')
      return;
    handler(
      node,
      located,
    );
  };
}

/**
 TSDoc lookup step returning located facts or the absence marker.
 */
export type TsdocNodeLocator<Located extends object> = (
  params: ForeignBorrowed<{
    readonly node: Span;
    readonly context: Context;
  }>,
) => ReadonlyDeep<Located> | typeof NO_TSDOC;

/**
 Parameters for {@link createTsdocVisitor}.
 */
export type CreateTsdocVisitorParams<Located extends object> = {
  /**
   Oxlint rule context.
   */
  readonly context: Context;
  /**
   TSDoc lookup step, such as comment lookup or full parse.
   */
  readonly parse: TsdocNodeLocator<Located>;
  /**
   Invoked for each node with located TSDoc facts.
   */
  readonly handler: (
    node: ForeignBorrowed<Span>,
    located: ReadonlyDeep<Located>,
  ) => void;
};

/**
 Creates a visitor over every documentable node type that calls the handler
 with TSDoc facts located by the supplied parse step.
 
 @param params - rule context, TSDoc parse step, and handler
 
 @returns visitor with ignored-file preamble and node handlers
 
 @example
 ```ts
 return createTsdocVisitor({ context, parse: findTsdocComment, handler });
 ```
 */
export function createTsdocVisitor<Located extends object>(
  params: ForeignBorrowed<CreateTsdocVisitorParams<Located>>,
): VisitorWithHooks {
  /**
   Rule context, parse step, and handler for documentable nodes.
   */
  const {
    context,
    parse,
    handler,
  } = params;
  /**
   Checks one documentable node and calls the handler when TSDoc is present.
   */
  const check = createTsdocCheck({
    context,
    handler,
    locate: parse,
  },);
  return {
    ...ignoredFileBeforeHooks(context,),
    FunctionDeclaration: check,
    FunctionExpression: check,
    ArrowFunctionExpression: check,
    ClassDeclaration: check,
    MethodDefinition: check,
    TSInterfaceDeclaration: check,
    TSTypeAliasDeclaration: check,
    TSEnumDeclaration: check,
    VariableDeclaration: check,
    PropertyDefinition: check,
    TSEnumMember: check,
    Property(node: ForeignBorrowed<
      | ESTree.AssignmentTargetProperty
        | ESTree.BindingProperty
        | ESTree.ObjectMethodProperty
        | ESTree.ObjectProperty
      >,): void {
      if ((node.kind
        === 'get') || (node.kind
          === 'set'))
        check(node,);
    },
  } as VisitorWithHooks;
}

/**
 Parameters for {@link createFunctionTsdocVisitor}.
 */
export type CreateFunctionTsdocVisitorParams = {
  /**
   Oxlint rule context.
   */
  readonly context: Context;
  /**
   Whether arrow functions should be visited.
   */
  readonly includeArrowFunctions?: boolean;
  /**
   Whether bodyless TypeScript signature declarations should be visited.
   */
  readonly includeTypeSignatures?: boolean;
  /**
   Invoked with node and parsed TSDoc for each function-like node.
   */
  readonly handler: (
    node: ForeignBorrowed<Span>,
    result: ReadonlyDeep<TsdocParseResult>,
  ) => void;
};

/**
 Creates a visitor for function-like nodes that have TSDoc comments, parsed
 via {@link parseTsdocForNode}.
 
 Covers runtime callables by default.
 Callers may include bodyless TypeScript signatures explicitly or exclude
 arrow functions.
 
 @param params - rule context, arrow-function toggle, and parsed-comment handler
 
 @returns visitor with hooks
 
 @example
 ```ts
 return createFunctionTsdocVisitor({ context, handler });
 ```
 */
export function createFunctionTsdocVisitor(
  params: ForeignBorrowed<CreateFunctionTsdocVisitorParams>,
): VisitorWithHooks {
  /**
   Rule context, arrow toggle, and handler for parsed function TSDoc comments.
   */
  const {
    context,
    includeArrowFunctions = true,
    includeTypeSignatures = false,
    handler,
  } = params;
  /**
   Checks a function-like node for TSDoc and invokes the handler with parsed facts.
   */
  const check = createTsdocCheck({
    context,
    handler,
    locate: parseTsdocForNode,
  },);
  /**
   Visitor object whose properties satisfy the host's index-signature type.
   */
  const visitor = {
    ...ignoredFileBeforeHooks(context,),
    FunctionDeclaration: check,
    FunctionExpression: check,
    ...includeArrowFunctions
      ? { ArrowFunctionExpression: check, }
      : {},
    MethodDefinition: check,
    ...includeTypeSignatures
      ? {
        TSAbstractMethodDefinition: check,
        TSDeclareFunction: check,
        TSMethodSignature: check,
        TSCallSignatureDeclaration: check,
        TSConstructSignatureDeclaration: check,
      }
      : {},
  } as VisitorWithHooks;
  return visitor;
}

//endregion Rule visitors
