/**
 Library entry for README terminal recording pictures.
 
 Files in dependency order: errors, themes, HTML text, snippet, cast input,
 asg invocation, image build, and the command. The package's command is
 `readme-images`; unit tests import this source entry because the package
 ships no build artifact.
 
 @module
 */

export {
  ASG_CONTAINER_BOUNDS,
  ASG_IMAGE,
  renderAsgSvg,
  type ProgramResult,
  type ProgramRunner,
  type RunProgramInput,
} from './asg.ts';
export {
  buildReadmeImages,
  type BuiltReadmeImages,
} from './build-images.ts';
export {
  findRepositoryRoot,
  parseStillTime,
  readCastInput,
  resolveCastPath,
  type CastInput,
} from './cast-input.ts';
export {
  main,
  USAGE,
  type TextWriter,
} from './cli.ts';
export {
  ReadmeImagesError,
} from './errors.ts';
export {
  escapeHtmlAttribute,
  normalizeDescription,
} from './html-text.ts';
export {
  pictureFileNames,
  PLAYER_PAGE_URL,
  renderReadmePictureSnippet,
  svgDimensions,
  type PictureFileNames,
} from './snippet.ts';
export {
  checkedTheme,
  contrastRatio,
  MINIMUM_CONTRAST_RATIO,
  parseHexColor,
  relativeLuminance,
  THEME_ARGUMENT_COLOR_COUNT,
  THEME_NAMES,
  THEMES,
  type Theme,
  type ThemeName,
} from './themes.ts';
