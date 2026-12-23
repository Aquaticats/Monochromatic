/**
 Normalizing one session line for declared-line matching, ignoring terminal
 control prefixes and trailing carriage returns.
 */

/**
 Code unit of the escape character that starts terminal control sequences.
 */
const ESCAPE_CODE = 0x1B;

/**
 Code unit opening a control-sequence introducer.
 */
const CSI_OPEN_CODE = 0x5B;

/**
 Code unit opening an operating-system command sequence.
 */
const OSC_OPEN_CODE = 0x5D;

/**
 Code unit of the bell ending an operating-system command sequence.
 */
const OSC_BEL_CODE = 0x07;

/**
 Code unit of the backslash ending an ST-terminated control sequence.
 */
const BACKSLASH_CODE = 0x5C;

/**
 Code unit of the carriage return that can precede or trail line content.
 */
const CARRIAGE_RETURN_CODE = 0x0D;

/**
 Lowest code unit of a CSI final byte.
 */
const CSI_FINAL_MIN_CODE = 0x40;

/**
 Highest code unit of a CSI final byte.
 */
const CSI_FINAL_MAX_CODE = 0x7E;

/**
 Finds the end of any leading terminal control sequences and carriage returns
 in one session line.

 @param line - one session line with its terminal control prefix intact

 @returns index of the first ordinary text character

 @example
 ```ts
 leadingControlEnd('\u001B[?2004l\rConfig for wg0');
 ```
 */
function leadingControlEnd(line: string,): number {
  /**
   Cursor moved through leading control sequences and carriage returns.
   */
  const cursor = { index: 0, };
  while (cursor.index < line.length) {
    /**
     Code point at the current index.
     */
    const code = line.codePointAt(cursor.index,) ?? 0;
    if (code === CARRIAGE_RETURN_CODE) {
      cursor.index += 1;
      continue;
    }
    if (code !== ESCAPE_CODE)
      break;
    /**
     Code point following the escape character.
     */
    const next = line.codePointAt(cursor.index + 1,) ?? 0;
    if (next === CSI_OPEN_CODE) {
      cursor.index += 2;
      while (cursor.index < line.length) {
        /**
         Code point inside the control sequence.
         */
        const current = line.codePointAt(cursor.index,) ?? 0;
        cursor.index += 1;
        if ((current >= CSI_FINAL_MIN_CODE) && (current <= CSI_FINAL_MAX_CODE))
          break;
      }
      continue;
    }
    if (next === OSC_OPEN_CODE) {
      cursor.index += 2;
      while (cursor.index < line.length) {
        /**
         Code point inside the operating-system command sequence.
         */
        const current = line.codePointAt(cursor.index,) ?? 0;
        if (current === OSC_BEL_CODE) {
          cursor.index += 1;
          break;
        }
        if ((current === ESCAPE_CODE)
          && ((line.codePointAt(cursor.index + 1,) ?? 0) === BACKSLASH_CODE)) {
          cursor.index += 2;
          break;
        }
        cursor.index += 1;
      }
      continue;
    }
    cursor.index += ((cursor.index + 1) < line.length) ? 2 : 1;
  }
  return cursor.index;
}

/**
 Removes leading terminal control sequences and carriage returns from one
 session line while keeping its trailing carriage return.

 @param line - one session line with its terminal control prefix intact

 @returns line text after its leading terminal control prefix

 @example
 ```ts
 const text = lineWithoutLeadingControl('\u001B[?2004l\rConfig for wg0\r');
 // 'Config for wg0\r'
 ```
 */
export function lineWithoutLeadingControl(line: string,): string {
  return line.slice(leadingControlEnd(line,),);
}

/**
 Normalizes one session line for declared-line matching.

 Leading terminal control sequences and carriage returns and one trailing
 carriage return do not participate in matching, because they come from the
 terminal and can attach to whichever concurrent writer printed first.

 @param line - one session line

 @returns line text without terminal wrapper characters

 @example
 ```ts
 const text = lineMatchText('\u001B[?2004l\rConfig for wg0\r');
 // 'Config for wg0'
 ```
 */
export function lineMatchText(line: string,): string {
  /**
   Start of ordinary line content.
   */
  const start = leadingControlEnd(line,);
  /**
   End of ordinary line content without a trailing carriage return.
   */
  const end = line.endsWith('\r',) ? (line.length - 1) : line.length;
  return (end <= start) ? '' : line.slice(
    start,
    end,
  );
}
