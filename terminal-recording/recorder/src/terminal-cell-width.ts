/**
 Terminal cell width and coordinate helpers shared by the cursor tracker.

 A terminal draws a printable character in one cell or, for East Asian wide
 characters and emoji, in two, and it keeps the cursor inside its own rows
 and columns.
 */

/**
 One inclusive code point range that terminals draw in two columns.
 */
type WideCharacterRange = {
  /**
   First code point in the range.
   */
  readonly start: number;
  /**
   Last code point in the range.
   */
  readonly end: number;
};

/**
 Inclusive code point ranges that terminals draw in two columns: the East
 Asian wide blocks, fullwidth forms, emoji and the supplementary ideographic
 planes.
 */
const WIDE_CHARACTER_RANGES: readonly WideCharacterRange[] = [
  {
    start: 0x11_00,
    end: 0x11_5F,
  },
  {
    start: 0x2E_80,
    end: 0xA4_CF,
  },
  {
    start: 0xAC_00,
    end: 0xD7_A3,
  },
  {
    start: 0xF9_00,
    end: 0xFA_FF,
  },
  {
    start: 0xFE_10,
    end: 0xFE_19,
  },
  {
    start: 0xFE_30,
    end: 0xFE_6F,
  },
  {
    start: 0xFF_00,
    end: 0xFF_60,
  },
  {
    start: 0xFF_E0,
    end: 0xFF_E6,
  },
  {
    start: 0x1_F3_00,
    end: 0x1_FA_FF,
  },
  {
    start: 0x2_00_00,
    end: 0x3_FF_FD,
  },
];

/**
 Whether a code point is drawn in two terminal columns.

 @param codePoint - Unicode code point of one printed character

 @returns 2 for a wide character, otherwise 1

 @example
 ```ts
 characterColumns('a'.codePointAt(0) ?? 0); // 1
 ```
 */
export function characterColumns(codePoint: number,): number {
  for (const range of WIDE_CHARACTER_RANGES) {
    if ((codePoint >= range.start) && (codePoint <= range.end))
      return 2;
  }
  return 1;
}

/**
 Clamps a cursor row or column to the terminal's own range.

 @param value - candidate coordinate

 @param size - number of cells in that direction

 @returns coordinate from zero to `size - 1`

 @example
 ```ts
 clampCoordinate({ value: -1, size: 24 }); // 0
 ```
 */
export function clampCoordinate({
  value,
  size,
}: {
  readonly value: number;
  readonly size: number;
},): number {
  /**
   Last coordinate inside the terminal in this direction.
   */
  const last = size > 0 ? size - 1 : 0;
  if (value < 0)
    return 0;
  if (value > last)
    return last;
  return value;
}
