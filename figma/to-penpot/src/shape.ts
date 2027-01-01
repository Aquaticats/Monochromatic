/**
 Shape-assembly helpers shared by node and document conversion.
 
 @module figma-to-penpot-shape
 */

import {
  IDENTITY_TRANSFORM,
  ROOT_FRAME_EXTENT,
  ZERO_UUID,
} from './constants.ts';
import {
  applyTransform,
  computeSelRect,
  figmaTransformToPenpot,
  invertTransform,
} from './geometry.ts';
import {
  collectPaints,
  figmaPaintToFill,
  figmaPaintToStroke,
} from './paint.ts';
import {
  type FigmaRecord,
  isRecord,
  numberOr,
  recordArray,
  SKIP,
  stringOr,
} from './read.ts';
import type {
  PenpotFill,
  PenpotPoints,
  PenpotSelRect,
  PenpotShape,
  PenpotStroke,
  PenpotTransform,
  Uuid,
} from './types.ts';

/**
 Degrees in a half turn, used to turn a matrix angle into Penpot's degrees.
 */
const DEGREES_IN_HALF_TURN = 180;

/**
 Effective bounding geometry derived from a Figma node.
 */
export type ShapeGeometry = {
  hasGeometry: boolean;
  x: number;
  y: number;
  width: number;
  height: number;
  rotation: number;
  selrect: PenpotSelRect;
  points: PenpotPoints;
  transform: PenpotTransform;
  transformInverse: PenpotTransform;
};

/**
 Build a zeroed selrect for shapes without measurable bounds.
 
 @returns fresh all-zero selrect
 
 @example
 ```ts
 const selrect = zeroSelRect();
 ```
 */
function zeroSelRect(): PenpotSelRect {
  return {
    x: 0,
    y: 0,
    width: 0,
    height: 0,
    x1: 0,
    y1: 0,
    x2: 0,
    y2: 0,
  };
}

/**
 Build zeroed corner points for shapes without measurable bounds.
 
 @returns fresh 4-tuple of origin points
 
 @example
 ```ts
 const points = zeroPoints();
 ```
 */
function zeroPoints(): PenpotPoints {
  return [
    {
      x: 0,
      y: 0,
    },
    {
      x: 0,
      y: 0,
    },
    {
      x: 0,
      y: 0,
    },
    {
      x: 0,
      y: 0,
    },
  ];
}

/**
 Derive effective geometry (position, size, rotation, selrect, points, transforms) for a node.
 
 The Figma matrix maps the node's local rect onto the page; its scale folds into
 width and height, its rotation into the rotation field, and its remaining
 normalized linear part into the centered Penpot transform. Nodes without
 measurable bounds report `hasGeometry: false` and zeroed rect/points.
 
 @param nc - Figma NodeChange record
 
 @returns effective geometry for the shape
 
 @example
 ```ts
 const geom = geometryOf(nc);
 ```
 */
export function geometryOf(nc: FigmaRecord,): ShapeGeometry {
  /**
   Figma matrix in SVG layout; its translation is the local origin.
   */
  const matrix = figmaTransformToPenpot(nc.transform,);
  /**
   Optional size struct from Figma.
   */
  const {size} = nc;
  /**
   Unscaled width from the size struct, 0 when absent.
   */
  const localWidth = isRecord(size,)
    ? numberOr({
      value: size.x,
      fallback: 0,
    },)
    : 0;
  /**
   Unscaled height from the size struct, 0 when absent.
   */
  const localHeight = isRecord(size,)
    ? numberOr({
      value: size.y,
      fallback: 0,
    },)
    : 0;
  /**
   True only when the node has a measurable bounding rect.
   */
  const hasGeometry = (localWidth > 0) && (localHeight > 0);
  if (!hasGeometry) {
    return {
      hasGeometry,
      x: 0,
      y: 0,
      width: 0,
      height: 0,
      rotation: 0,
      selrect: zeroSelRect(),
      points: zeroPoints(),
      transform: { ...IDENTITY_TRANSFORM, },
      transformInverse: { ...IDENTITY_TRANSFORM, },
    };
  }
  /**
   Length of the matrix's first column, the node's scale along local x.
   */
  const scaleX = Math.hypot(
    matrix.a,
    matrix.b,
  );
  /**
   Length of the matrix's second column, the node's scale along local y.
   */
  const scaleY = Math.hypot(
    matrix.c,
    matrix.d,
  );
  /**
   Measured width after the matrix's scale.
   */
  const width = localWidth * scaleX;
  /**
   Measured height after the matrix's scale.
   */
  const height = localHeight * scaleY;
  /**
   Corners of the node's local rect after the Figma matrix.
   */
  const points: PenpotPoints = [
    applyTransform({
      point: {
        x: 0,
        y: 0,
      },
      transform: matrix,
    },),
    applyTransform({
      point: {
        x: localWidth,
        y: 0,
      },
      transform: matrix,
    },),
    applyTransform({
      point: {
        x: localWidth,
        y: localHeight,
      },
      transform: matrix,
    },),
    applyTransform({
      point: {
        x: 0,
        y: localHeight,
      },
      transform: matrix,
    },),
  ];
  /**
   Center of the transformed rect, the midpoint of its corner bounds.
   */
  const centerX = matrix.e
    + ((matrix.a * localWidth) / 2)
    + ((matrix.c * localHeight) / 2);
  /**
   Center of the transformed rect along y.
   */
  const centerY = matrix.f
    + ((matrix.b * localWidth) / 2)
    + ((matrix.d * localHeight) / 2);
  /**
   Selrect centered on the transformed shape's center with its scaled side lengths.
   */
  const { selrect, } = computeSelRect({
    x: centerX - (width / 2),
    y: centerY - (height / 2),
    width,
    height,
  },);
  /**
   Centered linear part with scale removed, so width and height carry the scale.
   */
  const transform: PenpotTransform = {
    a: matrix.a / (scaleX === 0 ? 1 : scaleX),
    b: matrix.b / (scaleX === 0 ? 1 : scaleX),
    c: matrix.c / (scaleY === 0 ? 1 : scaleY),
    d: matrix.d / (scaleY === 0 ? 1 : scaleY),
    e: 0,
    f: 0,
  };
  return {
    hasGeometry,
    x: selrect.x,
    y: selrect.y,
    width,
    height,
    rotation: (Math.atan2(
      matrix.b,
      matrix.a,
    ) * DEGREES_IN_HALF_TURN) / Math.PI,
    selrect,
    points,
    transform,
    transformInverse: invertTransform(transform,),
  };
}

/**
 Convert a node's fill paints to Penpot fills, dropping unsupported paints.
 
 @param nc - Figma NodeChange record
 
 @returns Penpot fills
 
 @example
 ```ts
 const fills = collectFills(nc);
 ```
 */
export function collectFills(nc: FigmaRecord,): PenpotFill[] {
  return collectPaints({
    paints: nc.fillPaints,
    convert: figmaPaintToFill,
  },);
}

/**
 Convert a node's stroke paints to Penpot strokes, dropping unsupported paints.
 
 @param nc - Figma NodeChange record
 
 @returns Penpot strokes
 
 @example
 ```ts
 const strokes = collectStrokes(nc);
 ```
 */
export function collectStrokes(nc: FigmaRecord,): PenpotStroke[] {
  /**
   Stroke width with 0-fallback so a missing weight stays encodable.
   */
  const strokeWeight = numberOr({
    value: nc.strokeWeight,
    fallback: 0,
  },);
  /**
   Stroke alignment enum, defaulting to centered.
   */
  const strokeAlign = stringOr({
    value: nc.strokeAlign,
    fallback: 'CENTER',
  },);
  /**
   Converter binding this node's stroke width and alignment to one paint.
   
   @param paint - Figma paint record
   
   @returns Penpot stroke, or {@link SKIP} for unsupported paints
   */
  function convertStroke(paint: FigmaRecord,): PenpotStroke | typeof SKIP {
    return figmaPaintToStroke({
      paint,
      strokeWeight,
      strokeAlign,
    },);
  }
  return collectPaints({
    paints: nc.strokePaints,
    convert: convertStroke,
  },);
}

/**
 Join every SVG path string from a Figma geometry array into one compound path.
 
 Entries without a non-empty path string are skipped. Each entry's winding rule
 is not represented, because Penpot's path content takes one path string.
 
 @param geometry - Figma fill/stroke geometry value of unknown type
 
 @returns space-joined path string, or {@link SKIP} when no path is present
 
 @example
 ```ts
 const path = geometryPath(nc.fillGeometry);
 if (path !== SKIP) shape.content = path;
 ```
 */
export function geometryPath(geometry: unknown,): string | typeof SKIP {
  /**
   Non-empty SVG path strings in geometry order.
   */
  const paths: string[] = [];
  for (const entry of recordArray(geometry,)) {
    /**
     Candidate SVG path string off this geometry entry.
     */
    const {path} = entry;
    if (((typeof path) === 'string') && (path !== ''))
      paths.push(path,);
  }
  return paths.length > 0 ? paths.join(' ',) : SKIP;
}

/**
 Build the implicit root frame Penpot requires on every page.
 
 @param pageId - page the root frame belongs to
 
 @returns root-frame {@link PenpotShape} with a degenerate non-zero extent
 
 @example
 ```ts
 shapes.set(ZERO_UUID, makeRootFrame(pageId));
 ```
 */
export function makeRootFrame(pageId: Uuid,): PenpotShape {
  /**
   Right/bottom edge of the degenerate root-frame rect.
   */
  const extent = ROOT_FRAME_EXTENT;
  return {
    id: ZERO_UUID,
    name: 'Root Frame',
    type: 'frame',
    x: 0,
    y: 0,
    width: extent,
    height: extent,
    rotation: 0,
    selrect: {
      x: 0,
      y: 0,
      width: extent,
      height: extent,
      x1: 0,
      y1: 0,
      x2: extent,
      y2: extent,
    },
    points: [
      {
        x: 0,
        y: 0,
      },
      {
        x: extent,
        y: 0,
      },
      {
        x: extent,
        y: extent,
      },
      {
        x: 0,
        y: extent,
      },
    ],
    transform: { ...IDENTITY_TRANSFORM, },
    transformInverse: { ...IDENTITY_TRANSFORM, },
    parentId: ZERO_UUID,
    frameId: ZERO_UUID,
    flipX: null,
    flipY: null,
    proportion: 1,
    proportionLock: false,
    fills: [{
      fillColor: '#FFFFFF',
      fillOpacity: 1,
    },],
    strokes: [],
    pageId,
    hideFillOnExport: false,
    shapes: [],
  };
}
