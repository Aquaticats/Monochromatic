# The sweep of a built site

Unapproved and non-final.
Written 2026-12-03 by a Pi run on DeepSeek for the design's Part 2,
step 10 item 4 and step 12
(`DESIGN.site-update-of-2026-12.md`).
The owner has declared nothing here complete.

The sweep loads every page of a built tree in a real browser,
at two viewport widths and in two colour schemes,
and writes what each load measured.
It is the measurement the design's "every defect a visitor can see is fixed" rests on:
the publish workflow runs it on the artifact that will ship,
and it blocks the publish on anything it finds.

It measures five things a visitor can see:

- **overflow:**
  how far a page runs past the viewport,
  and which elements cause it;
- **contrast:**
  every text run's computed colour beside the background painted behind it,
  with the ratio it reaches and the ratio its font size needs;
- **broken images:**
  every image is asked to load and decode,
  and one that does not decode is a finding,
  because a file whose bytes no decoder reads answers 200 and logs nothing
  (the publish of 2026-12-04 served a Git LFS pointer for every image,
  and no other rule here saw it);
- **errors and failed requests:**
  console calls at `error`,
  uncaught page errors,
  and requests to the swept build that answered neither 2xx nor 3xx;
- **reported,
  not fatal:**
  accessible names that more than one element carries,
  and the colour custom properties the document declares.

## Running it

```sh
# the whole sweep of a build: 120 pages at 320px and 1280px, light and dark, 480 loads
pants --no-pantsd run //:node -- \
  package/ssg/aquati.cat/sweep/run-the-sweep-over-a-build.ts \
  --dist package/ssg/aquati.cat/dist

# the control: red on a tree with planted defects, green on a clean one
pants --no-pantsd run //package/ssg/aquati.cat:test.sweep.control
```

`--dist` is the only required word.
A relative `--dist` is tried against the folder the program is started in,
then the folder the caller's shell stood in,
then the pnpm workspace root,
and the first folder that holds it wins
(`--dist package/ssg/aquati.cat/dist` works from a shell at the repository root,
and `--dist dist` works from `package/ssg/aquati.cat`).
The others,
each with its default:

- `--out <dir>`,
  where `summary.json`,
  `report.md`,
  one `page-measurements-width-<n>-scheme-<scheme>.jsonl` per arm,
  and `served-by-caddy/` (the wrapper Caddyfile and Caddy's own state) go;
  default is `sweep-report/` beside the swept tree,
  which is git-ignored;
- `--widths 320,1280` and `--schemes light,dark`,
  one arm per pair;
- `--session <name>`,
  the prefix of the arms' browser sessions,
  one per arm (`<name>-<width>-<scheme>`),
  each closed when the sweep ends;
- `--settle-ms 250`,
  how long each page settles before the probe measures it;
- `--command-timeout-ms 90000`,
  how long one `agent-browser` call may take;
- `--deadline-ms 900000`,
  when the whole sweep stops opening pages.

The sweep writes the report before it fails,
so a red run leaves its evidence behind.
A page the deadline left unmeasured is a finding of its own,
never a silent hole in the numbers.

## What it needs, and what it does not prove

- `agent-browser` (0.45.0 in `chromapm.lock.json`,
  driving Chrome 158 headless on this machine) and `caddy` (2.11.9 from the toolchain lock) must be on `PATH`;
  the sweep installs neither.
  Both are lock rows,
  and the workflow's `build` job installs them with `./.github/actions/repo-tools-setup`,
  which also runs `agent-browser install --with-deps` for the browser the tool drives.
  That step is in `.github/workflows/site-publish.yml`,
  which runs the control and then the sweep.
- The tree is served on a loopback port the sweep picks,
  with `try_files` for clean URLs and `file_server { precompressed }`,
  which is the request shape the checked-in site block gives.
  `test:caddy-block` will own that serving when it lands;
  on this branch it does not exist,
  so `serve-a-built-tree-with-caddy.ts` carries a wrapper of its own and loses the claim
  that the sweep exercises the checked-in block itself.
- It measures what a load shows.
  A control a visitor has to click (the search box growing at 320px,
  a quiz marking an answer) is outside it.
- `agent-browser console` reports what a page calls `console`,
  not what the browser itself reports,
  so a font parse error or a content-security warning is not counted.
- The duplicate-name list approximates the accessibility tree's names from `aria-label`,
  `aria-labelledby`,
  `alt` and text;
  it does not run the browser's accessibility name computation.

## What a sweep of this branch's own build measured on 2026-12-03

A snapshot,
not a claim about any later build:
the numbers change with the content,
and the report beside each run is what a publish is judged on.
A fresh build of this branch (`build:site` reporting "generated 120 pages") was swept by the four arms above,
480 loads:

- every load measured,
  none left unmeasured by the deadline;
- nothing fatal except **overflow**,
  which two pages carry at 320px in both schemes:
  `/en/magicbread` and `/ca/magicbread` run 253px past a 320px viewport
  (a Figma link 573px wide,
  the survey's D5),
  and `/ca/web-resources` runs 28px past it with no element's box past the viewport (D8);
- no contrast finding:
  every text run cleared the ratio its size needs,
  where the survey measured the post-card dates at 3.34:1
  (`src/style/tokens.ts` now gives the light scheme's `--color-muted` as `#666`);
- 488 duplicate accessible names,
  reported and not fatal,
  from navigation and language links a page repeats,
  and from a post card's link and its heading carrying the same title.

The control above is what makes those numbers worth reading:
the planted tree fails on exactly the two kinds it plants.

## The files, in the order each depends on the one before

- `page-metrics.ts`,
  the in-page probe,
  sent to the browser as source text because a page cannot load a module;
- `browse-with-agent-browser.ts`,
  one `agent-browser` command,
  run and answered,
  and the session's close;
- `read-an-agent-browser-answer.ts`,
  the `--json` envelope and the shapes a payload is checked against,
  so an unreadable answer is never read as data;
- `read-the-answers-of-one-load.ts`,
  the four answers a load leaves,
  as records;
- `sweep.ts`,
  one arm:
  the four clears and loads of a page,
  and `runSweepArm`;
- `serve-a-built-tree-with-caddy.ts`,
  the loopback server and its teardown;
- `read-the-page-list-of-a-build.ts`,
  the page paths a tree serves;
- `findings-of-a-page-load.ts`,
  what a record shows,
  and which findings block a publish;
- `summarize-the-sweep.ts`,
  the summary and the report a reader quotes;
- `read-the-sweep-command-line.ts`,
  the task's words and their defaults;
- `run-the-sweep-over-a-build.ts`,
  the task's program:
  serve,
  four arms,
  report,
  verdict;
- `run-the-control-of-the-sweep.ts`,
  the control,
  and its two fixtures.

`fixtures-of-a-build-with-planted-defects` holds a box 900px wide,
which runs past a 320px viewport and not a 1280px one,
a date at 2.85:1 on white,
which fails in the light scheme and passes in the dark one,
and an image whose bytes are a Git LFS pointer,
as a data URL,
which fails to decode in every arm.
`fixtures-of-a-clean-build` holds nothing planted and one image that decodes.
The control requires the sweep to fail on the first,
naming overflow,
contrast and the broken image in the arms where each is planted,
and to pass on the second,
which is what keeps a sweep that fails everything from passing for a sweep that works.

## Why the probe carries a line-limit suppression

`page-metrics.ts` `measurePage` is not a module.
`measurePageCallSource` sends its own source text to the page,
so every helper and every constant it names has to be declared inside it,
and Node strips its types before the string is built,
so nothing inside it may depend on a type at runtime.
`eslint/max-lines` counts a file,
and a probe that carries all of its own helpers does not fit one,
so the file opens with `/* oxlint-disable eslint/max-lines */`,
and this section is the reason a reader is owed
(`AGENTS.md` rule `LN3`:
a suppression carries a doc that names the rule and the value it would otherwise lint).

## Why two probe helpers carry a `consistent-function-scoping` suppression

`unicorn/consistent-function-scoping` reports a function declared inside another
that captures nothing from it,
and its remedy is "move `X` to the outer scope" (the message the rule prints for `paintsBox`,
verbatim).
`paintsBox` and `paintsText` are the two helpers that capture nothing:
each reads its parameter and nothing else.
Moving either outside `measurePage` would leave a name the page cannot resolve,
which is the one thing this file exists to avoid.
The rule has no option that keeps a nested function,
and turning it off for the package would loosen a lint rule
(`AGENTS.md` rule `LN7`:
a rule is never loosened without prior approval),
so each declaration carries its own `oxlint-disable`/`oxlint-enable` pair with the reason beside it.
The probe's other helpers need no suppression:
each closes over a constant or a canvas the probe declares,
so none of them is reported.

## Why the sweep's loops carry `no-await-in-loop` suppressions

`package/config/oxlint/src/rule/correctness.ts` enables `eslint/no-await-in-loop` as a warning,
and this package's lint fails on warnings.
The rule has no options and no allow-list,
and every loop it reports in this folder is one where the wait is the design:

- `sweep.ts` `runSweepArm` measures one page at a time through one `agent-browser` session:
  a load,
  its four answers and the record line that appends them finish before the next page is opened,
  and the arm's deadline is read between two pages,
  which is what leaves the rest of the list unmeasured.
- `run-the-sweep-over-a-build.ts` `sweepBuild` runs every width and scheme arm at once,
  each in a browser session of its own over the one served build,
  waits for all of them to settle,
  and writes the report from the arms' results in their declared order
  (the owner,
  2026-12-06:
  "Run passes side by side (Recommended)";
  at four CPUs four arms took 41.6 s where one after another took 147 s and 140 s).
- `serve-a-built-tree-with-caddy.ts` waits for a started `caddy` to answer its own root,
  and then for the process to end when it is stopped:
  each probe has to read what the previous one left,
  and the pause between two probes is the whole body of the wait.
- `read-the-sweep-command-line.ts` `buildTreeAt` tries the candidate folders in the caller's order of likelihood and
  stops at the first that holds the tree,
  so a later folder must not be probed before an earlier one answered.

Each loop opens with `/* oxlint-disable eslint/no-await-in-loop -- <reason> */` and closes with its `oxlint-enable`,
which is the shape this repository uses for that rule.

## Why the numbers a flag carries keep their parser

`unicorn/prefer-number-coercion` asks for `Number(text)` and `Math.trunc(Number(text))` where
`read-the-sweep-command-line.ts` reads `Number.parseInt(text, 10)`.
The two do not read the same word.
`parseInt` reads the digits a word opens with,
so `--settle-ms 250ms` has always meant 250 ms here,
and `1e3` has always meant one ms.
`Number` reads the whole word,
so `250ms` would become `NaN` and refuse a flag that used to be read,
and `1e3` would become a thousand milliseconds.
Both statements therefore keep `Number.parseInt`,
with the rule disabled on that one statement and this reason beside it.

## Why the computed font size is read with `parseFloat`

`unicorn/prefer-number-coercion` asks for `Number(style.fontSize)` where the probe reads
`Number.parseFloat(style.fontSize)`.
A computed font size is a length,
and the browser serializes it with its unit (`16px`).
`Number('16px')` is `NaN`,
and a `NaN` size would make every run look smaller than the large-text threshold,
so every large run would be measured against the 4.5:1 that small text needs and be reported as a contrast finding.
The reading therefore keeps `parseFloat`,
with the rule disabled on that one statement and the reason beside it.
