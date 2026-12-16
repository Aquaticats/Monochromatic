/**
 Tests for the per-probe texture cache.
 
 The cache is keyed by `(catalogKey, rgba, shape, withName)` and the rgba
 value changes whenever the colour dimension or its scene bounds change.
 Building glyphs for a new colour generation must release the canvases of
 the previous generation instead of retaining every generation forever.
 
 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  buildLeafScatterLayer,
  defaultState,
  type PackageProbe,
} from '../dist/final/node/exports-for-built-artifact-tests.mjs';

/**
 Minimal Canvas2D context covering every method the texture painter calls.
 */
const FAKE_CONTEXT = {
  fillStyle: '',
  font: '',
  textAlign: '',
  textBaseline: '',
  lineJoin: '',
  strokeStyle: '',
  lineWidth: 0,
  fillRect: function fillRect() {},
  strokeText: function strokeText() {},
  fillText: function fillText() {},
  measureText: function measureText() {
    return { width: 10, };
  },
  save: function save() {},
  restore: function restore() {},
  translate: function translate() {},
  rotate: function rotate() {},
};

/**
 Minimal canvas object handed back by the stubbed `document.createElement`.
 */
type FakeCanvas = {
  width: number;
  height: number;
  getContext: (kind: string,) => typeof FAKE_CONTEXT;
};

/**
 Creates a canvas stand-in whose context is {@link FAKE_CONTEXT}.
 
 @returns Fake canvas object.
 */
function makeFakeCanvas(): FakeCanvas {
  return {
    width: 0,
    height: 0,
    getContext: function getContext() {
      return FAKE_CONTEXT;
    },
  };
}

const PROBES: readonly PackageProbe[] = [
  {
    catalogKey: 'leaf-a',
    npmName: 'leaf-a',
    resolvedVersion: '1.0.0',
    isLeaf: true,
    weeklyDownloads: 20,
    installSizeBytes: 100,
    packageAgeDays: 10,
    licenseClass: 'permissive',
    runtimeDepCount: 0,
    transitiveDepCount: 0,
    tsRatioOrNull: 0.9,
    sourceBytesOrNull: 100,
    daysSinceLastCommitOrNull: 10,
    repositoryUrlOrNull: 'https://github.com/example/leaf-a',
    isMonorepoHoused: false,
  },
  {
    catalogKey: 'leaf-b',
    npmName: 'leaf-b',
    resolvedVersion: '1.0.0',
    isLeaf: true,
    weeklyDownloads: 10,
    installSizeBytes: 200,
    packageAgeDays: 20,
    licenseClass: 'permissive',
    runtimeDepCount: 1,
    transitiveDepCount: 0,
    tsRatioOrNull: 0.1,
    sourceBytesOrNull: 200,
    daysSinceLastCommitOrNull: 20,
    repositoryUrlOrNull: 'https://github.com/example/leaf-b',
    isMonorepoHoused: false,
  },
];

/**
 Bounds covering every channel of the two fixture probes.
 */
const BOUNDS_A = {
  x: [0, 2,],
  y: [0, 2,],
  z: [0, 2,],
  color: [0, 1,],
  shape: [0, 1,],
  size: [0, 2,],
} as const;

/**
 Bounds for the second colour generation, covering the runtime-dep dim.
 */
const BOUNDS_B = {
  ...BOUNDS_A,
  color: [0, 1,],
} as const;

const STATE_A = defaultState({ probes: PROBES, },);

const STATE_B = {
  ...STATE_A,
  dimMapping: {
    ...STATE_A.dimMapping,
    color: 'runtimeDepCount' as const,
  },
};

await describe({
  name: 'probe texture cache',
  children: [
    it({
      name: 'releases the previous colour generation when the colour mapping changes',
      fn: async () => {
        /**
         Original document descriptor, restored when the fake document leaves scope.
         */
        const originalDocument = Object.getOwnPropertyDescriptor(globalThis, 'document',);
        /**
         Number of canvases the stub has handed out so far.
         */
        let createdCanvases = 0;
        using restore = {
          [Symbol.dispose](): void {
            if (originalDocument === undefined)
              Reflect.deleteProperty(globalThis, 'document',);
            else
              Object.defineProperty(globalThis, 'document', originalDocument,);
          },
        };
        Object.defineProperty(globalThis, 'document', {
          configurable: true,
          value: {
            createElement: function createElement() {
              createdCanvases += 1;
              return makeFakeCanvas();
            },
          },
        },);

        /**
         Indices visible to the scatter factory; every fixture probe stays visible.
         */
        const visibleIndices = new Set([...PROBES.keys(),],);

        buildLeafScatterLayer({
          probes: PROBES,
          state: STATE_A,
          bounds: BOUNDS_A,
          visibleIndices,
        },);
        expect(createdCanvases,).toBe(PROBES.length,);

        buildLeafScatterLayer({
          probes: PROBES,
          state: STATE_A,
          bounds: BOUNDS_A,
          visibleIndices,
        },);
        expect(createdCanvases,).toBe(PROBES.length,);

        buildLeafScatterLayer({
          probes: PROBES,
          state: STATE_B,
          bounds: BOUNDS_B,
          visibleIndices,
        },);
        expect(createdCanvases,).toBe(PROBES.length * 2,);

        /**
         Canvases created before returning to the first colour generation.
         */
        const createdBeforeReturn = createdCanvases;
        buildLeafScatterLayer({
          probes: PROBES,
          state: STATE_A,
          bounds: BOUNDS_A,
          visibleIndices,
        },);
        expect(createdCanvases,).toBeGreaterThan(createdBeforeReturn,);
      },
    },),
  ],
},);
