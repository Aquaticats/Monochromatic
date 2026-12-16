/**
 Normalizes even-odd filled contours for OpenType's nonzero fill rule.

 SVG holes authored with `fill-rule='evenodd'` may share their outer contour's
 winding; OpenType fills with the nonzero rule, so such a hole rendered solid.
 Each nested contour is traced opposite its parent, leaving disjoint contours
 in their authored order and winding.

 @module
 */

import type { Coordinate, } from './font-coordinate.ts';
import type { SVGPathCommand, } from './parse-svg.ts';
import { replayPenCursor, } from './svg-path-pen-cursor.ts';

//region Types

/**
 One subpath of a filled path, with its winding left open until normalized.
 */
export type FilledContour = {
  /**
   Vertices in path order, starting at the move-to point.
   */
  readonly points: readonly Coordinate[];
  /**
   Whether a close command ended the subpath.
   */
  readonly closed: boolean;
};

/**
 One subpath while it is being collected from pen events.
 */
type CollectedContour = {
  /**
   Mutable vertex list while the path is still being replayed.
   */
  readonly points: Coordinate[];
  /**
   Whether a close command ended the subpath.
   */
  closed: boolean;
};

/**
 One contour with the facts the winding decision needs.
 */
type ContourFacts = {
  /**
   Contour the facts describe.
   */
  readonly contour: FilledContour;
  /**
   First vertex used to test containment.
   */
  readonly point: Coordinate;
  /**
   Number of other contours enclosing this contour.
   */
  readonly depth: number;
  /**
   Winding direction authored for this contour.
   */
  readonly sign: number;
};

//endregion Types

//region Polygon geometry

/**
 Signed area of a polygon, doubled, in SVG coordinates.
 
 @param points - polygon vertices in path order
 
 @returns twice the signed area; its sign is the winding direction
 */
function signedArea({ points, }: { readonly points: readonly Coordinate[]; },): number {
  return points.reduce(
    function addEdge(
      total,
      point,
      index,
    ) {
      /**
       Successor vertex, wrapping the last edge back to the first.
       */
      const next = points[(index + 1) % points.length];
      if (next === undefined)
        throw new Error('unreachable: polygon vertex index out of bounds',);
      return total + ((point[0] * next[1]) - (next[0] * point[1]));
    },
    0,
  );
}

/**
 Reports whether a point lies inside a polygon by casting a ray to positive X.
 
 @param point - point to test
 
 @param polygon - polygon vertices in path order
 
 @returns whether the point is inside the polygon
 */
function pointInPolygon({
  point,
  polygon,
}: {
  readonly point: Coordinate;
  readonly polygon: readonly Coordinate[];
},): boolean {
  /**
   X coordinate of the point being tested.
   */
  const [x, y,] = point;
  return polygon.reduce(
    function castRay(
      inside,
      vertex,
      index,
    ) {
      /**
       Successor vertex, wrapping the last edge back to the first.
       */
      const next = polygon[(index + 1) % polygon.length];
      if (next === undefined)
        throw new Error('unreachable: polygon vertex index out of bounds',);
      /**
       Whether the edge straddles the horizontal line through `y`.
       */
      const straddles = (vertex[1] > y) !== (next[1] > y);
      if (!straddles)
        return inside;
      /**
       X coordinate where the edge crosses the horizontal line.
       */
      const edgeX = ((next[0] - vertex[0]) * (y - vertex[1])) / (next[1] - vertex[1]);
      /**
       Intersection X coordinate shifted to the edge's start.
       */
      const intersectionX = edgeX + vertex[0];
      return x < intersectionX ? !inside : inside;
    },
    false,
  );
}

//endregion Polygon geometry

//region Contour normalization

/**
 Splits filled path commands into their subpaths.
 
 @param commands - parsed SVG path commands
 
 @returns subpaths in source order
 */
function filledContoursOf({ commands, }: {
  readonly commands: readonly SVGPathCommand[];
},): FilledContour[] {
  /**
   Subpaths collected from replayed events, in source order.
   */
  const contours: CollectedContour[] = [];
  for (const event of replayPenCursor(commands,)) {
    if (event.kind === 'moveTo') {
      contours.push({
        points: [[
          event.x,
          event.y,
        ],],
        closed: false,
      },);
      continue;
    }
    /**
     Subpath the event belongs to.
     */
    const current = contours.at(-1,);
    if (current === undefined)
      throw new Error('filled path draws before its first move command',);
    if (event.kind === 'lineTo')
      current.points
        .push([
          event.x,
          event.y,
        ],);
    else
      current.closed = true;
  }
  return contours;
}

/**
 Reverses the winding of one subpath, keeping its start vertex.
 
 @param contour - subpath to reverse
 
 @returns the same subpath traced in the opposite direction
 */
function reverseContour(contour: FilledContour,): FilledContour {
  /**
   Start vertex, kept first so the contour begins where it did.
   */
  const [first,] = contour.points;
  if (first === undefined)
    return contour;
  /**
   Remaining vertices after the start, in reverse order.
   */
  const rest = contour.points
    .slice(1,)
    .toReversed();
  return {
    points: [
      first,
      ...rest,
    ],
    closed: contour.closed,
  };
}

/**
 Describes one contour for the nesting and winding decisions.
 
 @param contour - contour to describe
 
 @param contours - every contour of the path, used to count enclosing contours
 
 @returns the contour with its nesting depth and authored winding sign
 */
function contourFacts({
  contour,
  contours,
}: {
  readonly contour: FilledContour;
  readonly contours: readonly FilledContour[];
},): ContourFacts {
  /**
   First vertex of the contour, used to test containment.
   */
  const [point,] = contour.points;
  if (point === undefined)
    throw new Error('filled contour has no start point',);
  /**
   Winding direction authored for this contour.
   */
  const sign = Math.sign(signedArea({ points: contour.points, },),);
  return {
    contour,
    point,
    depth: contours.filter(function isEnclosing(other,) {
      return (other !== contour)
        && pointInPolygon({
          point,
          polygon: other.points,
        },);
    },)
      .length,
    sign,
  };
}

/**
 Alternates contour winding by nesting depth so an even-odd path fills with the
 nonzero rule OpenType uses.
 
 @param contours - subpaths in source order
 
 @returns subpaths with nested contours traced opposite their parent
 */
function evenOddContours(contours: readonly FilledContour[],): FilledContour[] {
  /**
   Facts for every contour, in source order.
   */
  const facts = contours.map(function factsOf(contour,) {
    return contourFacts({
      contour,
      contours,
    },);
  },);
  /**
   Facts ordered from outermost to innermost, so each parent is decided first.
   */
  const ordered = facts.toSorted(function shallowerFirst(
    left,
    right,
  ) {
    return left.depth - right.depth;
  },);
  /**
   Winding sign each contour will have after any reversal.
   */
  const effectiveSigns = new Map<FilledContour, number>();
  /**
   Contours whose authored winding is reversed.
   */
  const reversed = new Set<FilledContour>();

  for (const fact of ordered) {
    if ((fact.depth === 0) || (fact.sign === 0)) {
      effectiveSigns.set(
        fact.contour,
        fact.sign,
      );
      continue;
    }
    /**
     Direct parent contour enclosing this one, when one was found.
     */
    const parent = ordered.find(function isParent(other,) {
      return (other.depth === (fact.depth - 1))
        && pointInPolygon({
          point: fact.point,
          polygon: other.contour
            .points,
        },);
    },);
    /**
     Winding sign the parent contour will have after any reversal.
     */
    const parentSign = parent === undefined
      ? 0
      : (effectiveSigns.get(parent.contour,) ?? 0);
    if ((parentSign !== 0) && (fact.sign === parentSign)) {
      reversed.add(fact.contour,);
      effectiveSigns.set(
        fact.contour,
        -fact.sign,
      );
    }
    else {
      effectiveSigns.set(
        fact.contour,
        fact.sign,
      );
    }
  }

  return contours.map(function oriented(contour,) {
    return reversed.has(contour,) ? reverseContour(contour,) : contour;
  },);
}

/**
 Produces the contours of an even-odd filled path in a form OpenType fills correctly.
 
 @param commands - parsed SVG path commands
 
 @returns subpaths with nested contours wound opposite their parent
 
 @example
 ```ts
 normalizeEvenOddFill({
   commands: parseSvgPathD('M0 0 H10 V10 H0 Z M2 2 H8 V8 H2 Z'),
 }).length; // 2
 ```
 */
export function normalizeEvenOddFill({ commands, }: {
  readonly commands: readonly SVGPathCommand[];
},): FilledContour[] {
  return evenOddContours(filledContoursOf({ commands, },),);
}

//endregion Contour normalization
