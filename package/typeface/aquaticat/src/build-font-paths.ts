/**
 Path construction utilities for converting SVG glyph data into OpenType path commands.
 
 @example
 ```ts
 import { computeLocalXBounds, addFilledPath } from "./build-font-paths.ts";
 ```
 */

import type { ForeignBorrowed, } from '@monochromatic-dev/ownership-marker-foreign-borrowed/ts';
import type * as opentype from 'opentype.js';

import { resolveAbsolutePoints, } from './build-font-resolve-points.ts';
import {
  type FilledContour,
  normalizeEvenOddFill,
} from './filled-contour-winding.ts';
import {
  type Coordinate,
  toFontCoordinate,
} from './font-coordinate.ts';
import { replayPenCursor, } from './svg-path-pen-cursor.ts';
import {
  type CellPath,
  type FillRule,
  parseSvgPathD,
  type SVGPathCommand,
} from './parse-svg.ts';

//region Path construction

/**
 Writes one filled subpath to an opentype path with coordinate transforms.
 
 @param otPath - opentype path to append to
 
 @param contour - subpath to trace
 
 @param cellX - X offset of the cell in SVG coordinates
 
 @param xShift - horizontal shift to apply for proportional spacing
 
 @mutates otPath - `otPath.moveTo`, `otPath.lineTo`, and `otPath.close` append glyph commands
 */
function addFilledContour({
  otPath,
  contour,
  cellX,
  xShift,
}: ForeignBorrowed<Readonly<{
  otPath: opentype.Path;
  contour: FilledContour;
  cellX: number;
  xShift: number;
}>>,): void {
  /**
   First vertex of the contour, which opens the OpenType contour.
   */
  const [first,] = contour.points;
  if (first === undefined)
    return;

  /**
   Maps one SVG vertex to glyph coordinates.
   
   @param point - SVG vertex in strip coordinates
   
   @returns the same vertex in glyph space
   */
  function mapPoint({ point, }: { readonly point: Coordinate; },): Coordinate {
    /**
     X and Y components of the SVG vertex.
     */
    const [x, y,] = point;
    return toFontCoordinate({
      x,
      y,
      cellX,
      xShift,
    },);
  }

  /**
   Glyph-space start vertex.
   */
  const [startX, startY,] = mapPoint({ point: first, },);
  otPath.moveTo(
    startX,
    startY,
  );
  for (const point of contour.points
    .slice(1,)) {
    /**
     Glyph-space vertex of the current edge.
     */
    const [glyphX, glyphY,] = mapPoint({ point, },);
    otPath.lineTo(
      glyphX,
      glyphY,
    );
  }
  if (contour.closed)
    otPath.close();
}

/**
 Computes the X bounding box of all paths in a cell, in local cell
 coordinates, using points resolved via {@link resolveAbsolutePoints}. For
 stroked paths, the bounds are expanded by half the stroke width.
 
 @param paths - cell paths with their stroke widths
 
 @param cellX - X offset of the cell in SVG coordinates
 
 @returns min and max X in local cell coordinates
 
 @throws When no path point was measured, so the cell has no bounds
 
 @example
 ```ts
 const { minX, maxX } = computeLocalXBounds({
   paths: cell.paths,
   cellX: cell.xOffset,
 });
 ```
 */
export function computeLocalXBounds({
  paths,
  cellX,
}: {
  readonly paths: readonly CellPath[];
  readonly cellX: number;
},): {
  minX: number;
  maxX: number;
} {
  /**
   Running minimum of local X across every point of every path.
   
   Declared as `let` because the value is reduced across two nested forEach
   loops; seeded to `+Infinity` so the first comparison always wins.
   */
  // oxlint-disable-next-line no-restricted-syntax/no-function-root-let -- accumulator across nested forEach loops; seed +Infinity guarantees first comparison wins
  let minX = Infinity;
  /**
   Running maximum of local X, the symmetric partner of `minX`.
   
   Seeded to `-Infinity` so the first comparison always wins.
   */
  // oxlint-disable-next-line no-restricted-syntax/no-function-root-let -- accumulator across nested forEach loops; seed -Infinity guarantees first comparison wins
  let maxX = -Infinity;

  paths.forEach(function measurePath(pathData,) {
    /**
     Parsed command list for this path, used to drive {@link resolveAbsolutePoints}.
     */
    const commands = parseSvgPathD(pathData.d,);
    /**
     Absolute point coordinates for this path (H/V already expanded).
     */
    const points = resolveAbsolutePoints(commands,);
    /**
     Half the stroke width: the amount each point's bounding box extends past the centreline.
     */
    const halfStroke = pathData.strokeWidth
      / 2;

    points.forEach(function updateBounds([px,],) {
      /**
       Point X translated into cell-local coordinates so bounds are independent of cell position.
       */
      const localX = px - cellX;
      minX = Math.min(
        minX,
        localX - halfStroke,
      );
      maxX = Math.max(
        maxX,
        localX + halfStroke,
      );
    },);
  },);

  if (minX === Infinity) {
    throw new Error(
      'cell has no path points to measure its bounds',
    );
  }

  return {
    minX,
    maxX,
  };
}

/**
 Adds a filled SVG path to an opentype Path, applying coordinate transforms.
 
 @param otPath - opentype path to append to
 
 @param commands - parsed SVG path commands
 
 @param cellX - X offset of the cell in SVG coordinates
 
 @param xShift - horizontal shift to apply for proportional spacing
 
 @param fillRule - SVG fill rule; `evenodd` contours are re-wound for OpenType's nonzero fill
 
 @mutates otPath - `otPath.moveTo`, `otPath.lineTo`, and `otPath.close` append glyph commands
 
 @example
 ```ts
 addFilledPath({
   otPath: glyphPath,
   commands: parseSvgPathD('M0 0 L10 0 L10 10 Z'),
   cellX: 0,
   xShift: 40,
 });
 ```
 */
export function addFilledPath({
  otPath,
  commands,
  cellX,
  xShift,
  fillRule = 'nonzero',
}: ForeignBorrowed<Readonly<{
  otPath: opentype.Path;
  commands: readonly SVGPathCommand[];
  cellX: number;
  xShift: number;
  readonly fillRule?: FillRule;
}>>,): void {
  if (fillRule === 'evenodd') {
    for (const contour of normalizeEvenOddFill({ commands, },)) {
      addFilledContour({
        otPath,
        contour,
        cellX,
        xShift,
      },);
    }
    return;
  }
  for (const event of replayPenCursor(commands,)) {
    if (event.kind === 'close') {
      otPath.close();
      continue;
    }
    /**
     Glyph-space point of the replayed event.
     */
    const [glyphX, glyphY,] = toFontCoordinate({
      x: event.x,
      y: event.y,
      cellX,
      xShift,
    },);
    if (event.kind === 'moveTo') {
      otPath.moveTo(
        glyphX,
        glyphY,
      );
    }
    else {
      otPath.lineTo(
        glyphX,
        glyphY,
      );
    }
  }
}

//endregion Path construction
