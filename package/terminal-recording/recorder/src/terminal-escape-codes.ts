/**
 Code points of the terminal escape and control characters the cursor tracker
 reads, named so the parser says what each byte means.
 */

/**
 Escape begins a control sequence.
 */
export const ESCAPE_CODE_POINT = 0x1B;

/**
 Bell ends an operating system command sequence.
 */
export const BELL_CODE_POINT = 0x07;

/**
 Carriage return moves the cursor to the first column.
 */
export const CARRIAGE_RETURN_CODE_POINT = 0x0D;

/**
 Line feed moves the cursor one row down.
 */
export const LINE_FEED_CODE_POINT = 0x0A;

/**
 Backspace moves the cursor one column left.
 */
export const BACKSPACE_CODE_POINT = 0x08;

/**
 Horizontal tab moves the cursor to the next tab stop.
 */
export const TAB_CODE_POINT = 0x09;

/**
 First printable code point after the C0 controls.
 */
export const FIRST_PRINTABLE_CODE_POINT = 0x20;

/**
 Delete is the one control character in the printable ASCII range.
 */
export const DELETE_CODE_POINT = 0x7F;

/**
 First code point of the C1 control range.
 */
export const FIRST_C1_CONTROL_CODE_POINT = 0xA0;

/**
 First code point that ends a control sequence.
 */
export const FIRST_CONTROL_FINAL_CODE_POINT = 0x40;

/**
 Last code point that ends a control sequence.
 */
export const LAST_CONTROL_FINAL_CODE_POINT = 0x7E;

/**
 First code point of a control sequence's intermediate bytes.
 */
export const FIRST_CONTROL_INTERMEDIATE_CODE_POINT = 0x20;

/**
 Last code point of a control sequence's intermediate bytes.
 */
export const LAST_CONTROL_INTERMEDIATE_CODE_POINT = 0x2F;

/**
 The `?` byte that marks a private control sequence.
 */
export const PRIVATE_PARAMETER_CODE_POINT = 0x3F;

/**
 First decimal digit code point of a control sequence parameter.
 */
export const FIRST_DIGIT_CODE_POINT = 0x30;

/**
 Last decimal digit code point of a control sequence parameter.
 */
export const LAST_DIGIT_CODE_POINT = 0x39;

/**
 Semicolon separates two control sequence parameters.
 */
export const PARAMETER_SEPARATOR_CODE_POINT = 0x3B;

/**
 The parameter number of the device status report that asks where the cursor
 stands.
 */
export const CURSOR_POSITION_QUERY_PARAMETER = 6;
