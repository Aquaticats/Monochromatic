<!-- Kept in the repository on 2026-12-02T22:50:00-05:00 by the session grilling the owner on the site update, because its scratch copy expires a day after its last change. The survey of a build of main by a Claude Sonnet subagent; its screenshots and measurements stay in ~/temp/agent/ssg-aquati-cat-visible-defect-survey-of-main-2026-12-02-scratch/keep/ until they expire. Unapproved and non-final. -->

# Survey: what a visitor of aquati.cat would see wrong, on a build of current main

**Unapproved and non-final.**
Written by a Claude subagent (Sonnet 5.5) that continued a survey a previous agent could not finish.
The owner has declared nothing here complete,
and which defects to fix is the owner's decision.

**keep/report.md was not written.**
Both attempts to write it were refused by the harness:
`write /home/user/temp/agent/ssg-aquati-cat-visible-defect-survey-of-main-2026-12-02-scratch/keep/report.md: Subagents should return findings as text, not write report files. Include this content in your final response instead.`
I did not route around the refusal,
so this message is the only copy of the report.
The coordinator needs to save it.
Everything else is in `keep/`.

Basis marks:
**[R]** a real invocation this session (command,
browser run or fetch);
**[S]** source or issue text I read;
**[G]** a guess.
"[R],
no file" means I saw the output in the session but it was never saved to `keep/`.

`keep/` is `/home/user/temp/agent/ssg-aquati-cat-visible-defect-survey-of-main-2026-12-02-scratch/keep/`.
It expires a day after its last change,
so copy what must last into the branch records.

Claude Code restarted once during the work.
The page measurements,
screenshots,
issue text and live-site fetch were already in `keep/` and were reused as they were.
No sweep was re-run and no screenshot was taken after the restart.

## What was built, served and measured

**Build** [R,
by the previous agent;
I read its log and inspected `dist/`]:
- It ran `mise run //package/ssg/aquati.cat:build` in the worktree at 2026-12-02 20:46 local and succeeded.
- The log says "generated 120 pages".
  `dist/` has 120 html files,
  and pagefind indexed 3 languages and 36 pages.
- Log:
  `keep/build-log-of-the-previous-agents-build-2026-12-02.log`.
- Worktree HEAD at survey time was `906984403c` [R].
  I did not rebuild.

**Server** [R]:
- Caddy from `.cache/toolchain-bin/caddy` used the production Caddyfile with only the address and root changed.
  The file is `keep/serve/Caddyfile-loopback-only`.
- Deviation:
  the plain address `127.0.0.1:4477` made Caddy turn on automatic HTTPS and try port 80.
  That failed with `loading initial config: loading new config: http app module: start: listening on :80: listen tcp :80: bind: permission denied`.
  So the address is `http://127.0.0.1:4477` plus `bind 127.0.0.1`.
- I pointed XDG_CONFIG_HOME and XDG_DATA_HOME of my Caddy unit at the scratch folder,
  so it wrote nothing under the home folder.
- The previous agent's Caddy run (a scope,
  gone now) had already written `~/.config/caddy/autosave.json` and touched `~/.local/share/caddy`.
  That is outside the scratch folder and is for the coordinator to know [R,
  from its `caddy.log`].

**Browser** [R]:
agent-browser 0.45.0 drove Chrome 158.0.8127.36,
headless (HeadlessChrome/158.0.0.0).
It was Chromium,
not Firefox.

**Sweep** [R]:
- All 120 pages at 320px and 1280px wide,
  in light and dark (480 loads),
  with `keep/driver-scripts/sweep2.ts` and `page-metrics.ts`.
- Data:
  `keep/page-measurements-width-1280-scheme-light.jsonl`,
  `...-1280-scheme-dark.jsonl`,
  `...-320-scheme-light.jsonl`,
  `...-320-scheme-dark.jsonl`.
- Each load recorded:
  - the viewport width and scheme the page itself reported (all 480 matched what was asked);
  - navigation status,
    console messages,
    page errors and failed requests;
  - overflow,
    images (alt,
    size,
    broken),
    fonts,
    clipped and overlapping text,
    and contrast;
  - the language switcher and the ticker.
- The 1280 light pass also fetched every internal link and resource (all answered 200) and saved the page text.

**Interactive checks** [R],
by hand in the same browser:
theme toggle,
language menu,
search,
footer ticker and quizzes.
All were English pages except the search checks,
which also covered `/ca` and `/zh`.
Numbers from these checks are [R,
no file] unless a `keep/` path is named.

## Sweep result

Across the 480 loads there was:
- no navigation failure;
- no console message and no uncaught page error;
- no failed request,
  and no internal link,
  image,
  font or script that did not load;
- no image without alt text (the logo's alt is "Avatar");
- no horizontal overflow at 1280.

Fonts Inter,
Material Symbols Outlined and Monaspace Neon report "loaded" where used.
The hits are the defects below.

Probe controls [R]:
- A blocked font appeared in the failed-request list,
  so "no failed requests" is meaningful.
- An injected low-contrast element in oklch and color-mix was caught by the contrast check.

**Console caveat** [R]:
agent-browser's `console` shows only `console.*` calls.
A blocked font and a 404 fetch produced no console line.
So "no console messages" does not cover browser-generated messages (font parse errors,
CSP,
deprecations).

## Defects, most serious for a visitor first

### D1. Search box at 320px runs off the right edge and covers the header
- **Where:**
  tested on `/en` at 320 wide,
  light and dark.
  The header is on all 120 pages [R:
  `headerPresent` true everywhere],
  so "every page" is an inference [G].
- **What a visitor sees:**
  tapping the search icon grows the input to 256px wide starting at x=148.
  It covers the "Aquaticat" brand and half-hides the globe and theme icons.
  The input and the results panel end at x=404 on a 320px screen,
  so the page grows 84px sideways and result text is cut ("stylesheet using the Gu...").
- **Measured** [R,
  no file]:
  input box [148,16,256,48],
  results box [148,64,256,265],
  overflow 84,
  identical in both schemes.
- **Evidence** (all three screenshots viewed):
  - `keep/screenshots/en__w320__light__search-bootstrap-results.png`
  - `keep/screenshots/en__w320__dark__search-bootstrap-results.png`
  - `keep/screenshots/en__w320__light.png` (the page before searching)
- **Issue:**
  none found among the 31 bug-labelled issues.
  I searched only that label.
- **Severity:**
  high on a phone,
  no effect at 1280.

### D2. Pages for a post with no translation have a broken sentence and a raw slug
- **Chinese (17 pages):**
  `/zh/about`,
  `/zh/black-and-white`,
  `/zh/design-file`,
  `/zh/glass-photos`,
  `/zh/guess-the-tagline`,
  `/zh/link-vs-button-quiz`,
  `/zh/magicbread`,
  `/zh/on-humanity`,
  `/zh/pattern-photos`,
  `/zh/portfolio-done`,
  `/zh/portfolio-monochromatic`,
  `/zh/portfolio-morph-apply`,
  `/zh/portfolio-website`,
  `/zh/resume-contact`,
  `/zh/todo`,
  `/zh/web-resources`,
  `/zh/wolf-icons`.
- **Catalan (1 page):**
  `/ca/guess-the-tagline`.
- **What a visitor sees:**
  the heading "无该语言的页面" and then the line "的语言选择 about".
  The Chinese words for "choose a language for" come first and the English file name follows,
  so the sentence has no subject and ends in a raw slug.
  - That slug is the page's only link.
    It goes to the root-level page `/about`.
  - Catalan reads "La publicació no existeix en l'idioma especificat" then "Tria un idioma per a guess-the-tagline",
    the slug linking to `/guess-the-tagline`.
  - Markup [R]:
    `<h1>无该语言的页面</h1><p>的语言选择 <a href="/about">about</a></p>`.
- **The linked pages:**
  the 18 root-level pages (`/about`,
  `/black-and-white`,
  ...) show the raw slug as the heading ("about") and a tab title "about | Aquaticat".
  They carry `lang="ca"` although the list mixes Catalan and English titles.
  For the English-only post `/guess-the-tagline` the chooser has one entry [R].
- **Reach:**
  the language menu sends Chinese visitors to `/zh`,
  not to these pages [R:
  hrefs in the sweep],
  so they are reached by direct URL or search engines [G].
- **Live:**
  the live site has the same text on `/zh/about` [R],
  so main did not change it.
- **Evidence:**
  `keep/screenshots/zh-about__w1280__light.png` and `zh-about__w320__light.png` (viewed),
  `about__w1280__light.png` (viewed),
  `ca-guess-the-tagline__w1280__light.png` (saved,
  not opened;
  the text comes from the DOM).
- **Issue:**
  none found.
- **Severity:**
  medium for a visitor who lands there.

### D3. Quiz feedback is only a raw red or green label colour, and each colour fails contrast in one scheme
- **Where:**
  `/en/link-vs-button-quiz` (the radio questions and the checkbox question) and `/en/guess-the-tagline`,
  at 320 and 1280,
  light and dark.
  The Catalan quiz page was not exercised.
- **What a visitor sees:**
  after clicking an answer,
  its label turns pure red (wrong) or dark green (right) and an explanation opens.
  Nothing else,
  no icon and no word,
  says which is right.
  Label `::before` and `::after` are "none",
  and the weight is 600 for both [R].
- **Dark scheme:**
  the green is dim against the near-black page.
- **Measured** [R,
  no file;
  same on both quizzes and all four combinations]:

- red `rgb(255,0,0)`:
  3.76:1 in light,
  5.17:1 in dark.
- green `rgb(0,128,0)`:
  4.83:1 in light,
  4.02:1 in dark.

  Normal text needs 4.5:1,
  so red fails in light and green fails in dark.
  Explanation text measures 5.40:1 light and 7.25:1 dark.
- **Source** [S,
  issue bodies]:
  `question-radio.ts:363-364` and `question-checkbox.ts:357-358` set the custom properties to the keywords `green` and `red`.
- **Otherwise working** [R]:
  explanations open on click,
  the answer can be changed,
  and there is no console output or overflow at 320.
  The tagline quiz options appeared in a different order from the source's first option when I clicked,
  but I did not observe a reshuffle between loads.
  I only showed that Chrome has CSS `random()` (`CSS.supports` true).
- **Evidence viewed:**
  - `keep/screenshots/en-link-vs-button-quiz__w1280__light__quiz-first-question-wrong-answer-picked.png`
  - `en-link-vs-button-quiz__w320__dark__quiz-first-question-other-answer-picked.png`
  - `en-link-vs-button-quiz__w1280__dark__quiz-checkbox-question-all-options-ticked.png`
- **Evidence saved,
  not opened:**
  - `en-link-vs-button-quiz__w1280__light__quiz-first-question-other-answer-picked.png`
  - `en-link-vs-button-quiz__w320__dark__quiz-first-question-wrong-answer-picked.png`
  - `en-link-vs-button-quiz__w1280__light__quiz-checkbox-question-all-options-ticked.png`
  - `en-guess-the-tagline__w1280__light__quiz-first-option-of-first-question-picked.png`
  - `en-guess-the-tagline__w320__dark__quiz-first-option-of-first-question-picked.png`
- **Issues:**
  1540,
  2586,
  2588 (open,
  bug).
- **Severity:**
  medium.

### D4. Stray space after a full stop in running text, from line breaks in the source (new on main)
- **Found by a scan** of the 1280 light page text for a word,
  full stop,
  space,
  then a domain or file ending,
  or a closing quote.
  It is a lower bound,
  since other shapes were not scanned.
- **Pages:**
  - `/en/magicbread` and `/ca/magicbread`:
    "MagicBread.
    ca",
    "The .
    ca top level domain",
    the quoted ".
    com".
  - `/en/portfolio-monochromatic` and `/ca/portfolio-monochromatic`:
    the site's own name reads "aquati.
    cat,".
  - `/en/link-vs-button-quiz`:
    `share. "` and `page. "`.
  - `/en/portfolio-done` and `/ca/portfolio-done`:
    `you. "` and `feina. "`.
- **Cause** [S]:
  the Markdown source has a newline inside the word or before the quote.
  `magicbread.mdx` lines 70-71 break "MagicBread."
  from "ca as the name",
  and `link-vs-button-quiz.mdx` lines 16-17 break after "share.".
- **Live** [R]:
  live has ".ca" intact (8 times,
  ".
  ca" once on `/en/magicbread`);
  main has ".ca" 3 times and ".
  ca" 6 times.
  The live diff shows `aquati.cat,` and `share."` intact on the other pages,
  so main made it worse.
- **Evidence:**
  `keep/screenshots/en-magicbread__w1280__light__stray-space-in-dot-ca-domain.png` (viewed).
  The quiz case is visible in the D3 wrong-answer screenshot.
- **Issue:**
  none found.
- **Severity:**
  low to medium;
  the bakery's name and the site's own name are mis-set.

### D5. Horizontal overflow at 320px on three pages
- **`/en/magicbread` and `/ca/magicbread`,
  light and dark:**
  the page grows 253px sideways.
  The Figma link under "The design file" is a long URL with no break point [R,
  rect [16,573]].
- **`/ca/web-resources`,
  light and dark:**
  the page grows 28px.
  The heading "Ahmad Shadeed (lloc web personal d'un gran dissenyador/desenvolupador front-end):
  lectura obligada" has the unbreakable word "dissenyador/desenvolupador",
  clipped at the right edge [R,
  text right edge 348].
- **What a visitor sees:**
  sideways scrolling and cut-off text.
- **Evidence:**
  the two 320 jsonl files.
  Screenshots (all viewed):
  `keep/screenshots/en-magicbread__w320__light.png`,
  `en-magicbread__w320__dark__bottom-of-page-long-link-runs-off-the-right-edge.png`,
  `ca-web-resources__w320__light.png`.
- **Issue:**
  none found.
- **Severity:**
  medium for the first (a whole page),
  low for the second.

### D6. Dates on post cards have low contrast in the light scheme
- **Where:**
  list pages with cards (47 pages:
  the language indexes and tag pages),
  320 and 1280,
  light only;
  0 hits in dark.
- **What a visitor sees:**
  small grey dates (14px,
  `rgb(136,136,136)` on `rgb(255,245,255)`) at 3.34:1,
  below the 4.5:1 normal text needs [R,
  canvas-converted colours].
- **Evidence:**
  `metrics.lowContrast` in the two light jsonl files,
  and `keep/screenshots/ca__w1280__light__post-card-dates-low-contrast.png` (viewed).
- **Issue:**
  none found.
- **Severity:**
  low.

### D7. The theme toggle forgets its setting on every page
- **What happens** [R]:
  the half-circle "Invert theme" checkbox inverts the OS scheme and works on the page where it was pressed.
  After a link to another page,
  or a reload,
  the page is back to the OS scheme.
  localStorage,
  sessionStorage and cookies were all empty.
- **Evidence:**
  `keep/screenshots/en-todo__w1280__light-after-theme-toggle-clicked.png` (viewed;
  it shows the state right after the click).
- **Issue:**
  none found.
- **Severity:**
  low to medium.
  It may be intended [G].

### D8. English text left on Catalan and Chinese pages
- **Footer ticker** [R]:
  all nine lines are English on every `/ca/...` and `/zh/...` page ("flavor text flavored flavorless",
  "I wasn't able to become a super cat after all."
  and so on).
  It may be a deliberate joke [G].
- **Tag names** [R]:
  English slugs appear on Catalan post cards and links (portfolio,
  development,
  design,
  open-source,
  photography),
  and "#guide" on the Chinese tag page.
- **Fallback pages** (D2) show the raw English slug.
- **Not left in English** [R]:
  the aria-labels,
  search placeholder and logo alt text are translated on `/ca/about` and `/zh/about`.
  The callout labels on Catalan pages are Catalan on main.
- **Evidence:**
  `keep/screenshots/ca-about__w1280__light__footer-ticker-english-text.png` (viewed).
- **Issue:**
  none found.
- **Severity:**
  low.

### D9. The public to-do page lists a stale item, and the language switcher it mentions has no such links
- **What the page says:**
  `/en/todo` (and `/ca/todo`,
  in Catalan) says `"-> en" and "-> zh" need to be better styled.` [R].
  No "-> en" or "-> zh" links exist in this build.
- **What the language switcher looks like** [R]:
  - A globe icon button (aria-label "Switch language") at the right of the header.
  - Pressed,
    it opens a panel 128 by 143px (1280:
    left 1052,
    top 64;
    320:
    left 92,
    top 64) with a 1px `rgb(224,224,224)` border,
    no shadow,
    and the page background colour.
  - Inside are three plain-text items,
    "Català",
    "English" and "中文",
    each 126 by 42px,
    with no underline and the same colour as body text.
    The current language has a check mark and bold type.
  - At 320 the open panel covers the page heading.
  - On `/en/todo` the Chinese item goes to `/zh`,
    since there is no Chinese version of that page.
- **Evidence** (both viewed):
  `keep/screenshots/en-todo__w1280__light__language-menu-open.png` and `en-todo__w320__light__language-menu-open.png`.
- **Severity:**
  low.
  A visitor sees a to-do that is already out of date;
  whether the todo page stays is the owner's decision.

### D10. Smaller things
- **Search works** [R,
  no file for the result lists]:
  "bootstrap" finds the portfolio page in English and Catalan,
  and "MDX" finds "用 MDX" in Chinese,
  with no console output.
  Problems:
  - The input's font is Arial while the body is Inter (computed `fontFamily`).
  - A query with no match shows nothing at all (an empty list,
    no "no results" line).
  - Result links end in `.html` (`/en/portfolio-website.html`) although the site's own links are clean URLs.
  - Evidence (both viewed):
    `keep/screenshots/en-about__w1280__light__search-bootstrap-results.png` and `en__w1280__light__search-no-match-shows-nothing.png`.
- **Dates differ by language** [R]:
  `/en/todo` says "Published:
  Feb 02,
  2025" but `/ca/todo` says "Publicat:
  12 de maig del 2026".
  `/en/about` says "Apr 16,
  2026" but `/ca/about` says "12 de maig del 2026".
  Nearly every "Updated" is "Jul 15,
  2026" (the bulk-rename date in the site's decision record).
- **Date wraps at 320:**
  it breaks inside the date ("Updated:
  Jul" then "15,
  2026") [R,
  visible in `en-todo__w320__light__language-menu-open.png`].
  Cosmetic.
- **`/en/magicbread` has 17 words broken with a hyphen and a space** ("in- dependent",
  "en- vironment",
  "enjoy- ment",
  "go- ing") from hard-wrapped source lines (`magicbread.mdx` lines 25-27,
  50-53, 73) [R,
  S].
  The live page has the same 17,
  so main did not change it.
- **Footer ticker works** [R]:
  one line shows at a time,
  it changes over seconds at both widths,
  and it is paused under reduced motion.
  There is no clipping at 320 (`keep/screenshots/en-todo__w320__light__footer-ticker.png`,
  viewed).
- **One external link on `/en/magicbread`** has newline characters inside its href (`https://`,
  newline,
  `ja.wikipedia.org/...`) [R,
  in the 1280 light jsonl].
  Browsers drop newlines when parsing URLs,
  so it probably still works [G].
  I did not fetch external links.
- **Callouts on `/en/mdx` look alike** (icon and word differ,
  no accent colour) [R;
  `keep/screenshots/en-mdx__w1280__light.png` and `en-mdx__w320__dark.png`,
  viewed].
  Issue 1540 says their `data-type` has no CSS [S].

### False positives I checked and dropped [R]
- The 320 "overlap" hit on all 120 pages was the closed language menu items,
  which report boxes although `details` is closed.
  The two date spans of a wrapped date line were also reported.
- The 1280 "escaped text" hits on the three `/mdx` pages are code blocks that scroll.
  The hits on `/en/portfolio-website` and `/ca/portfolio-website` are callout paragraphs that render normally.
- "Important" on `/ca/mdx` is a real Catalan word.

## Bug issues about the site (step 4)

**Command** [R]:
`gh issue list --state open --label bug --search 'aquati.cat in:title,body' --limit 1000` returned 31 open issues.
Full text is in `keep/bug-issues-aquati-cat-full-text-read-2026-12-02.json`;
the previous agent's titles are in `keep/bug-issues-aquati-cat.json`.
"Visible" means a visitor could see the effect.

- **1540**,
  quiz and callout colours (raw green and red):
  visible.
  The quiz part is shown (D3).
  The callout accents are not shown;
  all callouts look alike.
- **2586**,
  `css()` emits raw green and red:
  visible;
  shown (D3).
- **2588**,
  checkbox quiz shares the raw palette:
  visible;
  shown (D3).
  In the checkbox question "Button" and "Something else" were green and the others red [R].
- **3494**,
  web manifest has only icons:
  visible only when installing the site;
  shown.
  `curl /manifest.webmanifest` returns one key,
  `icons`,
  with three entries [R].
- **2592**,
  post title twice for assistive technology:
  visible only to screen-reader users;
  shown in the DOM.
  The overlay link's text equals the h2 text and has no aria-hidden [R].
  A sighted visitor sees nothing.
- **3661**,
  list is `ul > post-card > li`:
  stale on main.
  The built list has 18 `li` children directly under the `ul`,
  and the accessibility tree shows list and listitem [R].
  The source wraps `post-card` inside `li` (`post-card.ts:139-143`) [S].
- **3483**,
  search failures give no feedback,
  plus a stale-render race:
  visible only on a network failure;
  shown with a failure injected.
  - With the pagefind fragment requests blocked,
    search shows nothing and the page logs an uncaught `Error: Failed to fetch at Worker.<anonymous> (pagefind.js:6:13267)` [R,
    no file].
  - The race was not tested.
  - The blocked-search screenshots are saved but not opened.
- **2089**,
  pagefind load failure logged with raw `console.warn`:
  visible only in the console;
  shown with the module blocked.
  The line is `[warning] Pagefind search index not available: ...` and the result list is empty [R,
  no file].
  A normal run shows nothing.
- **3480**,
  shuffle fallback uses `toSorted`:
  visible only on browsers without CSS `random()` that also lack `toSorted`;
  not shown.
  In Chrome 158 `CSS.supports('width: random(1px, 2px)')` is true and `toSorted` is a function [R].
- **2582**,
  STAT table leaves Firefox console errors:
  console only,
  and Firefox only;
  not checked in Firefox (the engine failed to start).
  The shipped `dist/inter.woff2` does contain a STAT table (fontTools:
  True) [R],
  consistent with the issue.
  Chrome shows the fonts loaded and no console line.
- **3489**,
  build output depends on the host's locale:
  visible only as post order or date text differing between build hosts;
  not testable on one host,
  so not shown.
- **3496**,
  AVIF conversion drops frames of animated rasters:
  no visitor effect now;
  the issue itself says no animated asset is tracked [S].
- **2580,
  3486,
  3477,
  3487**,
  git-dates shallow-clone parsing and wording:
  a visitor could see wrong "Published" dates only if the site is built in a shallow clone;
  not shown (this build used full history).
- **3490**,
  cache fingerprint ignores content changes that keep mtimes:
  a visitor could see stale content after such a build;
  not shown.
  The build log says "pipeline changed,
  invalidating all cache entries",
  0 from cache.
- **3653,
  3669**,
  JSX runtime silently drops object and void-element children:
  would show as missing content.
  I found no page with such content,
  but I cannot show absence [G].
- **No visitor effect** (code structure,
  types,
  imports,
  logging,
  tests,
  lint):
  6279,
  3482,
  3657,
  3484,
  3478,
  3667,
  1652,
  2593,
  6280,
  3673,
  1651,
  679 [S:
  titles and bodies].

## Live site compared with main (step 5)

**Method:**
`curl` and a Node fetch of the live site,
one request per path with a pause.
I loaded no browser page on the live site,
so this compares HTML text,
not layout or CSS.
Data:
`keep/live-site-pages-fetched-2026-12-02.json`.

**Live homepage** [R]:
- Status 200,
  `Last-Modified: Tue, 12 May 2026 18:15:37 GMT`,
  3445 bytes.
- `/robots.txt` answers 200.
  `/sitemap.xml` answers 404,
  and main's `dist/` has no sitemap either.

**Paths on live:**
of the 120 paths main builds,
115 answer 200 on live.
The 5 that answer 404 are `/en/guess-the-tagline`,
`/ca/guess-the-tagline`,
`/zh/guess-the-tagline`,
`/guess-the-tagline` and `/en/tag/marketing` [R].
The live site lacks the tagline quiz and its tag page.

**What a live visitor sees that main changed** [R,
in-memory count of words that differ over the 115 pages on both]:
- **Root chooser `/`:**
  live links read "ca",
  "en",
  "zh";
  main reads "Català",
  "English",
  "中文".
- **Footer ticker:**
  live has the extra line "drinking drinks may make drinkers drunk" on 113 of the 115 pages;
  main has it on none.
- **Date line on post pages:**
  live shows none on any page.
  Main shows one on 35 English and Catalan post pages,
  plus "发布:
  2025年2月02日 更新:
  2026年7月15日" on `/zh/mdx`.
- **Card dates:**
  live says "May 10,
  2026" and "Apr 17,
  2026" (updated);
  main says "Jul 15,
  2026" or "Jul 31,
  2026".
  The Chinese "2026年5月10日" becomes "2026年7月15日",
  and Catalan "12 de maig" becomes "15 de jul.".
- **English index `/en`** (and `/en/tag/interactive`):
  main adds the "Guess the tagline" card (May 14,
  2026).
- **Catalan wording:**
  - "portafoli" becomes "portafolis",
    "frontend" becomes "front-end",
    "disseny" becomes "dissenys",
    "desplegament" becomes "desplegat",
    "la ARIA" becomes "l'ARIA",
    "es nin."
    becomes "estiguin niats.",
    "no-nidació" becomes "no niar",
    "tant" becomes "tant,".
  - Callout labels on Catalan pages were English on live (Note,
    Tip,
    Warning,
    Caution) and are Nota,
    Consell,
    Avís,
    Compte on main.
- **`/en/portfolio-monochromatic` and `/ca/portfolio-monochromatic`:**
  the sentence about "typesafe-i18n compile-time translation safety" is replaced.
  The Catalan page now says "una biblioteca pròpia,
  verificada i sense cap pas de generació de codi",
  matching the README's "no codegen step".
- **`/en/web-resources`:**
  the parenthesised notes gain a colon,
  for example "VAT)" becomes "VAT):"
  and "$99.95)" becomes "$99.95):".
- **Quiz code sample on the link-vs-button page:**
  `window.scrollTo(0,` becomes `globalThis.scrollTo(0,`.

**Scope of the diff:**
after dropping the ticker and date words,
24 of the 115 pages still differ.
The largest are `/en`,
`/en/tag/interactive`,
`/ca/link-vs-button-quiz`,
the two `portfolio-monochromatic` pages,
`/en/web-resources`,
`/en/link-vs-button-quiz`,
`/ca/magicbread`,
`/ca/portfolio-website`,
`/ca/mdx` and `/en/magicbread`.
The rest are small Catalan spelling changes on index,
tag and root-level pages.

**What main made worse** [R]:
D4.
The ".
ca",
"aquati.
cat" and `share. "` breaks are new,
and live has them intact.

**What live and main share**,
so fixing it changes things for visitors of both:
D2 (fallback pages),
the stale to-do item (D9),
the 17 hyphen-space words,
and the English ticker lines on Catalan and Chinese pages.

The reading in the brief holds:
live lags main,
with a `Last-Modified` of 12 May 2026 and no tagline quiz.

## What I could not do

- **Firefox:**
  - `agent-browser --engine firefox --session aquati-survey-firefox-2026-12-02 open http://127.0.0.1:4477/en/about` exited 1 with:
    `✗ Auto-launch failed: Firefox exited before it was ready ... Firefox is already running, but is not responding. To use Firefox, you must first close the existing Firefox process, restart your device, or use a different profile.`
  - Adding `--profile <scratch folder>` exited 1 with `✗ Auto-launch failed: --profile is not supported with --engine firefox`.
  - So issue 2582 and any Firefox-only layout were not checked.
    The first error suggests the engine reached for a profile an existing Firefox holds;
    I did not retry and changed nothing.
- **Console channel:**
  browser-generated console messages were not observable (see the console caveat).
- **Not examined:**
  hover,
  focus and keyboard use of the quizzes and menus;
  touch target sizes other than those quoted;
  print layout;
  widths between 320 and 1280;
  other engines;
  the Catalan quiz page;
  and the 42 external links,
  which were listed but not fetched.
- **Live comparison:**
  - It covers HTML text only.
    A first word-level diff loop that wrote a file per page was stopped by the REPL's write watchdog after about half the pages,
    and I replaced it with an in-memory count of differing words over all 115 pages.
    A change that keeps the word counts the same (a moved or reworded sentence) could be missed [G].
  - A second in-memory pass listed the pages that differ after dropping ticker and date words.
- **Build:**
  the previous agent built the site,
  not I.
  The log and `dist/` are consistent with a complete build,
  but I did not rebuild to compare.
- **Issue judgements:**
  every "no visitor effect" for the code-structure issues rests on titles and bodies only [S].
- **Unopened screenshots:**
  the saved screenshots listed as "not opened" under D2 and D3,
  and the three blocked-search ones (`en__w1280__light__search-pagefind-module-blocked.png`,
  `...-fragments-blocked.png`,
  `...control-nothing-blocked.png`),
  were never viewed.
  Their claims rest on DOM and console output,
  not on the pictures.

## Processes and units

I checked after the restart,
and all of this is [R]:
- `agent-browser --session aquati-survey-2026-12-02 close` and the same for `aquati-survey-firefox-2026-12-02` both printed `✓ Browser closed`.
  `agent-browser session list` printed `No active sessions`.
- Caddy was stopped earlier (unit `aquati-survey-caddy-2026-12-02d.service`,
  my four Caddy start attempts used suffixes none,
  `b`,
  `c` and `d`).
  `systemctl --user --no-ask-password list-units --all 'aquati-survey*'` lists no unit.
- Nothing listens on ports 4477 or 2019.
  `ps` shows no process matching `aquati-survey`,
  `agent-browser`,
  the Caddy binary,
  or a headless Chrome.
- **No process or unit that I started is left.**

I edited no tracked file and made no commit.
Everything I produced is in `keep/`,
apart from the scratch folders listed there.
