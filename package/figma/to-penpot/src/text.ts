/**
 Figma text node to Penpot text-content tree conversion.
 
 @module figma-to-penpot-text
 */

import { DEFAULT_FONT_SIZE, } from './constants.ts';
import {
  collectPaints,
  figmaPaintToFill,
} from './paint.ts';
import {
  enumMember,
  type FigmaRecord,
  isRecord,
  numberOr,
  stringOr,
} from './read.ts';
import type { PenpotFill, } from './types.ts';

/**
 Default font family when the Figma node names none.
 */
const DEFAULT_FONT_FAMILY = 'Source Sans 3';

/**
 Default font weight string when the Figma node carries none.
 */
const DEFAULT_FONT_WEIGHT = '400';

/**
 Penpot bundled font id paired with the default family.
 */
const DEFAULT_FONT_ID = 'sourcesanspro';

/**
 Prefix Penpot gives every Google Fonts catalogue id.
 */
const GOOGLE_FONT_ID_PREFIX = 'gfont-';

/**
 Penpot textAlign value for each Figma TextAlignHorizontal member.
 */
const TEXT_ALIGN_BY_FIGMA_MEMBER: Readonly<Record<string, string>> = {
  LEFT: 'left',
  RIGHT: 'right',
  CENTER: 'center',
  JUSTIFIED: 'justify',
};

/**
 Test whether a lowercased character belongs in a font id slug.
 
 @param character - one lowercased character
 
 @returns whether character is an ASCII letter or digit
 
 @example
 ```ts
 isFontSlugCharacter('a'); // true
 ```
 */
function isFontSlugCharacter(character: string,): boolean {
  return ((character >= 'a') && (character <= 'z'))
    || ((character >= '0') && (character <= '9'));
}

/**
 Turn a font family name into Penpot's gfont slug.
 
 @param family - Figma font family name
 
 @returns lowercased hyphen-separated slug, empty when no ASCII letter or digit remains
 
 @example
 ```ts
 slugFontFamily('Work Sans'); // "work-sans"
 ```
 */
function slugFontFamily(family: string,): string {
  /**
   Slug characters accumulated from each retained letter or digit.
   */
  const slugCharacters: string[] = [];
  /**
   Whether a skipped separator should precede the next retained character.
   */
  const pendingSeparator = { value: false, };
  for (const character of family.toLowerCase()) {
    if (isFontSlugCharacter(character,)) {
      if (pendingSeparator.value && (slugCharacters.length > 0))
        slugCharacters.push('-',);
      slugCharacters.push(character,);
      pendingSeparator.value = false;
    }
    else {
      pendingSeparator.value = true;
    }
  }
  return slugCharacters.join('');
}

/**
 Read the Figma font family across both decoded and fixture fontName shapes.
 
 Parsed Figma files carry a `FontName` struct with a `family` field; older
 fixtures use a bare family string.
 
 @param nc - Figma text NodeChange record
 
 @returns font family, or the default family when absent
 
 @example
 ```ts
 const family = fontFamilyOf(nc);
 ```
 */
function fontFamilyOf(nc: FigmaRecord,): string {
  /**
   Figma font name, a struct with family/style in parsed files or a bare string.
   */
  const { fontName, } = nc;
  if (isRecord(fontName,)) {
    return stringOr({
      value: fontName.family,
      fallback: DEFAULT_FONT_FAMILY,
    },);
  }
  return stringOr({
    value: fontName,
    fallback: DEFAULT_FONT_FAMILY,
  },);
}

/**
 Resolve Penpot's font id for a font family.
 
 The default family keeps Penpot's bundled Source Sans Pro id; every other
 family maps to a Google Fonts catalogue id built from its slug.
 
 @param family - resolved Figma font family
 
 @returns Penpot fontId string
 
 @example
 ```ts
 fontIdOf('Inter'); // "gfont-inter"
 ```
 */
function fontIdOf(family: string,): string {
  if (family === DEFAULT_FONT_FAMILY)
    return DEFAULT_FONT_ID;
  /**
   Google Fonts slug derived from the family name.
   */
  const slug = slugFontFamily(family,);
  return slug === '' ? DEFAULT_FONT_ID : `${GOOGLE_FONT_ID_PREFIX}${
    slug
  }`;
}

/**
 Map Figma's horizontal text alignment onto Penpot's textAlign value.
 
 @param nc - Figma text NodeChange record
 
 @returns Penpot textAlign string, left when absent or unknown
 
 @example
 ```ts
 textAlignOf({ textAlignHorizontal: 'TextAlignHorizontal.CENTER', }); // "center"
 ```
 */
function textAlignOf(nc: FigmaRecord,): string {
  /**
   Uppercased Figma alignment enum member independent of namespace prefix.
   */
  const member = enumMember(nc.textAlignHorizontal,)
    .toUpperCase();
  return TEXT_ALIGN_BY_FIGMA_MEMBER[member] ?? 'left';
}

/**
 Collect Penpot text fills from a Figma text node, defaulting to opaque black.
 
 @param nc - Figma text NodeChange record
 
 @returns at least one Penpot fill
 
 @example
 ```ts
 const fills = textFills(nc);
 ```
 */
function textFills(nc: FigmaRecord,): PenpotFill[] {
  /**
   Fills converted from the node's paints, dropping unsupported paints.
   */
  const fills = collectPaints({
    paints: nc.fillPaints,
    convert: figmaPaintToFill,
  },);
  if (fills.length === 0) {
    fills.push({
      fillColor: '#000000',
      fillOpacity: 1,
    },);
  }
  return fills;
}

/**
 Convert a Figma text node to a Penpot text-content tree.
 
 @param nc - Figma text NodeChange record
 
 @returns Penpot rich-text root node
 
 @example
 ```ts
 shape.content = convertTextContent(nc);
 ```
 */
export function convertTextContent(
  nc: FigmaRecord,
): Record<string, unknown> {
  /**
   Numeric font size with a default for nodes whose Figma data is incomplete.
   */
  const fontSize = numberOr({
    value: nc.fontSize,
    fallback: DEFAULT_FONT_SIZE,
  },);
  /**
   Font family string with a sans-serif default Penpot can resolve.
   */
  const fontFamily = fontFamilyOf(nc,);
  /**
   Font weight stringified to match Penpot's text-attribute shape.
   */
  const fontWeight = (typeof nc.fontWeight) === 'number'
    ? String(nc.fontWeight,)
    : DEFAULT_FONT_WEIGHT;
  /**
   Raw character payload, empty when absent so output stays well-formed.
   */
  const textContent = stringOr({
    value: nc.characters,
    fallback: '',
  },);

  /**
   Paragraph-level attribute block shared across the single text run.
   */
  const paragraphAttrs = {
    lineHeight: '1.2',
    fontStyle: 'normal',
    textTransform: 'none',
    textAlign: textAlignOf(nc,),
    fontId: fontIdOf(fontFamily,),
    fontSize: String(fontSize,),
    fontWeight,
    textDirection: 'ltr',
    type: 'paragraph',
    fontVariantId: fontWeight,
    textDecoration: 'none',
    letterSpacing: '0',
    fills: textFills(nc,),
    fontFamily,
  };

  return {
    type: 'root',
    children: [{
      type: 'paragraph-set',
      children: [{
        ...paragraphAttrs,
        children: [{
          text: textContent,
        },],
      },],
    },],
  };
}
