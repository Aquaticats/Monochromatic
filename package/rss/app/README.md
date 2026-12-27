# RSS Reader

> **Quiet** since 2026-12-26.
> It works and stays in the workspace,
> but nobody starts work on it unasked.
> What a shared change breaks in it is repaired.
> [What quiet means](../../../doc/decision/when-a-package-is-active-quiet-paused-or-deprecated.md#quiet).

An RSS/Atom feed reader that converts feeds to an HTML interface with memoized updates.

## Features

- **Multi-format support**:
   reads both RSS and Atom feeds
- **OPML integration**:
   configure feeds using OPML files
- **Memoized pipeline**:
   time-bucketed and content-derived cache invalidation avoids redundant fetches
- **Embedded content**:
   safe rendering of feed descriptions in sandboxed iframes
- **Auto-dismiss**:
   items that become fully visible and then scroll completely out of view are automatically marked as ignored
- **Named reader page**:
   the served document carries the title `RSS Reader`

## Feed content safety

Feed item descriptions render inside an iframe whose `sandbox` attribute is empty,
so scripts,
event-handler attributes,
SVG scripts and forms carried by a feed cannot run in the reader.
The description iframe keeps harmless feed markup unchanged.
Each description iframe carries a `title` naming the item and its feed,
with fallbacks for untitled entries,
so assistive technology announces each frame distinctly.

An item whose top-level link is missing or empty renders its title as text with no anchor.
A link that is present becomes the title anchor only when it parses as an absolute `http:` or `https:` URL;
relative,
malformed,
and other-scheme links (including `javascript:` and `data:text/html`) fall back to `#`.
The same normalized link value is used by the navigation anchor,
the server's ignore-list filter,
and the browser's request to `POST /api/ignore/new`.
An item whose rendered href falls back to `#` carries a stable `data-item-identity` value computed from its metadata;
the browser sends that value as `itemIdentity` and the server filters on the same identity,
so a dismissed linkless item stays dismissed after rerender.

No workspace catalog library sanitizes HTML,
so description markup is isolated by the sandbox instead of rewritten;
unit tests cover script,
event-attribute,
`javascript:`,
SVG-script and harmless-article fixtures
(`src/html-item.unit.test.ts`).

## Architecture

Pull-based memoized pipeline triggered on each page request:

```text
OPML URLs -> Fetch OPML texts -> Parse outlines -> Fetch feeds -> Sort items -> Filter ignored -> Render HTML
```

Two memoize layers with distinct salt strategies:

- **Fetch layer**:
   time-bucketed salt (`date % interval`),
   so feeds are re-fetched only when the interval window advances
- **Render layer**:
   salt combines fetch time bucket + ignore file content,
   so rendering updates when either feeds or ignore list change

### Core modules

- **`opmls.ts`**:
   reads and validates OPML source URLs from environment
- **`outline.ts`**:
   fetches OPML files and extracts feed outlines
- **`feed.ts`**:
   fetches and parses RSS/Atom feeds
- **`item.ts`**:
   extracts,
   normalizes,
   and sorts feed items
- **`html.ts`**:
   renders items to HTML,
   filtering out ignored entries
- **`interval.ts`**:
   configurable time-bucket for fetch cache invalidation
- **`index.ts`**:
   memoized pipeline orchestration and HTTP server

## Configuration

### Environment variables

Create a `.env` file in the project root:

```bash
# Comma-separated list of OPML file URLs
OPMLS=file://./package/rss/app/src/monitor.opml
# TCP port as a decimal integer from 0 to 65535 (default: 4112; 0 asks the operating system to choose a free port)
RSS_PORT=4112
# Fetch cache interval in milliseconds as a positive decimal integer (default: 300000 = 5 minutes)
RSS_FETCH_INTERVAL_MS=300000
# Directory for dismissed-story JSONL files (default: the package's ignore/ folder)
RSS_IGNORE_PATH=/var/lib/rss/ignore
```

Both numeric variables are validated when the server module loads.
Empty text,
negative,
fractional,
whitespace-padded,
and out-of-range values stop startup instead of freezing the fetch cache salt.

### OPML format

```xml
<?xml version="1.0" encoding="UTF-8"?>
<opml version="2.0">
  <head>
    <title>Feed Collection</title>
  </head>
  <body>
    <outline text="Category Name">
      <outline text="Feed Name" type="rss" xmlUrl="https://example.com/feed.xml" htmlUrl="https://example.com/"/>
    </outline>
  </body>
</opml>
```

## API endpoints

- `GET /`:
   serve the RSS reader interface
- `POST /api/ignore/new`:
   mark a feed item as ignored

## Usage

1. Configure your OPML file with desired RSS/Atom feeds
2. Set the `OPMLS` environment variable to point to your OPML file(s)
3. Start the server:
    `pants --no-pantsd export-codegen //package/rss/app:dev`
4. Visit `http://localhost:4112` to view your feeds

## Browser test

`src/reader.browser.test.ts` runs the server from a disposable copy of this package
(it keeps the dismissed stories beside its own source),
feeds it from a stand-in server on the same machine,
and reads,
clicks and scrolls the page in a browser.
Build first,
then run it in the Playwright container:

```sh
# from the repository root
pants --no-pantsd export-codegen //package/rss/app:build
pants --no-pantsd run //:test.browser -- package/rss/app/src/reader.browser.test.ts
```

## Technical details

- Built with h3's `H3` router and `serve()` helper for the HTTP server
- Uses h-html for string-based HTML generation
- Supports both HTTP and file-based OPML sources;
   relative file URLs use
   `file://./` or `file://../` and need a discoverable `.env`
- Salted memoize caching with automatic invalidation
