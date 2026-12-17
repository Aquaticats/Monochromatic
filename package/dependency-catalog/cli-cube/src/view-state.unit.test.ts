/**
 Regression coverage for the initial deck.gl camera.
 
 The catalog's spatial coordinates are log-scale world units, and OrbitView
 maps one world unit to one pixel at zoom 0. Without fitting the initial
 target and zoom to the spatial bounds, the whole scatter collapses into a
 few pixels around the canvas centre and only axis text is visible.
 
 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  computeRangeExtent,
  defaultState,
  INITIAL_VIEW_FIT_PIXELS,
  type PackageProbe,
} from '../dist/final/node/range-verification.mjs';

/**
 Two probes spanning the default x, y and z dimensions so the fitted camera
 has a non-degenerate target and zoom to check.
 */
const PROBES: readonly PackageProbe[] = [
  {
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
    tsRatioOrNull: 0.99,
    sourceBytesOrNull: 200_000,
    daysSinceLastCommitOrNull: 14,
    repositoryUrlOrNull: 'https://github.com/preactjs/preact',
    isMonorepoHoused: false,
  },
  {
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
    isMonorepoHoused: false,
  },
];

await describe({
  name: 'view-state',
  children: [
    it({
      name: 'defaultState centres the camera on the spatial bounds',
      fn: async () => {
        const state = defaultState({ probes: PROBES, },);
        const x = computeRangeExtent({ probes: PROBES, dim: 'logSourceBytes', },);
        const y = computeRangeExtent({ probes: PROBES, dim: 'logDaysStale', },);
        const z = computeRangeExtent({ probes: PROBES, dim: 'logInstallSize', },);
        expect(state.viewState.target[0],).toBeCloseTo((x[0] + x[1]) / 2, 6,);
        expect(state.viewState.target[1],).toBeCloseTo((y[0] + y[1]) / 2, 6,);
        expect(state.viewState.target[2],).toBeCloseTo((z[0] + z[1]) / 2, 6,);
      },
    },),

    it({
      name: 'defaultState zooms the spatial diagonal into the initial fit span',
      fn: async () => {
        const state = defaultState({ probes: PROBES, },);
        const x = computeRangeExtent({ probes: PROBES, dim: 'logSourceBytes', },);
        const y = computeRangeExtent({ probes: PROBES, dim: 'logDaysStale', },);
        const z = computeRangeExtent({ probes: PROBES, dim: 'logInstallSize', },);
        const diagonal = Math.hypot(x[1] - x[0], y[1] - y[0], z[1] - z[0],);
        expect(state.viewState.zoom,).toBeCloseTo(
          Math.log2(INITIAL_VIEW_FIT_PIXELS / diagonal),
          6,
        );
        expect(state.viewState.zoom,).toBeGreaterThan(0,);
      },
    },),

    it({
      name: 'defaultState keeps a finite camera when no probe carries spatial data',
      fn: async () => {
        const state = defaultState({ probes: [], },);
        expect(Number.isFinite(state.viewState.zoom,),).toBe(true,);
        expect(state.viewState.target.every(function isFiniteCoordinate(value,): boolean {
          return Number.isFinite(value,);
        },),).toBe(true,);
      },
    },),
  ],
},);
