/**
 Static HTML document for the terminal recording player page.
 
 All text is fixed in this source. The recording path and cast text are
 handled only by the client script through `textContent` and the player's
 text renderer, never through HTML generated from a query value.
 
 @module
 */

/**
 Page title shown in the browser tab before a recording name is known.
 */
const PAGE_TITLE = 'Monochromatic terminal recordings';

/**
 Escapes every closing-script sequence in inlined client JavaScript so the
 script element cannot end early while its string values stay unchanged.
 
 @param source - client JavaScript source text
 
 @returns source with the slash in each `</script` sequence escaped
 */
function escapeInlineScript(source: string,): string {
  /**
   Lowercased copy used for the case-insensitive closing-tag search.
   */
  const lowerSource = source.toLowerCase();
  /**
   Pieces of the escaped output in source order.
   */
  const pieces: string[] = [];
  /**
   Position the scan has reached in the source.
   */
  const scan = { index: 0, };
  while (scan.index < source.length) {
    /**
     Position of the next closing-script sequence, or -1 when none remains.
     */
    const closingAt = lowerSource.indexOf(
      '</script',
      scan.index,
    );
    if (closingAt === (-1)) {
      pieces.push(source.slice(scan.index,),);
      break;
    }
    pieces.push(
      source.slice(
        scan.index,
        closingAt,
      ),
      String.raw`<\/`,
    );
    scan.index = closingAt + 2;
  }
  return pieces.join('',);
}

/**
 Renders the complete static page HTML.
 
 @param js - client JavaScript source inlined as a module script
 
 @returns HTML document served as the GitHub Pages site root
 
 @example
 ```ts
 const html = renderPage({ js: 'console.log("ok")' });
 ```
 */
export function renderPage({ js, }: {
  readonly js: string;
},): string {
  return `<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="color-scheme" content="light dark">
<title>${PAGE_TITLE}</title>
<link rel="icon" href="data:,">
<link rel="stylesheet" href="asciinema-player.css">
<link rel="stylesheet" href="page.css">
</head>
<body>
<main>
<header>
<h1>${PAGE_TITLE}</h1>
<p>These recordings show commands running in a terminal. Pick a recording from a CLI README; this page never starts playback without your click.</p>
</header>
<section aria-labelledby="recording-heading">
<h2 id="recording-heading">Recording</h2>
<p id="status" role="status" aria-live="polite">Loading recording...</p>
<div id="error-panel" role="alert" hidden>
<p id="error-message"></p>
<p>Browse the recordings and their instructions in the <a href="https://github.com/Aquaticats/Monochromatic">Monochromatic repository</a>.</p>
</div>
<div id="player" class="player-host"></div>
<div class="playback-controls">
<button id="start" type="button" disabled>Play recording</button>
<button id="copy" type="button" disabled>Copy visible text</button>
<fieldset id="speed-controls" disabled>
<legend>Playback speed</legend>
<button type="button" data-speed="0.5" aria-pressed="false">0.5x</button>
<button type="button" data-speed="1" aria-pressed="true">1x</button>
<button type="button" data-speed="2" aria-pressed="false">2x</button>
</fieldset>
</div>
<p id="copy-status" role="status" aria-live="polite"></p>
</section>
<section id="keyboard-shortcuts" aria-labelledby="keyboard-shortcuts-heading">
<h2 id="keyboard-shortcuts-heading">Keyboard shortcuts</h2>
<p>Focus the terminal or a player control, then use these keys:</p>
<ul>
<li><kbd>Space</kbd> plays or pauses.</li>
<li><kbd>ArrowLeft</kbd> and <kbd>ArrowRight</kbd> seek 5 seconds; add <kbd>Shift</kbd> to seek 10%.</li>
<li><kbd>0</kbd> to <kbd>9</kbd> jump to a percentage of the recording.</li>
<li><kbd>,</kbd> and <kbd>.</kbd> step one frame while paused.</li>
<li><kbd>?</kbd> opens the player's shortcut help, <kbd>f</kbd> toggles fullscreen and <kbd>k</kbd> toggles the keystroke overlay.</li>
</ul>
<p>The controls above also change playback speed and copy the visible terminal text to your clipboard.</p>
</section>
<footer>
<p><a href="https://github.com/Aquaticats/Monochromatic">Monochromatic repository</a> &middot; <a href="third-party-notices.txt">Third-party notices</a></p>
</footer>
</main>
<script src="asciinema-player.min.js"></script>
<script type="module">${escapeInlineScript(js,)}</script>
</body>
</html>
`;
}
