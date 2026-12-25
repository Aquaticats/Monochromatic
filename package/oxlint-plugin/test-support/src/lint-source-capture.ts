/**
 Captures one generated source file through Oxlint's own parser and copies every
 host value the timing harness reads out of the disposable parse buffer.

 Oxlint resets node locations, token text, comments, and scope objects once a
 file's visitors finish, so a timing test that runs a rule again on the same
 texture must work from plain values captured inside that first parse. Parsing
 happens once here, outside the measured rule run, so a growth ratio measures a
 rule reading a fixed tree rather than the parser.

 @module
 */

import type {
  Context,
  CreateRule,
  Node,
  Scope,
  SourceCode,
} from '@oxlint/plugins';
import { RuleTester, } from 'oxlint/plugins-dev';

import { createCapturedSourceCode, } from './captured-source-code.ts';

//region Captured shapes
// Plain values copied out of Oxlint's disposable source buffer while its parse
// is still alive.

/**
 One source line and column pair copied as plain numbers.
 */
export type CapturedLineColumn = {
  readonly line: number;
  readonly column: number;
};

/**
 Span copied as plain numbers, sharing no identity with the host buffer.
 */
export type CapturedLocation = {
  readonly start: CapturedLineColumn;
  readonly end: CapturedLineColumn;
};

/**
 One token or comment copied out of the host's disposable entries.
 */
export type CapturedSyntaxUnit = {
  readonly type: string;
  readonly value: string;
  readonly start: number;
  readonly end: number;
  readonly range: readonly [
    number,
    number,
  ];
  readonly loc: CapturedLocation;
};

/**
 Everything a timing run reads from one parsed file before the host resets it.
 */
export type CapturedLintSourceData = {
  readonly filename: string;
  readonly text: string;
  readonly ast: Node;
  readonly nodes: readonly Node[];
  readonly units: readonly CapturedSyntaxUnit[];
  readonly tokens: readonly CapturedSyntaxUnit[];
  readonly comments: readonly CapturedSyntaxUnit[];
  readonly visitorKeys: Readonly<Record<string, readonly string[]>>;
  readonly lines: readonly string[];
  readonly lineStartIndices: readonly number[];
  readonly scopeByNode: ReadonlyMap<Node, Scope>;
  readonly scopes: readonly Scope[];
  readonly globalScope: Scope | null;
};

/**
 One captured source file with the materialized source-code surface rules read.
 */
export type CapturedLintSource = CapturedLintSourceData & {
  readonly sourceCode: object;
};

//endregion Captured shapes

//region Host copy helpers
// Guarded copies from host objects, never retaining a borrowed getter.

/**
 Narrows an unknown value to a property-readable object record.
 
 @param value - candidate object supplied by the host
 
 @returns whether value is a non-null object
 */
function isRecord(value: unknown,): value is Readonly<Record<string, unknown>> {
  return (value !== null) && ((typeof value) === 'object');
}

/**
 Copies one host location into a fresh plain location.
 
 @param loc - host location with line and column getters
 
 @returns fresh location holding only numbers
 */
function copyLocation(loc: {
  readonly start: {
    readonly line: number;
    readonly column: number;
  };
  readonly end: {
    readonly line: number;
    readonly column: number;
  };
},): CapturedLocation {
  return {
    start: {
      line: loc.start.line,
      column: loc.start.column,
    },
    end: {
      line: loc.end.line,
      column: loc.end.column,
    },
  };
}

/**
 Copies one host token or comment into a fresh plain unit.
 
 @param unit - host token or comment still readable inside the capture visitor
 
 @returns fresh unit holding plain values
 */
function materializeUnit({
  unit,
  cache,
}: {
  readonly unit: SourceCode['tokensAndComments'][number];
  readonly cache: Map<object, CapturedSyntaxUnit>;
},): CapturedSyntaxUnit {
  const cached = cache.get(unit,);
  if (cached !== undefined)
    return cached;
  const copied: CapturedSyntaxUnit = {
    type: String(unit.type,),
    value: String(unit.value,),
    start: unit.start,
    end: unit.end,
    range: [
      unit.range[0],
      unit.range[1],
    ],
    loc: copyLocation(unit.loc,),
  };
  cache.set(
    unit,
    copied,
  );
  return copied;
}

/**
 Collects every AST node reachable through the parser's visitor keys.
 
 @param root - parsed program root
 
 @param visitorKeys - parser child field map
 
 @returns every reachable node, root first
 */
function collectNodes({
  root,
  visitorKeys,
}: {
  readonly root: Node;
  readonly visitorKeys: Readonly<Record<string, readonly string[]>>;
},): readonly Node[] {
  const nodes: Node[] = [];
  const pending: unknown[] = [root,];
  while (pending.length > 0) {
    const current = pending.pop();
    if (!isRecord(current,) || !isParsedNode(current,))
      continue;
    nodes.push(current,);
    const nodeType = current.type;
    if (typeof nodeType !== 'string')
      continue;
    const childKeys = visitorKeys[nodeType]
      ?? [];
    for (let keyIndex = childKeys.length - 1; keyIndex >= 0; keyIndex -= 1) {
      const value = current[childKeys[keyIndex] ?? ''];
      if (Array.isArray(value,)) {
        for (let childIndex = value.length - 1; childIndex >= 0; childIndex -= 1)
          pending.push(value[childIndex],);
        continue;
      }
      if (isRecord(value,))
        pending.push(value,);
    }
  }
  return nodes;
}

/**
 Overwrites one node's disposable location with the captured plain one.
 
 @param node - AST node still inside the capture visitor
 
 @param loc - copied location of that node
 */
function replaceNodeLocation({
  node,
  loc,
}: {
  readonly node: Node;
  readonly loc: CapturedLocation;
},): void {
  Object.defineProperty(
    node,
    'loc',
    {
      value: loc,
      enumerable: true,
      configurable: true,
      writable: true,
    },
  );
}

//endregion Host copy helpers

//region Capture visitor
// The rule Oxlint parses through: its Program visitor copies the whole tree and
// source surface while the host buffer is still readable.

/**
 Syntax-node type guard used on foreign program roots.
 
 @param value - candidate parsed node
 
 @returns whether value carries a range and location
 */
function isParsedNode(value: Record<string, unknown>,): value is Record<string, unknown> & Node {
  return Array.isArray(value.range,)
    && (typeof value.start === 'number')
    && (typeof value.end === 'number')
    && isRecord(value.loc,);
}

/**
 Holds the capture the next synchronous RuleTester run produces.
 */
const captureState: { current: CapturedLintSourceData | null; } = {
  current: null,
};

/**
 Reads the capture holder through a helper, so TypeScript's flow analysis does
 not keep the null assigned before the synchronous parse callback runs.

 @returns capture left by the last parser visitor, or null when none ran
 */
function currentCapture(): CapturedLintSourceData | null {
  return captureState.current;
}

/**
 Capture rule whose Program visitor copies the parse before Oxlint resets it.
 */
const CAPTURE_RULE: CreateRule = {
  create(context: Context,) {
    return {
      Program(): void {
        const sourceCode = context.sourceCode;
        const filename = context.filename;
        const ast: Node = sourceCode.ast;
        const nodes = collectNodes({
          root: ast,
          visitorKeys: sourceCode.visitorKeys,
        },);
        for (const node of nodes) {
          replaceNodeLocation({
            node,
            loc: copyLocation(node.loc,),
          },);
        }
        const materializedByOriginal = new Map<object, CapturedSyntaxUnit>();
        const units = sourceCode.tokensAndComments
          .map(function materialize(unit,) {
            return materializeUnit({
              unit,
              cache: materializedByOriginal,
            },);
          },);
        const comments = sourceCode.getAllComments()
          .map(function materializeComment(comment,) {
            return materializeUnit({
              unit: comment,
              cache: materializedByOriginal,
            },);
          },);
        const commentSet = new Set<CapturedSyntaxUnit>(comments,);
        const tokens = units.filter(function isToken(unit,) {
          return !commentSet.has(unit,);
        },);
        Object.defineProperty(
          ast,
          'tokens',
          {
            value: tokens,
            enumerable: true,
            configurable: true,
            writable: true,
          },
        );
        Object.defineProperty(
          ast,
          'comments',
          {
            value: comments,
            enumerable: true,
            configurable: true,
            writable: true,
          },
        );
        const scopeByNode = new Map<Node, Scope>();
        for (const node of nodes) {
          /* oxlint-disable typescript/no-unsafe-type-assertion -- Oxlint's SourceCode getScope takes its concrete AST node union while the captured node list is the shared span shape */
          const scopedNode = node as unknown as Parameters<SourceCode['getScope']>[0];
          /* oxlint-enable typescript/no-unsafe-type-assertion */
          try {
            scopeByNode.set(
              node,
              sourceCode.getScope(scopedNode,),
            );
          }
          catch {
            // Synthetic or unvisited node shapes have no scope entry; lookup walks parents instead.
          }
        }
        const scopes = [...sourceCode.scopeManager.scopes,];
        captureState.current = {
          filename,
          text: sourceCode.text,
          ast,
          nodes,
          units,
          tokens,
          comments,
          visitorKeys: sourceCode.visitorKeys,
          lines: [...sourceCode.lines,],
          lineStartIndices: [...sourceCode.lineStartIndices,],
          scopeByNode,
          scopes,
          globalScope: scopes[0]
            ?? null,
        };
      },
    };
  },
};

//endregion Capture visitor

//region Public capture
// Synchronous parser entry shared by all plugin timing tests.

/**
 Makes RuleTester execute its describe and it blocks immediately on this thread.
 */
function runSynchronously(): void {
  RuleTester.describe = function describeNow(_name: string, body: () => void,): void {
    body();
  };
  RuleTester.it = function itNow(_name: string, body: () => void,): void {
    body();
  };
}

/**
 Parses one source text through Oxlint's parser and materializes everything a
 rule reads before the host resets its parse buffer.

 The parse cost stays outside every timing this source is later passed to.

 @param params - source text and filename governing plugin scope rules

 @returns captured source with its materialized source-code surface

 @throws Error when the host parser produces no Program capture

 @example
 ```ts
 const source = captureLintSource({ sourceText: 'const value = 1;\n', filename: '/repo/x.ts' });
 ```
 */
export function captureLintSource({
  sourceText,
  filename,
}: {
  readonly sourceText: string;
  readonly filename: string;
},): CapturedLintSource {
  runSynchronously();
  captureState.current = null;
  new RuleTester().run(
    'lint-source-capture',
    CAPTURE_RULE,
    {
      valid: [
        {
          code: sourceText,
          filename,
        },
      ],
      invalid: [],
    },
  );
  const data = currentCapture();
  if (data === null)
    throw new Error(`Oxlint parser captured no Program for ${filename}`,);
  captureState.current = null;
  return {
    ...data,
    sourceCode: createCapturedSourceCode({
      data,
    },),
  };
}

//endregion Public capture
