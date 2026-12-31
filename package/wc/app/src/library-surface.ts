/**
 Built Node entry the unit tests import.

 The test harness loads the artifact this package builds rather than sibling
 source, so this module re-exports exactly the behavior the tests drive.
 `rolldown.node.config.ts` builds it to `dist/final/node/index.mjs`.

 @module
 */

/**
 Text-statistics analysis and frequency computation.

 @internal
 */
export { analyzeText, } from './stat/analyze.ts';
export { computeFrequency, } from './stat/frequency.ts';
export type {
  FrequencyEntry,
  TextStats,
} from './stat/types.ts';

/**
 Text-tokenization primitives.

 @internal
 */
export {
  computeMaxLength,
  countBytes,
  countGraphemes,
  isBlankLine,
  splitGraphemes,
  splitLines,
  splitParagraphs,
  splitSentences,
  splitWords,
} from './stat/tokenize.ts';

/**
 Build-time favicon SVG and PNG rendering.

 @internal
 */
export {
  FAVICON_PNG_FILE,
  FAVICON_SIZE,
  FAVICON_SVG_FILE,
  renderFaviconPng,
  renderFaviconSvg,
} from './favicon.ts';

/**
 Complete HTML document assembly and Frequency column labels.

 @internal
 */
export {
  FREQUENCY_COLUMN_LABELS,
  renderPage,
} from './page.ts';

/**
 Stat-tile markup and definitions.

 @internal
 */
export {
  renderStatsSection,
  STAT_TILES,
} from './page-stats.ts';

/**
 Complete stylesheet assembly.

 @internal
 */
export { renderStyles, } from './styles.ts';

/**
 Light and dark color-scheme stylesheet fragments.

 @internal
 */
export {
  renderDarkColors,
  renderRootColors,
} from './styles-colors.ts';
