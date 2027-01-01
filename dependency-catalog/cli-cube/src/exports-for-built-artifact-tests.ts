/**
 The symbols this package's unit tests reach through built output.

 The package's normal library entry (`src/index.ts`) exposes only the
 consumer API, while the unit tests exercise parser helpers, the scene
 accessors, the cache and texture internals. This second entry exists so
 every test imports the artifact the package builds, never sibling source,
 as `test-import/require-eventual-artifact` requires.

 Nothing in this package imports it and no consumer needs it: these exports
 are internal to the test suite and are not part of the package API.

 @module
 */

//region Catalog, cache and probe entry points

/**
 Cache sentinel and constructor used by the cache and probe tests.

 @internal
 */
export {
  CACHE_MISS,
  createCache,
} from './cache.ts';

/**
 Catalog entry type used by probe fixtures.

 @internal
 */
export type { CatalogEntry, } from './catalog.ts';

/**
 Probe orchestrator and its shared types.

 @internal
 */
export {
  probeAll,
} from './probe.ts';
export type {
  LicenseClass,
  PackageProbe,
  UnknownReason,
} from './probe.ts';

/**
 Transitive walk and network fetch cap used by the transitive bound test.

 @internal
 */
export {
  probeTransitive,
} from './probe-transitive.ts';
export {
  PROBE_FETCH_CONCURRENCY,
} from './probe-fields.ts';

/**
 Repository and licence parser helpers used by the parser tests.

 @internal
 */
export {
  classifyLicense,
  parseRepository,
  REPO_UNPARSEABLE,
  resolveVersion,
  VERSION_UNRESOLVED,
} from './probe-fields.ts';
export type {
  NpmPackage,
  NpmVersion,
  RepositoryInfo,
} from './probe-field-types.ts';

//endregion Catalog, cache and probe entry points

//region Control panel, state and filter helpers

/**
 Control panel renderer and channel constants used by the control tests.

 @internal
 */
export {
  CHANNEL_KEYS,
  renderControls,
} from './render-controls.ts';

/**
 State codec and default-state helpers used by the state tests.

 @internal
 */
export {
  decodeState,
  defaultState,
  encodeState,
  readStateFromHash,
  STATE_INVALID,
  TOGGLE_KEYS,
  writeStateToHash,
} from './script/state.ts';
export type { AppState, } from './script/state.ts';

/**
 Filter and dimension extractors used by the filter tests.

 @internal
 */
export {
  computeVisibleIndices,
  DERIVED_BOOL_UNKNOWN,
  derivedBool,
  DIM_UNKNOWN,
  extractDim,
  searchMatches,
} from './script/filter.ts';
export type {
  DimMapping,
  RangeState,
  ToggleState,
} from './script/filter.ts';

/**
 OKLCH colour conversion helpers used by the colour tests.

 @internal
 */
export {
  oklchLerpToSrgb,
  oklchToSrgb,
  RGB_MAX,
} from './oklch.ts';

//endregion Control panel, state and filter helpers

//region HTML report entry point

/**
 HTML report composer exercised by the report tests.

 @internal
 */
export { renderHtml, } from './render-html.ts';

//endregion HTML report entry point

//region Scene accessors, geometries and layer factories

/**
 Per-probe accessors exercised by the accessor tests.

 @internal
 */
export {
  ALPHA_FILTERED,
  ALPHA_VISIBLE,
  COLOR_UNKNOWN_GREY,
  POSITION_UNKNOWN,
  probeFillColor,
  probeIsFilled,
  probePosition,
  probeRadius,
  RADIUS_MAX_PX,
  RADIUS_MIN_PX,
  unknownClusterPosition,
} from './deck-accessors.ts';

/**
 Probe partitioning and name-bake selection used by the scatter tests.

 @internal
 */
export {
  computeNameBakeSet,
  partitionProbes,
} from './deck-scatter-helpers.ts';

/**
 Scene layer factories and geometry helpers used by the layer tests.

 @internal
 */
export {
  buildLeafScatterLayer,
  buildNonLeafScatterLayer,
  buildUnknownClusterLayer,
} from './deck-scatter.ts';
export {
  buildAxisArrowheadLayers,
  buildAxisShaftLayer,
  computeAxisGeometry,
} from './deck-layers.ts';

/**
 Scene assembly and channel bounds exercised by the display-toggle test.

 @internal
 */
export {
  buildLayers,
  computeSceneBounds,
} from './deck-config.ts';

/**
 Texture factory and cache controls exercised by the texture tests.

 @internal
 */
export {
  beginTextureCacheGeneration,
  makeProbeTexture,
} from './deck-textures.ts';

//endregion Scene accessors, geometries and layer factories
