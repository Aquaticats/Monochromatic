/**
 Reads the app's Wayland debug lines for the open track menu's popup surface committing its first buffer, so a click at
 the menu card's point reaches the popup and not the window behind it.
 
 @example
 ```ts
 import { popupFrameDrawn, } from './menu-popup-frame.ts';
 
 const drawn = popupFrameDrawn({ lines, afterLine: 10, },);
 ```
 
 @packageDocumentation
 */

/**
 Counts the decimal digits a line's text starts with.
 
 @param text - text starting at the first character after an object's separator
 
 @returns how many characters at the start of `text` are decimal digits
 */
function leadingDigitCount(text: string,): number {
  /**
   Text characters followed by a non-digit so the search always ends.
   */
  const characters = text.split('',);
  characters.push(' ',);
  return characters.findIndex(function isNotDigit(character,): boolean {
    return (character < '0') || (character > '9');
  },);
}

/**
 Reads the protocol number written after an object's interface name, such as the `55` of `xdg_surface@55`.
 
 @param line - one Wayland debug line
 
 @param name - interface name before the `@` or `#` and number
 
 @param from - index in the line where the search starts
 
 @returns the number, or `NaN` when no numbered object of that name follows `from`
 */
function objectNumber(
  {
    line,
    name,
    from,
  }: {
    readonly from: number;
    readonly line: string;
    readonly name: string;
  },
): number {
  /**
   Text of the line at and after `from`.
   */
  const remainder = line.slice(from,);
  /**
   Text pieces around the first `@` object marker of `name`.
   */
  const atPieces = remainder.split(`${name}@`,);
  /**
   Text pieces around the first `#` object marker of `name`.
   */
  const hashPieces = remainder.split(`${name}#`,);
  if ((atPieces.length === 1) && (hashPieces.length === 1))
    return Number.NaN;
  /**
   Text pieces around the marker that occurred.
   */
  const pieces = atPieces.length > 1 ? atPieces : hashPieces;
  /**
   Text before the interface name.
   */
  const beforeName = pieces[0] ?? '';
  /**
   Index of the interface name in the whole line.
   */
  const at = from + beforeName.length;
  /**
   Index of the `@` or `#` separator after the interface name.
   */
  const separator = at + name.length;
  /**
   First character of the decimal digits.
   */
  const start = separator + 1;
  /**
   Text after the separator.
   */
  const digitsAndRest = line.slice(start,);
  /**
   Number of decimal digits that start `digitsAndRest`.
   */
  const end = leadingDigitCount(digitsAndRest,);
  if (end === 0)
    return Number.NaN;
  /**
   Decimal text of the protocol number.
   */
  const digits = digitsAndRest.slice(
    0,
    end,
  );
  return Number(digits,);
}

/**
 Tells whether the app's Wayland messages after line `afterLine` show a popup surface attaching a buffer and committing
 it.
 
 @param lines - the session log lines
 
 @param afterLine - index of the first line written after the menu was requested
 
 @returns whether a popup surface has committed a buffer
 
 @example
 ```ts
 popupFrameDrawn({ lines, afterLine: 10, },);
 ```
 */
export function popupFrameDrawn(
  {
    lines,
    afterLine,
  }: {
    readonly afterLine: number;
    readonly lines: readonly string[];
  },
): boolean {
  /**
   Surface number of each xdg_surface created after the menu was requested.
   */
  const surfaceOf = new Map<number, number>();
  /**
   Surfaces that `get_popup` turned into popups.
   */
  const popups = new Set<number>();
  /**
   Popup surfaces that have attached a buffer.
   */
  const attached = new Set<number>();
  for (const line of lines.slice(afterLine,)) {
    if (line.includes('get_xdg_surface(new id xdg_surface',)) {
      /**
       New xdg_surface.
       */
      const xdg = objectNumber({
        line,
        name: 'xdg_surface',
        from: 0,
      },);
      /**
       Index of the `get_xdg_surface` request in the line.
       */
      const requestAt = line.indexOf('get_xdg_surface',);
      /**
       Index of the wl_surface argument after that request.
       */
      const surfaceFrom = line.indexOf(
        'wl_surface',
        requestAt,
      );
      /**
       The wl_surface the xdg_surface belongs to.
       */
      const surface = objectNumber({
        line,
        name: 'wl_surface',
        from: surfaceFrom,
      },);
      if ((!Number.isNaN(xdg)) && (!Number.isNaN(surface)))
        surfaceOf.set(
          xdg,
          surface,
        );
    }
    if (line.includes('.get_popup(',)) {
      /**
       Request making an xdg_surface a popup.
       */
      const xdg = objectNumber({
        line,
        name: 'xdg_surface',
        from: 0,
      },);
      if (!Number.isNaN(xdg)) {
        /**
         wl_surface of that popup xdg_surface, when seen.
         */
        const surface = surfaceOf.get(xdg,);
        if (surface !== undefined)
          popups.add(surface,);
      }
    }
    if (line.includes('.attach(wl_buffer',)) {
      /**
       Buffer attach request on a popup wl_surface.
       */
      const surface = objectNumber({
        line,
        name: 'wl_surface',
        from: 0,
      },);
      if ((!Number.isNaN(surface)) && popups.has(surface,))
        attached.add(surface,);
    }
    if (line.includes('.commit(',)) {
      /**
       Commit request on a popup wl_surface that already attached a buffer.
       */
      const surface = objectNumber({
        line,
        name: 'wl_surface',
        from: 0,
      },);
      if ((!Number.isNaN(surface)) && attached.has(surface,))
        return true;
    }
  }
  return false;
}
