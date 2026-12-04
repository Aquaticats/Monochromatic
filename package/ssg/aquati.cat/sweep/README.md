# The sweep of a built site

Unapproved and non-final.
Written 2026-12-03 by a Pi run on DeepSeek for the design's Part 2,
step 10 item 4 and step 12
(`DESIGN.site-update-of-2026-12.md`).
The owner has declared nothing here complete.

The sweep loads every page of a built tree in a real browser,
at two viewport widths and in two colour schemes,
and writes what each load measured.
It is the measurement the design's
"every defect a visitor can see is fixed" rests on:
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
mise run //package/ssg/aquati.cat:test:sweep -- --dist dist

# the control: red on a tree with planted defects, green on a clean one
mise run //package/ssg/aquati.cat:test:sweep:control
```

`--dist` is the only required word.
`mise run` starts the task in the package's folder,
so `--dist dist` names this package's build;
a path typed against the shell's own folder also works,
because a relative `--dist` is tried against the task's folder,
then the caller's,
then the monorepo root,
and the first folder that holds it wins
(`--dist package/ssg/aquati.cat/dist` from a shell at the repository root,
for example).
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
  the browser session the arms share,
  closed when the sweep ends;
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

- `agent-browser` (0.45.0 in `toolchain.lock.json`,
  driving Chrome 158 headless on this machine) and
  `caddy` (2.11.9 from the toolchain lock) must be on `PATH`;
  the sweep installs neither.
  Both are lock rows,
  and the workflow's `sweep` job installs them with `./.github/actions/repo-tools-setup`,
  which also runs `agent-browser install --with-deps` for the browser the tool drives.
  That step is in `.github/workflows/site-publish.yml`.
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
- The duplicate-name list approximates the accessibility tree's names
  from `aria-label`,
  `aria-labelledby`,
  `alt` and text;
  it does not run the browser's accessibility name computation.

## What a sweep of this branch's own build measured on 2026-12-03

A snapshot,
not a claim about any later build:
the numbers change with the content,
and the report beside each run is what a publish is judged on.
A fresh build of this branch (`build:site` reporting "generated 120 pages")
was swept by the four arms above,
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
  and from a post card's
  link and its heading carrying the same title.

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
  the `--json` envelope and the shapes a payload is checked
  against,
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
