# aquati.cat

Static site generator for the Aquaticat blog.
Converts MDX content into flat HTML pages served by Caddy with clean URLs.

[Write, preview and publish a post](#content-authoring).

## Architecture

The build pipeline runs as a sequence of Pants targets (`pants --no-pantsd export-codegen //package/ssg/aquati.cat:build`):

1. **Client JS** (`build:js:client`):
    bundle client-side scripts via rolldown.
    Localized UI text is rendered at build time via `@monochromatic-dev/i18n-compose-core`
    (no codegen step),
    with per-locale label tables in `src/i18n/`
2. **Site generation** (`build:site` / `src/build.ts`):
    loads MDX from `src/content/{lang}/`,
    validates frontmatter with Valibot,
    processes changed files through a remark/rehype pipeline (with SHA-256 content caching),
    pre-computes syntax highlight ranges via Lezer,
    generates HTML pages from h-html templates,
    generates CSS from h-css declarations,
    generates RSS feeds per language via feedsmith,
    copies static assets from `public/`
3. **Post-processing** (`build:postprocess` / `src/build/postprocess.ts`):
    pagefind indexes `dist/` in parallel with fingerprint phases 1+2 (leaf assets + CSS);
    phase 3 (HTML reference rewriting) runs after both complete
4. **Compression** (`build:compress`):
    compresses `dist/` with zstd

`build` runs these steps,
with the library bundle after the client bundle,
in a folder of its own beside `dist/`
(`src/build/build-the-site.ts`),
then renames each file into `dist/`,
pages last,
and removes what it did not make.
`dist/` is never emptied:
a file both the last build and this one make is there at every instant,
a build that fails leaves the last site as it was,
and two builds of one checkout can run at once.
A step run by itself writes into `dist/`.

## Commands

The committed [`BUILD`](BUILD) file defines this package's tasks.
Run one with `pants --no-pantsd export-codegen <target>`.
`build.postprocess` and `build.search` expect a prior `pants --no-pantsd export-codegen //package/ssg/aquati.cat:build.site`;
`build` runs the full pipeline.

## Speed tests

`src/build/how-fast-the-site-build-answers-an-empty-site.unit.test.ts`
runs `src/build.ts` in a disposable empty repository with the favicon targets present
and bounds its processor time against an empty Node program writing the same lines.
`src/build/time-to-turn-made-up-articles-into-pages-grows-with-their-content.unit.test.ts`
checks that each doubling stays within three times the base time
for page writes over many articles,
tag grouping over many articles,
loading a folder of made-up article files,
rendering one long article,
highlighting one long code block,
and writing a feed of many entries.
Made-up article files live in a disposable fixture under the package's `.cache`.

## What a publish tests before it releases

Unapproved and non-final.

The `build` job of `.github/workflows/site-publish.yml` runs every test this package declares,
and the `release` job,
the first step that cannot be undone,
starts only when all of them passed:

- the file `test.caddy-block` runs,
  the checked-in Caddy block serving the built tree,
  started outside that target's sandbox:
  the sandbox needs the store packages of every workspace package it holds,
  which the job's filtered install does not bring;
- `test.sweep.control`,
  which shows the sweep fails on planted defects and passes a clean page;
- the sweep,
  over every page of the built tree;
- every `*.unit.test.ts` file,
  which is what `test.unit` runs,
  the one file of `test.cloudfront-function` among them.

The unit files run after the site build,
where it left `dist/`,
so a file that reads a built file reads the one that ships
(the client bundle under its hashed name).
The workflow starts them with the program `test.unit` runs rather than the target,
which would first build `dist/client/` again and take the hashed bundle out of the tree.

## Content authoring

For an English post at `/en/a-walk-in-the-snow`,
create `src/content/en/a-walk-in-the-snow.mdx` in this package.
Use [On Humanity](src/content/en/on-humanity.mdx) as a short template
or see [Using MDX](src/content/en/mdx.mdx) for more examples.

```mdx
---
# src/content/en/a-walk-in-the-snow.mdx
title: "A walk in the snow"
description: "What I noticed on the way home."
tags:
  - photography
---

The first thing I noticed was how quiet it was.

## On the way home

I stopped to take a picture.
```

Write Markdown after the closing `---`.
The site uses `title` as the page heading and adds the post to the language index,
tag pages and RSS feed.
Choose tags from [the site's tag list](src/i18n/tag-names.ts).
If you introduce a new tag,
give it a display name in `en`,
`ca` and `zh` in that file before building.

For a translation,
use the same filename in `src/content/ca/` for Catalan or `src/content/zh/` for Chinese.

### Preview a post

Run these commands from the repository root.

```sh
# package/ssg/aquati.cat/BUILD
pants --no-pantsd export-codegen //package/ssg/aquati.cat:build
pants --no-pantsd export-codegen //package/ssg/aquati.cat:dev.serve
```

Open `http://localhost:4321/en/a-walk-in-the-snow` with your filename in place of `a-walk-in-the-snow`.
After editing,
rerun the build in another terminal and refresh the page.

### Publish a post

Commit the file when it is ready.
The first commit sets the publication date.
Pushing to `main` alone leaves the live site unchanged.

1.  Once the commit is on GitHub's `main` branch,
    copy its full hash (`git rev-parse HEAD` if it is your current commit).
2.  Open [site-publish](https://github.com/Aquaticats/Monochromatic/actions/workflows/site-publish.yml)
    and select **Run workflow** on `main`.
3.  Paste the hash into **Full commit hash to publish**.
    Clear **Build,
    test and sweep only,
    no release,
    no mirror write** to publish.
    Leave **Upload every file** unchecked.
4.  Select **Run workflow** and check that `verify` passes.
    Open the post on `aquati.cat` at the same path you previewed.

### Publication and update dates

`published` and `updated` are **not** authored in frontmatter.
They are derived from git history at build time in `src/lib/git-dates.ts`:

- `published`:
   author date of the file's first commit,
   whatever it changed,
   from `git log --follow --diff-filter=AM`
- `updated`:
   author date of the newest commit that changed the post's words or the characters inside a fenced code block,
   from the same query

Full post pages render both dates with `<time datetime="...">` elements,
Open Graph article metadata exposes `article:published_time` and `article:modified_time`,
and RSS feeds use git-derived `updated` dates
for item `<pubDate>` plus channel `<pubDate>` and `<lastBuildDate>`.

Legacy `date`,
`published`,
or `updated` frontmatter fields are ignored
for rendering.
When present,
the build compares their calendar date against the corresponding git-derived date and logs a warning if they diverge.
This preserves git history as the source of truth while surfacing stale hand-authored metadata during migrations.

Both queries use `--follow` so renames preserve the original publication date.
The query uses `--diff-filter=AM` so a commit that only moved the file is dropped.
The build then compares each commit's revision with its parent's,
collapsing runs of white space and line breaks outside fenced code blocks;
a commit whose words did not change is dropped by itself,
and white space inside a fenced code block counts as content.
A CRLF line ending inside a code block compares the same as LF.
A post whose history holds no word-changing commit keeps the date of its first
commit rather than falling back to the file's mtime.
`src/lib/updated-date-skips.ts` still lists mechanical commits that do change characters,
each with a comment stating what it changes and the commit it stands
for;
adding an entry is the whole opt-out for such a commit.
One limit comes from git:
a commit that both moved the file and changed it scores as a rename,
so the query drops it and its date never reaches `updated`.

### Fallbacks

- You can preview a new post before committing it.
  The preview uses the file's modification time for both dates until the first commit.
- Shallow clones (common in CI) lack the oldest commits needed for `published`
  and may cut off the newest word-changing commit.
  When `git rev-parse --is-shallow-repository` reports `true`,
  the full commit list and any missing revision text are fetched via the GitHub REST API through `gh api`
  (requires `gh` auth and an `origin` remote on github.com),
  applying the same word comparison so the dates match a full clone.

### Caching

Resolved dates are persisted in `.cache/build-manifest.json` alongside the current `HEAD` commit SHA.
On the next build,
if `HEAD` has not moved,
cached dates are reused without re-spawning `git log`.
When `HEAD` has moved,
dates are re-derived for every post.
An edit to the skip list or to the date code re-derives them too,
because the pipeline fingerprint hashes the contents of every matched pipeline source file.

## Syntax highlighting

Fenced code blocks are syntax-highlighted via the CSS Custom Highlight API.
Lezer parsers run **at build time** in a rehype plugin (`src/lib/rehype-highlight.ts`),
which embeds per-group character offsets as `data-hl-<group>` attributes on `<code>` elements.
The client script (`src/client/index.ts`) reads those offsets,
maps them to DOM Range objects,
and registers CSS Custom Highlights.

No Lezer code ships to the browser.
The client bundle is ~1.8 KB (single file) versus ~313 KB (9 files) when parsers ran client-side.
The `data-hl-*` attributes add ~1.1 KB compressed across all pages:
a 99.4% net reduction in total transfer size for syntax highlighting.

## Output

Built files go to `dist/` as flat HTML with Caddy `try_files` providing clean URLs.
Cache manifest lives at `.cache/build-manifest.json`.

## CloudFront mirror

`amazon.aquati.cat` and `mirror.amazon.aquati.cat` serve their own copy of each build
from a private S3 bucket read through Origin Access Control,
since step 17 of [`HANDOVER.first-publish-setup-and-publish.md`](HANDOVER.first-publish-setup-and-publish.md)
switched the distribution on 2026-12-04.
Until then they reached the primary Caddy origin through a native origin Host/SNI override.
One certificate covers both names.
The hostname was `aws.aquati.cat` until 2026-10-09.
The independently deployed function,
verification results,
and rollback boundary are documented in [`cloudfront/README.md`](cloudfront/README.md).
The site build does not deploy this CloudFront function.
DNS and certificate authority records for both names are in
[`doc/troubleshooting/aws-cloudfront-mirror.md`](../../../doc/troubleshooting/aws-cloudfront-mirror.md).

## Images

Each photo lives under `src/content/` as a raster source paired with an AVIF counterpart of the same basename.
`pants --no-pantsd export-codegen //package/ssg/aquati.cat:format.images` scans for any raster format sharp can decode
(PNG,
JPEG,
TIFF,
WebP,
GIF,
HEIC,
JXL,
JP2,
PPM,
PFM,
EXR,
HDR;
see `RASTER_GLOB` in `src/image/format.ts`) and generates missing AVIFs via `src/image/convert.ts`.

Both the source raster and its AVIF are copied to `dist/` and fingerprinted independently.
Pages reference the AVIF for transfer efficiency;
the source stays reachable under its fingerprinted URL so readers who want the original
(for download,
print,
or closer inspection) can retrieve it directly.

When committing an AVIF source by hand,
encode with `yuv420p` chroma subsampling.
`yuv444p` balloons file size with no perceivable benefit for photographic content:
`winter-tree.avif` was originally shipped at `yuv444p` quality 100 and was 2.2 MB
for a 2048x1365 image;
re-encoding at CRF 28 yuv420p produced a 385 KB file with no visible quality loss.

## Fonts

Four variable woff2 fonts ship with the site:

- `inter.woff2` + `interItalic.woff2`:
   body text
- `monaspaceNeon.woff2`:
   code blocks
- `materialSymbols.woff2`:
   icon font

The full upstream files live in `fonts-source/` (committed,
not copied to `dist/`).
`pants --no-pantsd export-codegen //package/ssg/aquati.cat:format.fonts` reads each upstream file,
scans `src/**/*.{ts,mdx,md}` for the characters actually in use,
runs each font through the three-stage `wawoff2` (WOFF2 decode) → `hb-subset-wasm`
(harfbuzz subset) → `woff2-encode-wasm` (WOFF2 re-encode) pipeline,
and writes the result to `public/` where `build:site` picks it up as a regular static asset.
The source scan and icon-name list are sorted before subsetting,
so the same source tree produces identical WOFF2 bytes in every checkout.
Variable axes (`wght`,
`opsz`,
`FILL`,
`GRAD`) are preserved.
The STAT table is dropped during subsetting:
hb-subset-wasm's HarfBuzz build (`HB_NO_STYLE`) prunes the name records STAT's axis-value entries reference
while passing STAT through,
so Firefox's font sanitizer logged those dangling nameIDs as console errors before discarding the table anyway,
and no browser renders from STAT (fvar/gvar carry the variable axes).
Dropping STAT leaves the subset nonconformant as a variable font,
the tradeoff recorded with the full trace in `doc/troubleshooting/hb-subset-stat-dangling-nameids.md`;
`font-subset-options.unit.test.ts` checks the shipped fonts and one real subset call for dangling STAT references.

Subsetting is **not** part of `build`.
It takes a few seconds and its input
(source files + upstream fonts) changes infrequently,
so it is a format task run on demand.
Re-run `format:fonts` when:

- you add an `icon('name')` call for a new Material Symbols icon
- you add non-ASCII characters (e.g. CJK) to MDX content or i18n strings
  that need to render in Inter or Inter Italic
- you replace an upstream font in `fonts-source/`

The subsetted `public/*.woff2` files are the artifacts the site ships and are committed alongside source.

### Material Symbols

Icons render by **PUA codepoint**,
not by ligature.
A site-local helper at `src/lib/icon/icon.ts` resolves a ligature name (e.g. `'info'`) to
the single-codepoint string it maps to in the upstream Material Symbols
codepoints table (`src/lib/icon/material-symbols-outlined.codepoints`,
one `name hex` pair per line):

```ts
import { icon, } from '../lib/icon/icon.ts';

h({
  tag: 'span',
  class: 'material-symbols-outlined',
  text: icon('info',),
},);
```

Rendering by codepoint (rather than letting the browser shape a ligature
from the icon name) is what makes tight subsetting possible:
harfbuzz's layout closure would otherwise retain every icon whose name can be
spelled from the letters present in source,
which is essentially the whole font.
With PUA codepoints as input,
only the specific glyphs requested are retained;
the subsetted icon font is a few KB regardless of how many icons the upstream font provides.

`format:fonts` enumerates icons in use by scanning source for the literal pattern `icon('NAME')`.
Keep call-site arguments as string literals (never `icon(variable)`) so the scanner picks them up.
An unknown icon name throws at `format:fonts` time.

## Asset fingerprinting

All static assets in `dist/` are renamed with a 10-character content hash
before their extension (e.g. `styles.f1da372f3a.css`,
`inter.693b77d4f3.woff2`).
References in HTML,
CSS,
and `manifest.webmanifest` are rewritten to match.

This runs as a post-processing step (`src/build/postprocess.ts`) in three phases
to respect the dependency chain between assets:

1. Leaf assets:
    images,
    fonts,
    JS,
    favicons (no outgoing references to other hashable assets)
2. CSS:
    rewrite font `url()` references with hashed names from phase 1,
    then hash the CSS itself
3. Reference rewriting:
    replace original basenames with hashed basenames in all HTML files and `manifest.webmanifest`

Phase 3 uses basename-level `replaceAll` (e.g. `inter.woff2` -> `inter.693b77d4f3.woff2`),
which handles both absolute paths (`/inter.woff2`) and relative paths (`../glass-collection.avif`)
without needing to parse HTML.

Excluded from fingerprinting:
HTML (entry points),
MDX source files,
`pagefind/` (manages its own hashing),
`robots.txt`,
RSS feeds,
PDFs,
`manifest.webmanifest` (rewritten but not renamed,
since PWA expects a stable URL),
and PDFs,
which keep one stable address,
because a resume or a CV is linked from a search result,
an email or a saved page,
and those keep pointing at the name they hold.

**Cache headers**,
set by the server block at [`caddy-site-block/Caddyfile`](caddy-site-block/Caddyfile):

- Fingerprinted assets:
   `Cache-Control: public, max-age=31536000, immutable`
- Everything else,
   HTML included:
   `Cache-Control: no-cache` (revalidate with ETag every request)
- An error response:
   `Cache-Control: no-store`,
   so a missing fingerprinted name is not pinned for a year

That file is the block the origin's Caddy holds;
only its content is pasted there,
never the `tls13` stand-in beside it,
which exists so `caddy adapt` resolves the import.
The package's own `Caddyfile` carries the same shape over `dist/` for a local preview.

`pants --no-pantsd export-codegen //package/ssg/aquati.cat:test.caddy-block` serves the block with Caddy over a throwaway `dist/`
and asserts each class above,
plus the not-found page,
as responses.

A missing or removed address answers `dist/404.html`
(`src/page/not-found.ts`),
written once and in English,
since the server cannot know the language of a reader who asked for nothing.

Stale fingerprinted files from previous builds are cleaned up automatically
before each fingerprinting run.

## Owner answers of 2026-11-10

- Asked which colours the quiz verdicts should use (issue 1540),
  the owner answered at 2026-11-10T08:16:10-05:00:
  "Green and red tokens (Recommended)".
  So the held branch `fix/ssg-aquati-cat-ready-bugs` lands as it stands.

## The quiz verdict and the callout accents, built 2026-12-03

Unapproved and non-final:
a round built the design's step 6
(`DESIGN.site-update-of-2026-12.md`,
"Contrast and a second channel") and measured it;
the owner has declared none of it complete.

A picked quiz option names its verdict twice over:
the theme's `--color-ok` or `--color-err` hue,
and the locale's own word beside a Material Symbols check or close icon,
hidden until the option is picked.
`QuestionRadio` and `QuestionCheckbox` take the page locale the way `CalloutAlert` does,
bound by `createMdxComponents`.

Each callout kind sets a `--callout-accent` from a theme token
and widens the leading border its prose styles already draw.
The tip and caution callouts reuse the quiz's verdict tokens,
so one green and one red mean the same thing site-wide,
and note,
important and warning name tokens of their own.

Measured through `agent-browser` on a build served locally at 2026-12-03,
as WCAG 2.1 contrast against the rendered surface for normal-size text:

- Verdict label,
  light scheme:
  right 4.72:1,
  wrong 6.09:1.
- Verdict label,
  dark scheme:
  right 11.86:1,
  wrong 7.47:1.
- Callout indicator,
  light scheme:
  note 6.31:1,
  tip 4.72:1,
  important 6.68:1,
  warning 6.67:1,
  caution 6.09:1.
- Callout indicator,
  dark scheme:
  note 11.46:1,
  tip 11.86:1,
  important 7.82:1,
  warning 12.38:1,
  caution 7.47:1.
- Post card date:
  3.34:1 before and 5.40:1 after in the light scheme;
  8.90:1 before and 7.26:1 after in the dark.
- Reference value the same probe reports for pure red on the light surface:
  3.76:1,
  the figure the 2026-12-02 survey gives,
  so the probe shows a failure as well as a pass.

The post card's tag links still read `--color-subtle`
and still measure 3.34:1 in the light scheme;
the design does not name them,
so they are left open.

## The page of other people's sites, built 2026-12-06

Unapproved and non-final:
built from the owner's answers of 2026-12-06
(`TODO.site-update-decisions-and-open-questions.md`,
"The page of other people's sites");
the owner has declared none of it complete.

`/<lang>/links` lists sites the owner finds worth a visit,
once per locale,
from `INTERESTING_SITES` in `src/page/interesting-sites.ts`.
It is not a post:
it has no MDX,
dates or tags.
Each entry is the site's own name from its main heading,
with the site's own `<html lang>`,
then one line in the page's language,
then the host the link leads to
(`src/component/site-link-list.ts`).

To add a site,
add an entry to `INTERESTING_SITES` with a line in every locale,
read the name and language from the site itself,
and put the lines to the owner before they are published:
they describe real people.

Every page's header links the page with a chain-link icon,
named by the label `interestingSitesTitle` for screen readers and on hover.
Every header control is one touch target square,
the theme toggle included,
and when the brand and the controls do not fit on one line the nav wraps to a line of its own,
as it does at 320 pixels.

The page shares the posts' folder,
so the build refuses a post named like it
(`PostNamedLikeTheSitesPageError`);
`INTERESTING_SITES_PAGE_NAME` in `src/lib/interesting-sites-page-name.ts` holds the name.

## Pants task environment declarations

Unapproved and non-final:
written while cutting this package over to Pants on 2026-12-19,
and extended when `.github/workflows/site-publish.yml` switched to Pants the same day.

`package.json` `pants.tasks` lists the environment names Pants copies into the package's generated tasks,
because a generated `BUILD` target receives only its `extra_env_vars` names.
Every task declares `FORBIDDEN_STRINGS_RULES`,
`PNPM_CONFIG_STORE_DIR`,
`SLINT_EMIT_DEBUG_INFO`
and `SLINT_ENABLE_EXPERIMENTAL_FEATURES`,
the repository environment names every task once inherited.
No site task reads one of those four names;
they stay because the cut-over probe compared the two runners.

`publish:fastly` also declares `FASTLY_API_TOKEN` and `FASTLY_SERVICE`.
`publish/fastly-task.ts` reads them from its environment or from the encrypted
`.env.local.json` through `@monochromatic-dev/env-local-json-core`,
handing the values only to the publisher child process.
The workflow's `fastly` job supplies them from the environment secret
`site-publish-fastly` and the repository variable `FASTLY_SERVICE`,
so a GitHub Actions run has no stored copy in `.env.local.json` and passes the names through by name.
Under the Pants decision record in `doc/decision/`,
section "A task's environment may be fixed in the program",
a credential is read from the encrypted store by the program where it can be,
and passing a name through is the exception taken with its reason here:
the CI secret exists only in the GitHub environment and no age key or stored copy exists there to read.

`publish:aws` declares `AWS_ACCESS_KEY_ID`,
`AWS_SECRET_ACCESS_KEY`,
`AWS_SESSION_TOKEN`,
`AWS_REGION` and `AWS_DEFAULT_REGION`.
`publish/aws-task.ts` reads them from its environment or the encrypted store
and hands them only to each `aws` child process.
The workflow's `configure-aws-credentials` step mints ephemeral OIDC credentials
for the `aws` job and exports these names,
so no stored copy exists in `.env.local.json` for CI and they pass through by
name for the same reason as the Fastly names:
they exist only in the job environment,
and the program reads the store only
when the environment lacks a name.

No other name the workflow sets needs a `pants.tasks` declaration:

- `BUILD`,
  `AWS_SITE_BUCKET` and `RELEASE_ASSETS` are shell variables the steps pass as command-line words to the program,
  which reads them from argv.
- `AWS_SITE_REGION` is passed to `configure-aws-credentials`,
  which exports `AWS_REGION` and `AWS_DEFAULT_REGION`,
  both declared on `publish:aws`.
- `INPUT_COMMIT` is set only on the workflow's stamp step,
  which runs a program of `package/monorepo-task/core-exec`
  that no task runs.

The workflow calls a generated target with no runtime words as
`pants --no-pantsd export-codegen //package/ssg/aquati.cat:<target>`
(`build`).
A task that needs runtime words runs its node program through the runnable root `system_binary` target,
because Pants's `run` goal runs runnable targets and not an `adhoc_tool`:
`pants --no-pantsd run //:node -- package/ssg/aquati.cat/<script> <words>`.
A local probe showed a generated `adhoc_tool` receives only a name in its `extra_env_vars` and not an undeclared one,
while `pants --no-pantsd run //:node -- ...` receives every workflow name from the invoking environment:
`BUILD`,
`AWS_SITE_BUCKET`,
`AWS_SITE_REGION`,
`RELEASE_ASSETS`,
`FASTLY_API_TOKEN`,
`FASTLY_SERVICE`,
`AWS_ACCESS_KEY_ID`,
`AWS_SECRET_ACCESS_KEY`,
`AWS_SESSION_TOKEN`,
`AWS_REGION`
and `AWS_DEFAULT_REGION`.

### Workflow lines not yet tried

Unapproved and non-final.
Two dry runs on 2026-12-24 (runs 51698786651 and 51699666659) ran the lines of the `build` job in GitHub Actions.
A dry run skips every job after it,
so none of these lines has run there;
the next real publish tries them:

```bash
# .github/workflows/site-publish.yml
node package/monorepo-task/core-exec/src/site-publish-create-release.ts
pants --no-pantsd run //:node -- package/ssg/aquati.cat/publish/aws-task.ts --build "$BUILD" --bucket "$AWS_SITE_BUCKET" --release-assets "$RELEASE_ASSETS"
pants --no-pantsd run //:node -- package/ssg/aquati.cat/publish/aws-task.ts --build "$BUILD" --bucket "$AWS_SITE_BUCKET" --release-assets "$RELEASE_ASSETS" --rewrite-all
pants --no-pantsd run //:node -- package/ssg/aquati.cat/publish/fastly-task.ts --build "$BUILD"
node package/monorepo-task/core-exec/src/site-publish-wait-for-origin.ts
pants --no-pantsd run //:node -- package/ssg/aquati.cat/publish/verify-task.ts --build "$BUILD" --base https://aquati.cat --base https://amazon.aquati.cat --base https://mirror.amazon.aquati.cat --base https://fastly.aquati.cat --base https://mirror.fastly.aquati.cat
```

Locally,
the `pants --no-pantsd run //:node -- ...` form ran the verify task's
`--only-content` mode to a pass and `pants --no-pantsd list
//package/ssg/aquati.cat::` named the generated targets the workflow calls.
No publish,
provider or deployment line was run.
