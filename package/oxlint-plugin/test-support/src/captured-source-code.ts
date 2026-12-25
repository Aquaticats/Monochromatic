/**
 Materialized source-code surface over one captured parse.

 Every lookup reads the copied units, comments, and locations captured from
 Oxlint's disposable buffer, keeping the same token and comment identity rules
 a rule sees during a normal lint pass. Traversal helpers stay iterative and
 binary-search the source-ordered tables, so this harness adds no growth of its
 own to the rule time it is asked to measure.

 @module
 */

import type {
  Node,
  Scope,
} from '@oxlint/plugins';

import type {
  CapturedLintSourceData,
  CapturedSyntaxUnit,
} from './lint-source-capture.ts';

//region Input guards
// Safe readers over rules' loosely typed token-lookup arguments.

/**
 Narrows an unknown value to a property-readable object record.

 @param value - candidate option or host value

 @returns whether value is a non-null object
 */
function isRecord(value: unknown,): value is Readonly<Record<string, unknown>> {
  return (value !== null) && ((typeof value) === 'object');
}

/**
 Narrows an unknown value to an object carrying span fields.

 @param value - candidate node or token

 @returns whether value exposes a numeric range, offsets, and location
 */
function isSpanLike(value: unknown,): value is Node {
  if (!isRecord(value,))
    return false;
  const range = value.range;
  return Array.isArray(range,)
    && (range.length >= 2)
    && (typeof range[0] === 'number')
    && (typeof range[1] === 'number')
    && (typeof value.start === 'number')
    && (typeof value.end === 'number')
    && isRecord(value.loc,);
}

/**
 Reads a source range from a node or token, refusing values without one.

 @param value - node or token whose range is wanted

 @returns the numeric start and end offsets

 @throws Error when value carries no numeric range
 */
function rangeOf(value: unknown,): readonly [
  number,
  number,
] {
  if (!isSpanLike(value,))
    throw new Error('captured source lookup needs a node or token carrying a range',);
  return [
    value.range[0],
    value.range[1],
  ];
}

/**
 Reads token-lookup skip and filter options from either a number, a function,
 or the options object form.

 @param skipOptions - skip count, filter function, or options object

 @returns normalized skip, filter, and include-comments settings
 */
function skipOptionsOf(skipOptions: unknown,): {
  readonly skip: number;
  readonly filter: ((unit: CapturedSyntaxUnit,) => boolean) | null;
  readonly includeComments: boolean;
} {
  if ((typeof skipOptions) === 'number') {
    return {
      skip: skipOptions,
      filter: null,
      includeComments: false,
    };
  }
  if ((typeof skipOptions) === 'function') {
    return {
      skip: 0,
      filter: function filterByFunction(unit,) {
        return Reflect.apply(
          skipOptions,
          undefined,
          [unit,],
        ) === true;
      },
      includeComments: false,
    };
  }
  if (!isRecord(skipOptions,)) {
    return {
      skip: 0,
      filter: null,
      includeComments: false,
    };
  }
  const filterValue = skipOptions.filter;
  return {
    skip: (typeof skipOptions.skip) === 'number' ? skipOptions.skip : 0,
    filter: (typeof filterValue) === 'function'
      ? function filterByRecord(unit,) {
        return Reflect.apply(
          filterValue,
          undefined,
          [unit,],
        ) === true;
      }
      : null,
    includeComments: skipOptions.includeComments === true,
  };
}

//endregion Input guards

//region Ordered lookups
// Binary searches over source-ordered units and comments, so harness lookup
// cost stays logarithmic in source size.

/**
 Finds the first entry whose start offset is at or after the given offset.

 @param entries - entries ordered by start offset

 @param offset - source offset to seek

 @returns index of the first entry at or after offset
 */
function lowerBound({
  entries,
  offset,
}: {
  readonly entries: readonly CapturedSyntaxUnit[];
  readonly offset: number;
},): number {
  let low = 0;
  let high = entries.length;
  while (low < high) {
    const middle = (low + high) >> 1;
    const entry = entries[middle];
    const start = entry === undefined ? Number.POSITIVE_INFINITY : entry.start;
    if (start < offset)
      low = middle + 1;
    else
      high = middle;
  }
  return low;
}

/**
 Finds the line containing one source offset.

 @param lineStartIndices - ascending line start offsets

 @param offset - source offset to seek

 @returns zero-based line index
 */
function lineIndexAt({
  lineStartIndices,
  offset,
}: {
  readonly lineStartIndices: readonly number[];
  readonly offset: number;
},): number {
  let low = 0;
  let high = lineStartIndices.length - 1;
  while (low < high) {
    const middle = Math.ceil((low + high) / 2);
    const lineStart = lineStartIndices[middle] ?? Number.POSITIVE_INFINITY;
    if (lineStart <= offset)
      low = middle;
    else
      high = middle - 1;
  }
  return low;
}

//endregion Ordered lookups

//region Materialized source code
// Builds the source-code object rules receive, reading only plain captured data.

/**
 Builds the materialized source-code surface for one captured parse.

 @param params - captured parse data

 @returns source-code object with the token, comment, location, and scope surface
 */
export function createCapturedSourceCode({
  data,
}: {
  readonly data: CapturedLintSourceData;
},): object {
  const commentSet = new Set<CapturedSyntaxUnit>(data.comments,);

  /**
   Returns the ordered table a token lookup walks.

   @param includeComments - whether comments join the token stream

   @returns comments-and-tokens table or tokens alone
   */
  function tableOf(includeComments: boolean,): readonly CapturedSyntaxUnit[] {
    return includeComments ? data.units : data.tokens;
  }

  /**
   Returns the first token matching a lookup's skip and filter settings.

   @param options - visitor-supplied options

   @param fromStart - index to begin scanning

   @param limit - exclusive index to stop before

   @param includeComments - whether comments are candidates

   @param skip - matching tokens to skip before returning one

   @param filter - optional candidate predicate

   @returns matching unit or null
   */
  function firstMatching({
    options,
    fromStart,
    limit,
    direction,
  }: {
    readonly options: ReturnType<typeof skipOptionsOf>;
    readonly fromStart: number;
    readonly limit: number;
    readonly direction: 1 | -1;
  },): CapturedSyntaxUnit | null {
    const entries = tableOf(options.includeComments,);
    let remaining = options.skip;
    for (
      let index = fromStart;
      index >= 0 && index < entries.length && (
        direction === 1 ? index < limit : index >= limit
      );
      index += direction
    ) {
      const entry = entries[index];
      if (entry === undefined)
        continue;
      if (options.filter !== null && !options.filter(entry,))
        continue;
      if (remaining === 0)
        return entry;
      remaining -= 1;
    }
    return null;
  }

  /**
   Returns all tokens or comments inside a range, filtered by options.

   @param range - half-open source range

   @param options - lookup options

   @returns units inside the range
   */
  function entriesInside({
    range,
    options,
  }: {
    readonly range: readonly [
      number,
      number,
    ];
    readonly options: ReturnType<typeof skipOptionsOf>;
  },): readonly CapturedSyntaxUnit[] {
    const entries = tableOf(options.includeComments,);
    const start = lowerBound({
      entries,
      offset: range[0],
    },);
    const end = lowerBound({
      entries,
      offset: range[1],
    },);
    const inside = entries.slice(
      start,
      end,
    );
    if (options.filter === null)
      return inside;
    return inside.filter(options.filter,);
  }

  /**
   Reads an AST node's scope, walking parent links when the node had no direct
   captured scope entry.

   @param node - AST node whose lexical scope is wanted

   @returns scope for the node

   @throws Error when no scope entry exists above the node
   */
  function scopeOf(node: unknown,): Scope {
    if (!isSpanLike(node,))
      throw new Error('captured source scope lookup needs a node carrying a range',);
    let current: unknown = node;
    while (current !== null && current !== undefined) {
      if (isSpanLike(current,)) {
        const scope = data.scopeByNode.get(current,);
        if (scope !== undefined)
          return scope;
      }
      current = isRecord(current,) ? current.parent : null;
    }
    if (data.globalScope !== null)
      return data.globalScope;
    throw new Error('captured source has no scope entry for the requested node',);
  }

  return {
    text: data.text,
    hasBOM: false,
    ast: data.ast,
    isESTree: true,
    visitorKeys: data.visitorKeys,
    parserServices: {},
    get lines(): readonly string[] {
      return data.lines;
    },
    get lineStartIndices(): readonly number[] {
      return data.lineStartIndices;
    },
    get tokensAndComments(): readonly CapturedSyntaxUnit[] {
      return data.units;
    },
    get scopeManager(): {
      readonly scopes: readonly Scope[];
      readonly globalScope: Scope | null;
    } {
      return {
        scopes: data.scopes,
        globalScope: data.globalScope,
      };
    },
    getText(node: unknown, beforeCount: unknown, afterCount: unknown,): string {
      if (node === null || node === undefined)
        return data.text;
      const range = rangeOf(node,);
      const before = (typeof beforeCount) === 'number' ? beforeCount : 0;
      const after = (typeof afterCount) === 'number' ? afterCount : 0;
      return data.text.slice(
        Math.max(range[0] - before, 0,),
        range[1] + after,
      );
    },
    getAllComments(): readonly CapturedSyntaxUnit[] {
      return data.comments;
    },
    getCommentsBefore(nodeOrToken: unknown,): readonly CapturedSyntaxUnit[] {
      const entries = data.units;
      let index = lowerBound({
        entries,
        offset: rangeOf(nodeOrToken,)[0],
      },) - 1;
      const found: CapturedSyntaxUnit[] = [];
      while (index >= 0) {
        const entry = entries[index];
        if (entry === undefined || !commentSet.has(entry,))
          break;
        found.push(entry,);
        index -= 1;
      }
      return found.toReversed();
    },
    getCommentsAfter(nodeOrToken: unknown,): readonly CapturedSyntaxUnit[] {
      const entries = data.units;
      let index = lowerBound({
        entries,
        offset: rangeOf(nodeOrToken,)[1],
      },);
      const found: CapturedSyntaxUnit[] = [];
      while (index < entries.length) {
        const entry = entries[index];
        if (entry === undefined || !commentSet.has(entry,))
          break;
        found.push(entry,);
        index += 1;
      }
      return found;
    },
    getCommentsInside(node: unknown,): readonly CapturedSyntaxUnit[] {
      const [start, end,] = rangeOf(node,);
      const comments = data.comments;
      const first = lowerBound({
        entries: comments,
        offset: start,
      },);
      const last = lowerBound({
        entries: comments,
        offset: end,
      },);
      return comments
        .slice(
          first,
          last,
        )
        .filter(function endsInside(comment,) {
          return comment.end <= end;
        },);
    },
    commentsExistBetween(left: unknown, right: unknown,): boolean {
      const [leftEnd,] = rangeOf(left,);
      const [rightStart,] = rangeOf(right,);
      const comments = data.comments;
      const index = lowerBound({
        entries: comments,
        offset: leftEnd,
      },);
      const candidate = comments[index];
      return candidate !== undefined && candidate.end <= rightStart;
    },
    getFirstToken(node: unknown, skipOptions: unknown,): CapturedSyntaxUnit | null {
      const options = skipOptionsOf(skipOptions,);
      const [start, end,] = rangeOf(node,);
      const entries = tableOf(options.includeComments,);
      return firstMatching({
        options,
        fromStart: lowerBound({
          entries,
          offset: start,
        },),
        limit: lowerBound({
          entries,
          offset: end,
        },),
        direction: 1,
      },);
    },
    getLastToken(node: unknown, skipOptions: unknown,): CapturedSyntaxUnit | null {
      const options = skipOptionsOf(skipOptions,);
      const [start, end,] = rangeOf(node,);
      const entries = tableOf(options.includeComments,);
      return firstMatching({
        options,
        fromStart: lowerBound({
          entries,
          offset: end,
        },) - 1,
        limit: lowerBound({
          entries,
          offset: start,
        },),
        direction: -1,
      },);
    },
    getTokenBefore(nodeOrToken: unknown, skipOptions: unknown,): CapturedSyntaxUnit | null {
      const options = skipOptionsOf(skipOptions,);
      const [start,] = rangeOf(nodeOrToken,);
      const entries = tableOf(options.includeComments,);
      return firstMatching({
        options,
        fromStart: lowerBound({
          entries,
          offset: start,
        },) - 1,
        limit: 0,
        direction: -1,
      },);
    },
    getTokenAfter(nodeOrToken: unknown, skipOptions: unknown,): CapturedSyntaxUnit | null {
      const options = skipOptionsOf(skipOptions,);
      const [, end,] = rangeOf(nodeOrToken,);
      const entries = tableOf(options.includeComments,);
      return firstMatching({
        options,
        fromStart: lowerBound({
          entries,
          offset: end,
        },),
        limit: entries.length,
        direction: 1,
      },);
    },
    getTokensBetween(left: unknown, right: unknown, countOptions: unknown,): readonly CapturedSyntaxUnit[] {
      const options = skipOptionsOf(countOptions,);
      const [, leftEnd,] = rangeOf(left,);
      const [rightStart,] = rangeOf(right,);
      const entries = tableOf(options.includeComments,);
      const start = lowerBound({
        entries,
        offset: leftEnd,
      },);
      const end = lowerBound({
        entries,
        offset: rightStart,
      },);
      const slice = entries.slice(
        start,
        end,
      );
      return options.filter === null ? slice : slice.filter(options.filter,);
    },
    getTokens(node: unknown, countOptions: unknown,): readonly CapturedSyntaxUnit[] {
      const options = skipOptionsOf(countOptions,);
      return entriesInside({
        range: rangeOf(node,),
        options,
      },);
    },
    getFirstTokens(node: unknown, countOptions: unknown,): readonly CapturedSyntaxUnit[] {
      const options = readingCountOptions(countOptions,);
      const entries = entriesInside({
        range: rangeOf(node,),
        options: skipOptionsOf(countOptions,),
      },);
      return (typeof options.count) === 'number' ? entries.slice(
        0,
        options.count,
      ) : entries;
    },
    getLastTokens(node: unknown, countOptions: unknown,): readonly CapturedSyntaxUnit[] {
      const options = readingCountOptions(countOptions,);
      const entries = entriesInside({
        range: rangeOf(node,),
        options: skipOptionsOf(countOptions,),
      },);
      return (typeof options.count) === 'number' ? entries.slice(
        entries.length - options.count,
      ) : entries;
    },
    getTokensBefore(nodeOrToken: unknown, countOptions: unknown,): readonly CapturedSyntaxUnit[] {
      const options = skipOptionsOf(countOptions,);
      const entries = tableOf(options.includeComments,);
      const end = lowerBound({
        entries,
        offset: rangeOf(nodeOrToken,)[0],
      },);
      const slice = entries.slice(
        0,
        end,
      );
      return options.filter === null ? slice : slice.filter(options.filter,);
    },
    getTokensAfter(nodeOrToken: unknown, countOptions: unknown,): readonly CapturedSyntaxUnit[] {
      const options = skipOptionsOf(countOptions,);
      const entries = tableOf(options.includeComments,);
      const start = lowerBound({
        entries,
        offset: rangeOf(nodeOrToken,)[1],
      },);
      const slice = entries.slice(start,);
      return options.filter === null ? slice : slice.filter(options.filter,);
    },
    getTokenByRangeStart(offset: number, rangeOptions: unknown,): CapturedSyntaxUnit | null {
      const options = skipOptionsOf(rangeOptions,);
      const entries = tableOf(options.includeComments,);
      const index = lowerBound({
        entries,
        offset,
      },);
      const candidate = entries[index];
      return candidate !== undefined && candidate.start === offset ? candidate : null;
    },
    getLocFromIndex(offset: number,): {
      readonly line: number;
      readonly column: number;
    } {
      const lineIndex = lineIndexAt({
        lineStartIndices: data.lineStartIndices,
        offset,
      },);
      const lineStart = data.lineStartIndices[lineIndex] ?? 0;
      return {
        line: lineIndex + 1,
        column: offset - lineStart,
      };
    },
    getIndexFromLoc(loc: unknown,): number {
      if (!isRecord(loc,))
        throw new Error('captured source index lookup needs a line and column',);
      const line = loc.line;
      const column = loc.column;
      if ((typeof line) !== 'number' || (typeof column) !== 'number')
        throw new Error('captured source index lookup needs a line and column',);
      const lineStart = data.lineStartIndices[line - 1];
      if (lineStart === undefined)
        throw new RangeError(`Line number out of range (line ${String(line,)} requested)`,);
      const offset = lineStart + column;
      if (offset < 0 || offset > data.text.length)
        throw new RangeError(`Column number out of range (column ${String(column,)} requested)`,);
      return offset;
    },
    getScope: scopeOf,
    isGlobalReference(node: unknown,): boolean {
      if (!isRecord(node,) || node.type !== 'Identifier' || (typeof node.name) !== 'string')
        return false;
      const globalScope = data.globalScope;
      if (globalScope === null)
        return false;
      const variable = globalScope.set.get(node.name,);
      if (variable === undefined || variable.defs.length > 0)
        return false;
      return variable.references.some(function referencesNode(reference,) {
        return Object.is(reference.identifier, node,);
      },);
    },
    getDeclaredVariables(): readonly [] {
      return [];
    },
    getAncestors(node: unknown,): readonly Node[] {
      const ancestors: Node[] = [];
      let current = isRecord(node,) ? node.parent : null;
      while (isSpanLike(current,)) {
        ancestors.push(current,);
        current = isRecord(current,) ? current.parent : null;
      }
      return ancestors.toReversed();
    },
    getLoc(node: unknown,): unknown {
      if (!isRecord(node,) || !isRecord(node.loc,))
        throw new Error('captured source location lookup needs a node carrying a location',);
      return node.loc;
    },
    getRange(node: unknown,): readonly [
      number,
      number,
    ] {
      return rangeOf(node,);
    },
  };
}

/**
 Reads the count field from a token-list options argument.

 @param countOptions - options object or shortcut passed by a rule

 @returns object with the numeric count when present
 */
function readingCountOptions(countOptions: unknown,): { readonly count?: number; } {
  if (!isRecord(countOptions,))
    return {};
  return (typeof countOptions.count) === 'number' ? { count: countOptions.count, } : {};
}

//endregion Materialized source code
