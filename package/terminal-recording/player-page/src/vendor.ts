/**
 Pinned asciinema-player release metadata for the copied browser assets.
 
 The checksums are the SHA-256 values recorded in section "Result" of
 `doc/audit/tech-asciinema-player-vet-2026-12-21.md` for release `v3.19.0`.
 The build refuses to publish copied assets whose bytes differ.
 
 @module
 */

/**
 Pinned asciinema-player release version.
 */
export const ASCIINEMA_PLAYER_VERSION: string = '3.19.0';

/**
 Expected SHA-256 of the copied `asciinema-player.min.js` bundle.
 */
export const ASCIINEMA_PLAYER_MIN_JS_SHA256: string = '808731d0463da04f6426972a5f929f1030988e0a003444a83741d64a17a7f128';

/**
 Expected SHA-256 of the copied `asciinema-player.css` stylesheet.
 */
export const ASCIINEMA_PLAYER_CSS_SHA256: string = '356c78feca80075c9f976a9cc078acd0b9ed02b4dba97718cc97d435f5d906e0';

/**
 File name of the copied player script, relative to the site root.
 */
export const ASCIINEMA_PLAYER_SCRIPT_FILE: string = 'asciinema-player.min.js';

/**
 File name of the copied player stylesheet, relative to the site root.
 */
export const ASCIINEMA_PLAYER_STYLESHEET_FILE: string = 'asciinema-player.css';

/**
 File name of the third-party notices copied beside the player assets.
 */
export const THIRD_PARTY_NOTICES_FILE: string = 'third-party-notices.txt';
