/**
 Four README picture file names, SVG dimension reading and the GitHub
 Markdown snippet that selects one picture by motion and color scheme.
 
 @module
 */

import {
  ReadmeImagesError,
} from './errors.ts';
import {
  escapeHtmlAttribute,
} from './html-text.ts';

/**
 Base URL of the repository's hosted terminal recording player page.
 */
export const PLAYER_PAGE_URL = 'https://aquaticats.github.io/Monochromatic/';

/**
 Query parameter the player page reads the recording path from.
 */
const RECORDING_QUERY_PARAMETER = 'recording';

/**
 Folder holding README pictures inside a package.
 */
const README_PICTURE_FOLDER = 'asset/readme';

/**
 Media query condition for the user's reduced-motion preference.
 */
const REDUCED_MOTION_MEDIA = '(prefers-reduced-motion: reduce)';

/**
 Media query condition for the user's dark color scheme.
 */
const DARK_SCHEME_MEDIA = '(prefers-color-scheme: dark)';

/**
 File name suffix of every generated picture.
 */
const PICTURE_SUFFIX = '.svg';

/**
 The four picture files generated for one recording.
 */
export type PictureFileNames = {
  /**
   Animated light picture.
   */
  readonly animatedLight: string;
  /**
   Animated dark picture.
   */
  readonly animatedDark: string;
  /**
   Still light picture.
   */
  readonly stillLight: string;
  /**
   Still dark picture.
   */
  readonly stillDark: string;
};

/**
 Builds the four picture file names for one cast stem.
 
 @param stem - cast file name without `.cast`
 
 @returns the four file names
 
 @example
 ```ts
 pictureFileNames('demo').stillLight; // 'demo-still-light.svg'
 ```
 */
export function pictureFileNames(stem: string,): PictureFileNames {
  return {
    animatedLight: `${stem}-animated-light${PICTURE_SUFFIX}`,
    animatedDark: `${stem}-animated-dark${PICTURE_SUFFIX}`,
    stillLight: `${stem}-still-light${PICTURE_SUFFIX}`,
    stillDark: `${stem}-still-dark${PICTURE_SUFFIX}`,
  };
}

/**
 Reads one positive integer attribute from the root SVG tag.
 
 @param tag - opening `<svg ...>` tag
 
 @param name - attribute name
 
 @returns positive integer attribute value
 
 @throws ReadmeImagesError when the attribute is absent or not a positive integer
 */
function positiveIntegerAttribute({
  tag,
  name,
}: {
  readonly tag: string;
  readonly name: string;
},): number {
  /**
   Attribute marker including the opening quote.
   */
  const marker = `${name}="`;
  /**
   Position of the marker in the root tag.
   */
  const markerAt = tag.indexOf(marker,);
  if (markerAt === (-1)) {
    throw new ReadmeImagesError({
      detail: `the asg SVG root has no ${name} attribute`,
    },);
  }
  /**
   First character of the attribute value.
   */
  const valueStart = markerAt + marker.length;
  /**
   Closing quote of the attribute value.
   */
  const valueEnd = tag.indexOf(
    '"',
    valueStart,
  );
  if (valueEnd === (-1)) {
    throw new ReadmeImagesError({
      detail: `the asg SVG root's ${name} attribute is unterminated`,
    },);
  }
  /**
   Raw attribute value text.
   */
  const text = tag.slice(
    valueStart,
    valueEnd,
  );
  /**
   Parsed number.
   */
  const value = Number(text,);
  if ((!Number.isInteger(value,)) || (value <= 0)) {
    throw new ReadmeImagesError({
      detail: `the asg SVG root's ${name} attribute "${text}" is not a positive integer`,
    },);
  }
  return value;
}

/**
 Reads the pixel width and height from asg's root SVG tag.
 
 @param svg - complete SVG text
 
 @returns positive integer width and height
 
 @throws ReadmeImagesError when the root tag lacks a valid size
 
 @example
 ```ts
 svgDimensions('<svg width="240" height="66"></svg>'); // { width: 240, height: 66 }
 ```
 */
export function svgDimensions(svg: string,): {
  readonly width: number;
  readonly height: number;
} {
  /**
   End of the opening root SVG tag.
   */
  const tagEnd = svg.indexOf('>',);
  if ((!svg.startsWith('<svg',)) || (tagEnd === (-1))) {
    throw new ReadmeImagesError({
      detail: 'the asg output has no root svg tag',
    },);
  }
  /**
   Opening root SVG tag text.
   */
  const tag = svg.slice(
    0,
    tagEnd + 1,
  );
  return {
    width: positiveIntegerAttribute({
      tag,
      name: 'width',
    },),
    height: positiveIntegerAttribute({
      tag,
      name: 'height',
    },),
  };
}

/**
 Builds the README snippet for one recording.
 
 The order of the three sources makes a reduced-motion reader see a still
 picture in either color scheme and another reader see the animated one.
 Every picture links to the player page at this repository's hosted URL,
 and the image carries pinned dimensions so the page does not jump while
 the picture loads.
 
 @param castPath - repository path of the `.cast` file
 
 @param stem - cast file name without `.cast`
 
 @param altText - normalized text saying what the recording shows
 
 @param width - picture width in pixels
 
 @param height - picture height in pixels
 
 @returns HTML snippet for the package README
 
 @example
 ```ts
 renderReadmePictureSnippet({
   castPath: 'package/example/cli/asset/readme/demo.cast',
   stem: 'demo',
   altText: 'Running the example command',
   width: 800,
   height: 400,
 });
 ```
 */
export function renderReadmePictureSnippet({
  castPath,
  stem,
  altText,
  width,
  height,
}: {
  readonly castPath: string;
  readonly stem: string;
  readonly altText: string;
  readonly width: number;
  readonly height: number;
},): string {
  /**
   The four generated file names.
   */
  const files = pictureFileNames(stem,);
  /**
   Reader link to the hosted player page for this recording.
   */
  const playerHref = `${PLAYER_PAGE_URL}?${RECORDING_QUERY_PARAMETER}=${castPath}`;
  /**
   Picture path fragment before each generated file name.
   */
  const pictureDirectory = `${README_PICTURE_FOLDER}/`;
  /**
   Alternative text escaped for the double-quoted attribute.
   */
  const escapedAlt = escapeHtmlAttribute(altText,);
  return [
    `<a href="${escapeHtmlAttribute(playerHref,)}">`,
    '<picture>',
    `<source media="${REDUCED_MOTION_MEDIA} and ${DARK_SCHEME_MEDIA}" srcset="${pictureDirectory}${files.stillDark}">`,
    `<source media="${DARK_SCHEME_MEDIA}" srcset="${pictureDirectory}${files.animatedDark}">`,
    `<source media="${REDUCED_MOTION_MEDIA}" srcset="${pictureDirectory}${files.stillLight}">`,
    `<img src="${pictureDirectory}${files.animatedLight}" width="${String(width,)}" height="${String(height,)}" alt="${escapedAlt}">`,
    '</picture>',
    '</a>',
  ].join('\n',);
}
