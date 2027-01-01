/**
 The one place the remembered theme's names live.

 The browser holds the setting in one storage key, the document carries it in one
 attribute, and two programs read them: a synchronous inline script in `<head>`,
 which applies the setting before the first paint, and the client bundle, which
 writes it when the toggle is pressed. Both import these names, so the key and the
 attribute cannot drift apart.

 The value is `invert` rather than `dark` because that is what the toggle does: it
 inverts the reader's system scheme, so the same stored value means the dark tokens
 on a light system and the light tokens on a dark one.
 */

//region Names

/**
 Storage key holding the reader's theme choice.
 */
export const THEME_STORAGE_KEY = 'theme';

/**
 Stored value meaning "invert the scheme the system reports".
 */
export const THEME_INVERT_VALUE = 'invert';

/**
 Root element attribute carrying the stored choice into the cascade.
 */
export const THEME_ATTRIBUTE = 'data-theme';

//endregion Names

//region Head script

/**
 The script the head runs before the stylesheet is applied.

 It is inline and synchronous on purpose: a module script is deferred, and a
 deferred script runs after the document is parsed, which is after the first frame
 the browser had a chance to paint. Reading the key here sets the attribute the
 tokens respond to, so a reader who chose the inverted scheme never sees the other
 one.

 Storage access can be refused by the reader's browser settings, so it is wrapped:
 a refused read leaves the page on the system scheme, which is what a visitor with
 no stored choice sees anyway.

 @returns JavaScript source for the inline `<script>` element

 @example
 ```ts
 prepaintThemeScript().includes('localStorage'); // true
 ```
 */
export function prepaintThemeScript(): string {
  return `try{if(localStorage.getItem("${THEME_STORAGE_KEY}")==="${THEME_INVERT_VALUE}"){document.documentElement.setAttribute("${THEME_ATTRIBUTE}","${THEME_INVERT_VALUE}")}}catch{/* storage refused: keep the system scheme */}`;
}

//endregion Head script
