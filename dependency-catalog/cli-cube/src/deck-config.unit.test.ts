/**
 Tests for the deck.gl-side per-probe accessors and for the layers the
 scene is assembled from.
 
 Accessor outputs are exercised here against fixture probes
 and bounds, covering position (known + unknown), fill colour
 (visible + filtered, known + unknown), radius, and the
 filled-vs-stroked encoding.
 
 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  ALPHA_FILTERED,
  ALPHA_VISIBLE,
  buildLayers,
  COLOR_UNKNOWN_GREY,
  computeSceneBounds,
  defaultState,
  type PackageProbe,
  partitionProbes,
  POSITION_UNKNOWN,
  probeFillColor,
  probeIsFilled,
  probePosition,
  probeRadius,
  RADIUS_MAX_PX,
  RADIUS_MIN_PX,
  unknownClusterPosition,
} from '../dist/final/node/exports-for-built-artifact-tests.mjs';

import { documentWithFakeCanvases, } from './document-with-fake-canvases-fixture.ts';

/**
 Healthy GH-hosted leaf with known spatial coords.
 */
const KNOWN: PackageProbe = {
  catalogKey: 'preact',
  npmName: 'preact',
  resolvedVersion: '10.26.0',
  isLeaf: true,
  weeklyDownloads: 5_000_000,
  installSizeBytes: 250_000,
  packageAgeDays: 1_500,
  licenseClass: 'permissive',
  runtimeDepCount: 0,
  transitiveDepCount: 0,
  tsRatioOrNull: 0.9,
  sourceBytesOrNull: 200_000,
  daysSinceLastCommitOrNull: 14,
  repositoryUrlOrNull: 'https://github.com/preactjs/preact',
  isMonorepoHoused: false,};

/**
 Monorepo-housed probe; TS ratio and source bytes unknown.
 */
const UNKNOWN: PackageProbe = {
  catalogKey: '@lezer/common',
  npmName: '@lezer/common',
  resolvedVersion: '1.0.0',
  isLeaf: true,
  weeklyDownloads: 200_000,
  installSizeBytes: 50_000,
  packageAgeDays: 1_000,
  licenseClass: 'permissive',
  runtimeDepCount: 0,
  transitiveDepCount: 0,
  repositoryUrlOrNull: 'https://github.com/lezer-parser/common',
  isMonorepoHoused: true,
  unknownReason: 'monorepo',
};

/**
 Non-leaf probe (renders stroked in the default shape encoding).
 */
const NON_LEAF: PackageProbe = {
  catalogKey: 'ms',
  npmName: 'ms',
  resolvedVersion: '2.1.3',
  isLeaf: false,
  weeklyDownloads: 100_000,
  installSizeBytes: 5_000,
  packageAgeDays: 4_000,
  licenseClass: 'copyleft',
  runtimeDepCount: 2,
  transitiveDepCount: 5,
  tsRatioOrNull: 0.1,
  sourceBytesOrNull: 5_000,
  daysSinceLastCommitOrNull: 1_500,
  repositoryUrlOrNull: 'https://github.com/vercel/ms',
  isMonorepoHoused: false,};

const PROBES = [KNOWN, NON_LEAF, UNKNOWN,];
const STATE = defaultState({ probes: PROBES, },);

/**
 Bounds spanning each channel from 0 to 1 so accessor maths are
 easy to reason about (no nontrivial normalisation needed).
 */
const BOUNDS = {
  x: [0, 1,],
  y: [0, 1,],
  z: [0, 1,],
  color: [0, 1,],
  shape: [0, 1,],
  size: [0, 1,],
} as const;

/**
 Display toggles that each put layers of their own into the scene.
 */
const DISPLAY_SWITCHES = [
  'showWireframe',
  'showThresholdPlanes',
  'showUnknownCluster',
  'showAxisLabels',
] as const;

/**
 One colour for every part of the scene chrome, which the assembled layers carry and no case here reads.
 */
const INK = [0, 0, 0, 255,] as const;

/**
 Assembles the fixture scene with every display toggle on, apart from the ones a case switches off.
 
 @param switchedOff - Toggles a case switches off.
 
 @returns Ids of the assembled layers, back to front.
 */
function layerIdsWithout(switchedOff: readonly (typeof DISPLAY_SWITCHES)[number][],): readonly string[] {
  return buildLayers({
    probes: PROBES,
    state: {
      ...STATE,
      displayToggles: {
        ...STATE.displayToggles,
        showWireframe: !switchedOff.includes('showWireframe',),
        showThresholdPlanes: !switchedOff.includes('showThresholdPlanes',),
        showUnknownCluster: !switchedOff.includes('showUnknownCluster',),
        showAxisLabels: !switchedOff.includes('showAxisLabels',),
      },
    },
    visibleIndices: new Set(PROBES.keys(),),
    bounds: computeSceneBounds({ probes: PROBES, dimMapping: STATE.dimMapping, },),
    chrome: {
      axis: INK,
      axisTick: INK,
      axisLabel: INK,
      originLabel: INK,
      nameLabel: INK,
    },
  },)
    .map(function idOf(layer,): string {
      return layer.id;
    },);
}

await describe({
  name: 'deck-config (accessors)',
  children: [
    //region probePosition
    it({
      name: 'probePosition returns 3D coords for known-spatial probes',
      fn: async () => {
        const pos = probePosition({
          probe: KNOWN,
          state: STATE,
        },);
        expect(pos,).not.toBe(POSITION_UNKNOWN,);
        if (pos === POSITION_UNKNOWN)
          return;
        expect(pos.length,).toBe(3,);
      },
    },),

    it({
      name: 'probePosition returns POSITION_UNKNOWN when any spatial dim is unknown',
      fn: async () => {
        const pos = probePosition({
          probe: UNKNOWN,
          state: STATE,
        },);
        expect(pos,).toBe(POSITION_UNKNOWN,);
      },
    },),
    //endregion probePosition

    //region unknownClusterPosition
    it({
      name: 'unknownClusterPosition offsets beyond the data box',
      fn: async () => {
        const pos = unknownClusterPosition({
          index: 7,
          bounds: BOUNDS,
        },);
        expect(pos[0],).toBeGreaterThan(BOUNDS.x[1],);
        expect(pos[1],).toBeGreaterThan(BOUNDS.y[1],);
        expect(pos[2],).toBeGreaterThan(BOUNDS.z[1],);
      },
    },),

    it({
      name: 'unknownClusterPosition is deterministic per index',
      fn: async () => {
        const a = unknownClusterPosition({ index: 13, bounds: BOUNDS, },);
        const b = unknownClusterPosition({ index: 13, bounds: BOUNDS, },);
        expect(a,).toEqual(b,);
      },
    },),

    it({
      name: 'unknownClusterPosition jitters distinctly per index',
      fn: async () => {
        const a = unknownClusterPosition({ index: 1, bounds: BOUNDS, },);
        const b = unknownClusterPosition({ index: 2, bounds: BOUNDS, },);
        expect(a,).not.toEqual(b,);
      },
    },),
    //endregion unknownClusterPosition

    //region probeFillColor
    it({
      name: 'probeFillColor returns full alpha for visible probes',
      fn: async () => {
        const rgba = probeFillColor({
          probe: KNOWN,
          state: STATE,
          bounds: BOUNDS,
          isVisible: true,
        },);
        expect(rgba[3],).toBe(ALPHA_VISIBLE,);
      },
    },),

    it({
      name: 'probeFillColor returns ~5% alpha for filtered-out probes',
      fn: async () => {
        const rgba = probeFillColor({
          probe: KNOWN,
          state: STATE,
          bounds: BOUNDS,
          isVisible: false,
        },);
        expect(rgba[3],).toBe(ALPHA_FILTERED,);
      },
    },),

    it({
      name: 'probeFillColor returns grey for unknown colour dim',
      fn: async () => {
        const rgba = probeFillColor({
          probe: UNKNOWN,
          state: STATE,
          bounds: BOUNDS,
          isVisible: true,
        },);
        expect(rgba[0],).toBe(COLOR_UNKNOWN_GREY,);
        expect(rgba[1],).toBe(COLOR_UNKNOWN_GREY,);
        expect(rgba[2],).toBe(COLOR_UNKNOWN_GREY,);
      },
    },),

    it({
      name: 'probeFillColor red↔green ramp matches the colour-channel value',
      fn: async () => {
        const lowTs: PackageProbe = { ...KNOWN, tsRatioOrNull: 0, };
        const highTs: PackageProbe = { ...KNOWN, tsRatioOrNull: 1, };
        const low = probeFillColor({
          probe: lowTs,
          state: STATE,
          bounds: BOUNDS,
          isVisible: true,
        },);
        const high = probeFillColor({
          probe: highTs,
          state: STATE,
          bounds: BOUNDS,
          isVisible: true,
        },);
        expect(low[0],).toBeGreaterThan(low[1],);
        expect(high[1],).toBeGreaterThan(high[0],);
      },
    },),
    //endregion probeFillColor

    //region probeRadius
    it({
      name: 'probeRadius lies between 3 and 30 pixels for in-bounds values',
      fn: async () => {
        const r = probeRadius({
          probe: KNOWN,
          state: STATE,
          bounds: BOUNDS,
        },);
        expect(r,).toBeGreaterThanOrEqual(RADIUS_MIN_PX,);
        expect(r,).toBeLessThanOrEqual(RADIUS_MAX_PX,);
      },
    },),

    it({
      name: 'probeRadius falls back to the minimum when size dim is unknown',
      fn: async () => {
        const orphaned: PackageProbe = {
          ...KNOWN,
          weeklyDownloads: 0,
        };
        // logDownloads with weeklyDownloads=0 floors to log10(1)=0; with
        // BOUNDS.size === [0,1] the normalised result is 0, so r === 3.
        const r = probeRadius({
          probe: orphaned,
          state: STATE,
          bounds: BOUNDS,
        },);
        expect(r,).toBe(3,);
      },
    },),
    //endregion probeRadius

    //region probeIsFilled
    it({
      name: 'probeIsFilled is true for leaves under the default shape mapping',
      fn: async () => {
        // isLeaf=true → isLeafNumeric=1; SHAPE_FILLED_THRESHOLD = 0.5;
        // `value >= threshold` so leaves render filled / as spheres.
        expect(probeIsFilled({ probe: KNOWN, state: STATE, },),).toBe(true,);
      },
    },),

    it({
      name: 'probeIsFilled is false for non-leaves under the default shape mapping',
      fn: async () => {
        // isLeafNumeric=0 for non-leaves; 0 < 0.5 → hollow / octahedron.
        expect(probeIsFilled({ probe: NON_LEAF, state: STATE, },),).toBe(false,);
      },
    },),

    it({
      name: 'probeIsFilled defaults to hollow when shape dim is unknown',
      fn: async () => {
        const shapelessState = {
          ...STATE,
          dimMapping: { ...STATE.dimMapping, shape: 'tsRatio' as const, },
        };
        expect(probeIsFilled({ probe: UNKNOWN, state: shapelessState, },),).toBe(false,);
      },
    },),
    //endregion probeIsFilled

    //region partitionProbes
    it({
      name: 'partitionProbes puts a leaf in the leaf bucket and a non-leaf in the non-leaf bucket',
      fn: async () => {
        const buckets = partitionProbes({ probes: PROBES, state: STATE, },);
        expect(buckets.leaf.map(function key({ probe, }) {
          return probe.catalogKey;
        },),).toEqual([KNOWN.catalogKey,],);
        expect(buckets.nonLeaf.map(function key({ probe, }) {
          return probe.catalogKey;
        },),).toEqual([NON_LEAF.catalogKey,],);
        expect(buckets.unknown.map(function key({ probe, }) {
          return probe.catalogKey;
        },),).toEqual([UNKNOWN.catalogKey,],);
      },
    },),
    //endregion partitionProbes

    //region Layers behind each display toggle
    it({
      name: 'each display toggle takes out layers of its own and leaves every other layer',
      fn: async () => {
        using _fakeDocument = documentWithFakeCanvases();
        const everyLayer = layerIdsWithout([],);
        /**
         Layers each switched-off toggle takes out of the full scene.
         */
        const takenOut = DISPLAY_SWITCHES.map(function withoutOne(toggle,): readonly string[] {
          const left = layerIdsWithout([toggle,],);
          expect(left.filter(function isNew(id,): boolean {
            return !everyLayer.includes(id,);
          },),).toEqual([],);
          return everyLayer.filter(function isGone(id,): boolean {
            return !left.includes(id,);
          },);
        },);
        for (const gone of takenOut)
          expect(gone.length,).toBeGreaterThan(0,);
        expect(new Set(takenOut.flat(),).size,).toBe(takenOut.flat().length,);
        /**
         Layers left when every toggle is off at once.
         */
        const bare = layerIdsWithout(DISPLAY_SWITCHES,);
        expect(bare,).toEqual(everyLayer.filter(function belongsToNoToggle(id,): boolean {
          return !takenOut.flat().includes(id,);
        },),);
      },
    },),
    //endregion Layers behind each display toggle
  ],
},);
