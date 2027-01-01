/**
 Shared constants for terminal title rendering.
 
 @module
 */

//region Truncation constants

/**
 Marker appended when title payload text exceeds its byte budget.
 
 @example
 ```ts
 TITLE_TRUNCATION_MARKER;
 // '…'
 ```
 */
const TITLE_TRUNCATION_MARKER: string = '…';

/**
 Ghostty's current normal app title buffer size in UTF-8 bytes.
 Payloads at this byte length or larger are ignored by Ghostty.
 
 Ghostty's own source, read 2026-11-30 at commit 4344d66ff2b8c9d865bc648d5ae4f96abed3757a
 (2026-11-29T20:54:01-06:00): `src/apprt/surface.zig` line 64 declares `set_title: [256]u8,`,
 and `src/termio/stream_handler.zig` lines 1001 to 1003 declare `var buf: [256]u8 = undefined;`
 and then, on `if (title.len >= buf.len)`, log
 "change title requested larger than our buffer size, ignoring" and return.
 https://github.com/ghostty-org/ghostty/blob/4344d66ff2b8c9d865bc648d5ae4f96abed3757a/src/termio/stream_handler.zig#L1000-L1003
 
 @example
 ```ts
 GHOSTTY_IGNORED_TITLE_UTF8_BYTES;
 // 256
 ```
 */
const GHOSTTY_IGNORED_TITLE_UTF8_BYTES: number = 256;

/**
 Maximum UTF-8 byte length for terminal title payload text emitted by this repo.
 
 @example
 ```ts
 MAX_TERMINAL_TITLE_UTF8_BYTES;
 // 255
 ```
 */
const MAX_TERMINAL_TITLE_UTF8_BYTES: number = GHOSTTY_IGNORED_TITLE_UTF8_BYTES - 1;

//endregion Truncation constants

//region Control picture constants

/**
 First Unicode control-picture code point, corresponding to U+0000.
 */
const CONTROL_PICTURE_BASE_CODE_POINT: number = 0x24_00;

/**
 ASCII control range end, inclusive.
 */
const C0_CONTROL_MAX_CODE_POINT: number = 0x00_1F;

/**
 ASCII delete code point.
 */
const DELETE_CONTROL_CODE_POINT: number = 0x00_7F;

/**
 Unicode control picture for ASCII delete.
 */
const DELETE_CONTROL_PICTURE: string = '␡';

/**
 C1 control range start, inclusive.
 */
const C1_CONTROL_MIN_CODE_POINT: number = 0x00_80;

/**
 C1 control range end, inclusive.
 */
const C1_CONTROL_MAX_CODE_POINT: number = 0x00_9F;

/**
 Replacement used for C1 controls, which do not have Unicode control pictures.
 */
const C1_CONTROL_REPLACEMENT: string = '�';

//endregion Control picture constants

export {
  C0_CONTROL_MAX_CODE_POINT,
  C1_CONTROL_MAX_CODE_POINT,
  C1_CONTROL_MIN_CODE_POINT,
  C1_CONTROL_REPLACEMENT,
  CONTROL_PICTURE_BASE_CODE_POINT,
  DELETE_CONTROL_CODE_POINT,
  DELETE_CONTROL_PICTURE,
  GHOSTTY_IGNORED_TITLE_UTF8_BYTES,
  MAX_TERMINAL_TITLE_UTF8_BYTES,
  TITLE_TRUNCATION_MARKER,
};
