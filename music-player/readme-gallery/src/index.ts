/**
 Building the invented gallery library, searching the AVIF settings of a capture, and the arithmetic that decides how
 wide each image is captured and shown. The command is `music-player-readme-gallery`; this entry exposes the pieces the
 unit tests cover.

 @example
 ```ts
 import { captureScale, } from '@monochromatic-dev/music-player-readme-gallery/ts';

 captureScale({ widthCss: 1012, },); // 3
 ```

 @packageDocumentation
 */

export { selectedGalleryNames, } from './selected-gallery-names.ts';
export {
  createConcurrencyGate,
  defaultAvifConcurrency,
  MEM_AVAILABLE_MISSING,
  MEMORY_PER_SLOT_BYTES,
  parseMemAvailableBytes,
  sortByPixelAreaDesc,
  type ConcurrencyRunner,
} from './avif-concurrency-limit.ts';
export {
  parseScore,
  type AvifTools,
} from './avif-measure.ts';
export {
  firstPhaseCandidates,
  secondPhaseCandidates,
  searchSettings,
  type SearchReport,
} from './avif-search.ts';
export {
  avifencArguments,
  avifFileName,
  chooseSettings,
  describeMeasurement,
  LOSSLESS,
  QUALITY_LADDER,
  REFERENCE_CELL,
  settingsName,
  SSIMULACRA2_THRESHOLD,
  WIDENING_CELLS,
  type AvifSettings,
  type ChromaSubsampling,
  type LossyCell,
  type Measurement,
  type Tuning,
} from './avif-settings.ts';
export {
  renderCaptureList,
  setupHeading,
  shapeHeading,
  type CaptureRunSummary,
  type CaptureSection,
  type ListedAndroidImage,
  type ListedImage,
} from './capture-list.ts';
export {
  wrapAtSemanticLineBreaks,
  writeCapturesDocument,
} from './captures-document.ts';
export {
  ACCENT_ROW,
  captureScale,
  COLUMN_PIXELS,
  DEFAULT_ACCENT,
  displayWidthCss,
  IMAGE_PIXELS_PER_DISPLAYED_PIXEL,
  imageName,
  isColumnWide,
  MAX_RENDER_SCALE,
  pixelWidth,
  README_COLUMN_PX,
  SCHEMES,
  stateConditionHolds,
  SWEEP_FINISHED_MARKER,
  VIEWS,
  type Scheme,
  type ViewName,
} from './capture-plan.ts';
export {
  expectedImages,
  imagesNeedingDisplayWidth,
  SESSIONS,
  type CaptureSession,
  type ExpectedImage,
} from './capture-sessions.ts';
export { pausedSteps, } from './capture-step-deck.ts';
export {
  trackMessageSteps,
  trashSteps,
} from './capture-step-notices.ts';
export {
  searchNoneSteps,
  settingsAndLicensesSteps,
} from './capture-step-pages.ts';
export { playingSteps, } from './capture-step-playing.ts';
export {
  emptyLibrarySteps,
  narrowSteps,
  templateNoneSteps,
  twoPaneSteps,
} from './capture-step-sessions.ts';
export type { CaptureStep, } from './capture-steps.ts';
export {
  SHAPES,
  SHAPE_NAMES,
  type ShapeName,
} from './window-shapes.ts';
export {
  ANDROID_AVDS,
  ANDROID_SETUPS,
  SETUPS,
  COVER_LAYOUT_MAX_WIDTH_DP,
  usesCoverLayout,
  type AndroidAvd,
  type AndroidDevice,
  type AndroidSetup,
  type AndroidSetupName,
  type DisplayName,
} from './android/setups.ts';
export {
  ANDROID_VIEWS,
  description,
  descriptionContaining,
  descriptionPrefix,
  LABEL_WAIT_MS,
  PICKER_ONLY_FOLDER,
  PLAY_FOLDER,
  PLAY_TRACK,
  SEARCH_QUERY,
  searchSteps,
  seekSteps,
  SEEK_FRACTION,
  text,
  textContaining,
  type AndroidStep,
  type AndroidViewName,
  type LabelMatch,
} from './android/steps.ts';
export {
  mainDeviceSteps,
  permissionsSteps,
  playerAndSearchSteps,
  playerSearchAndDeckOpenedSteps,
  settingsSteps,
} from './android/steps-views.ts';
export {
  ANDROID_LIBRARIES,
  androidImageName,
  ANDROID_SESSIONS,
  expectedAndroidImages,
  MAIN_DEVICE_SETUP,
  sessionsOfAvd,
  sessionsOfDevice,
  type AndroidImage,
  type AndroidLibrary,
  type AndroidSession,
} from './android/sessions.ts';
export { labelMatches, } from './android/labels.ts';
export {
  appContentRect,
  cropGeometry,
  parseInsetsState,
  type InsetsState,
  type PixelRect,
} from './android/insets.ts';
export {
  parsePng,
  readPngFacts,
  type PngFacts,
} from './png.ts';
export {
  missingPrograms,
  PROGRAMS,
} from './programs.ts';
export {
  buildLibrary,
  galleryEntries,
  looseOnlyEntries,
  toneArguments,
  volumeFilter,
} from './library.ts';
export {
  FULL_SCALE_SINE_TRUE_PEAK_DB,
  GALLERY_FOLDERS,
  GALLERY_LOOSE_TRACKS,
  LIBRARY_ROOT_NAME,
  LONGEST_FOLDER_NAME,
  LONGEST_TRACK_TITLE,
  LOOSE_ONLY_TRACKS,
  SAMPLE_RATE,
  SHORTEST_NAME,
  SHORTEST_TRACK_TITLE,
  TRACK_EXTENSION,
  type GalleryEntry,
  type GalleryFolder,
  type GalleryTrack,
} from './library-spec.data.ts';
