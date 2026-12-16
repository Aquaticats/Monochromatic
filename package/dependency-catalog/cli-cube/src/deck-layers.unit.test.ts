/**
 Tests for the axis arrowhead layer placement.
 
 The cones are luma.gl `ConeGeometry` meshes, whose tessellation centres the
 geometry around its origin: with height 1 the local coordinates span -0.5 to
 +0.5 along the axis before the layer's scale is applied. Each datum must sit
 half a scaled cone length before its axis tip so the apex reaches the tip the
 shaft line ends at.
 
 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import type { Layer, } from '@deck.gl/core';

import {
  buildAxisArrowheadLayers,
  computeAxisGeometry,
} from '../dist/final/node/exports-for-built-artifact-tests.mjs';

// oxlint-disable-next-line no-restricted-syntax/no-low-information-symbol-description -- mirrors deck.gl's Symbol.for key for resolved async props
const RESOLVED_PROPS_SYMBOL = Symbol.for('asyncPropResolved',);

/**
 Shape of the mesh-and-data object deck.gl resolves async props into.
 */
type ResolvedMeshProps = {
  readonly data: readonly { readonly position: readonly [
    number,
    number,
    number,
  ]; }[];
  readonly mesh: {
    readonly attributes: {
      readonly POSITION: { readonly value: Float32Array; };
    };
  };
};

/**
 Reads deck.gl's resolved mesh and data props off a constructed layer.
 
 @param layer - Layer constructed by the factory under test.
 
 @returns Resolved data and mesh props.
 */
function resolvedProps(layer: Layer,): ResolvedMeshProps {
  /**
   Resolved async props record attached by deck.gl's Layer constructor.
   */
  const props = (layer.props as unknown as Record<symbol, ResolvedMeshProps>)[RESOLVED_PROPS_SYMBOL];
  if (props === undefined)
    throw new Error('deck.gl layer carries no resolved async props',);
  return props;
}

/**
 Computes the extreme local coordinate of a mesh along one world axis.
 
 @param layer - Layer carrying the resolved cone geometry.
 
 @param axisIndex - 0 for x, 1 for y, 2 for z.
 
 @param which - `'min'` for the base side, `'max'` for the apex side.
 
 @returns Local coordinate before layer scaling.
 */
function localExtreme(
  layer: Layer,
  axisIndex: number,
  which: 'min' | 'max',
): number {
  /**
   Flat per-vertex position floats of the resolved cone geometry.
   */
  const positions = resolvedProps(layer,).mesh.attributes.POSITION.value;
  /**
   Extreme coordinate found across every vertex.
   */
  let extreme = which === 'min' ? Number.POSITIVE_INFINITY : Number.NEGATIVE_INFINITY;
  for (let index = axisIndex; index < positions.length; index += 3) {
    /**
     Coordinate of the current vertex along the selected axis.
     */
    const coordinate = positions[index];
    if (coordinate === undefined)
      continue;
    extreme = which === 'min'
      ? Math.min(extreme, coordinate,)
      : Math.max(extreme, coordinate,);
  }
  return extreme;
}

const BOUNDS = {
  x: [0, 6,],
  y: [0, 6,],
  z: [0, 6,],
  color: [0, 1,],
  shape: [0, 1,],
  size: [0, 1,],
} as const;

const CHROME = {
  axis: [0, 0, 0, 255,],
  axisTick: [0, 0, 0, 255,],
  axisLabel: [0, 0, 0, 255,],
  originLabel: [0, 0, 0, 255,],
  nameLabel: [0, 0, 0, 255,],
} as const;

/**
 Axis names paired with their index in the layer array.
 */
const AXIS_CASES = [
  ['x', 0,],
  ['y', 1,],
  ['z', 2,],
] as const;

await describe({
  name: buildAxisArrowheadLayers.name,
  children: AXIS_CASES.map(function axisCase([axis, axisIndex,],) {
    return it({
      name: `places the ${axis} cone apex at the axis tip`,
      fn: async () => {
        /**
         Axis geometry derived from the fixture bounds.
         */
        const geometry = computeAxisGeometry({ bounds: BOUNDS, },);
        /**
         Tip coordinate for this axis, shared by the shaft line and cone.
         */
        const tip = axisIndex === 0
          ? geometry.tipX
          : axisIndex === 1
            ? geometry.tipY
            : geometry.tipZ;
        /**
         Layer constructed for this axis, in x/y/z order.
         */
        const layer = buildAxisArrowheadLayers({ bounds: BOUNDS, chrome: CHROME, },)[axisIndex];
        if (layer === undefined)
          throw new Error(`missing arrowhead layer for axis ${axis}`,);
        /**
         Cone centre position chosen by the factory.
         */
        const position = resolvedProps(layer,).data[0]?.position[axisIndex];
        if (position === undefined)
          throw new Error(`missing arrowhead datum position for axis ${axis}`,);
        /**
         Layer scale for this axis taken from the builder's prop.
         */
        const scale = (layer.props as unknown as { readonly getScale?: readonly number[]; }).getScale;
        if (!Array.isArray(scale))
          throw new Error('arrowhead getScale is not a constant tuple',);
        /**
         Scaled half-length from the cone centre to its apex.
         */
        const scaledApexOffset = localExtreme(layer, axisIndex, 'max',)
          * (scale[axisIndex] as number);
        /**
         World coordinate of the cone apex.
         */
        const apex = position + scaledApexOffset;
        expect(apex,).toBeCloseTo(tip, 9,);
        /**
         Scaled half-length from the cone centre to its base.
         */
        const scaledBaseOffset = localExtreme(layer, axisIndex, 'min',)
          * (scale[axisIndex] as number);
        /**
         World coordinate of the cone base.
         */
        const base = position + scaledBaseOffset;
        expect(base,).toBeLessThan(tip,);
      },
    },);
  },),
},);
