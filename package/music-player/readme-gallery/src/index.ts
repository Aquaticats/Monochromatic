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
  OTHER_CHROMA,
  OTHER_SPEEDS,
  OTHER_TUNINGS,
  QUALITY_LADDER,
  REFERENCE_CELL,
  settingsName,
  SSIMULACRA2_THRESHOLD,
  type AvifSettings,
  type ChromaSubsampling,
  type Measurement,
  type Tuning,
} from './avif-settings.ts';
export {
  renderCaptureList,
  type ListedImage,
  type CaptureRunSummary,
} from './capture-list.ts';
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
export {
  narrowSteps,
  playingSteps,
  seekClick,
  templateNoneSteps,
  twoPaneSteps,
  type CaptureStep,
} from './capture-steps.ts';
export {
  SHAPES,
  SHAPE_NAMES,
  type ShapeName,
} from './window-shapes.ts';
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
