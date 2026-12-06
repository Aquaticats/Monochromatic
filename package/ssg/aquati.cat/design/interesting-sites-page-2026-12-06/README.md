# Where the interesting-sites page is linked from, 2026-12-06T08:33:25-05:00

Unapproved and non-final:
built by the session for the owner to choose from.
The owner asked on 2026-12-06 for a page linking `kit0444.github.io` and `cathy-cai.page`,
said it should not be a post,
and said it should not be framed as friends ("Maybe just \"interesting sites\"").
The page itself is built in `../../src/page/interesting-sites.ts` (commit `42c66b8990`);
nothing links to it and nothing is published until the owner answers.

- `review-form-pick-where-the-interesting-sites-page-is-linked-from.html` is the form the owner answers:
  open it from this folder in a browser.
  It shows the page as built,
  then four choices with pros,
  cons and a ranking:
  where the link goes,
  the address,
  whether each site gets a line of description,
  and publishing.
- `screenshots/` holds the page in English,
  Catalan and Chinese,
  and each placement,
  at 320 and 1280 pixels in the light and dark schemes,
  taken with agent-browser driving Chrome against a local build served by `Caddyfile`.
  The placement previews were put into that build in the browser with the markup and sizes the session would ship;
  the header icon's glyph is a stand-in drawn in SVG,
  since the site's icon font holds only the glyphs it uses.
- The owner answered on 2026-12-06T08:37:52-05:00:
  the header icon,
  the address `links`,
  the drafted lines,
  and publishing once built.
  The follow-up section of the form on fitting the header icon at 320 px,
  and the `header-icon-fit-*` screenshots,
  show the two ways the icon fits at 320 pixels at the 48 pixel target floor;
  the owner answered "Wrap icons to a second row" at 2026-12-06T08:57:53-05:00.
- A text link in the header is not offered:
  at 320 pixels it wraps onto two lines and overlaps the site name
  (`screenshots/placement-header--320px-light.png`).
