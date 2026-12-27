# Done

> **Quiet** since 2026-12-26.
> It works and stays in the workspace,
> but nobody starts work on it unasked.
> What a shared change breaks in it is repaired.
> [What quiet means](../../../doc/decision/when-a-package-is-active-quiet-paused-or-deprecated.md#quiet).

AI-powered task aggregator that surfaces what to do next based on location and focus context.

## How it runs

Client JS is bundled by tsdown as a separate build step (`pants --no-pantsd export-codegen //package/done/app:build.js.client`).
In development,
`pants --no-pantsd export-codegen //package/done/app:dev.site` watches source changes and restarts the process.

```sh
pants --no-pantsd export-codegen //package/done/app:build.js.client  # bundle client scripts
node src/server.ts        # start server (default database: ~/.local/share/done/done.db)
pants --no-pantsd export-codegen //package/done/app:dev.site         # development (auto-restart on src/ change)
```

## Browser tests

`src/user-flows.browser.test.ts` starts the source server against a disposable
SQLite database under the ignored `.cache` folder,
and drives the visible task and timer flows.
Build the app first,
then run the file in the Playwright container:

```sh
pants --no-pantsd export-codegen //package/done/app:build
pants --no-pantsd run //:test.browser -- package/done/app/src/user-flows.browser.test.ts
```

The cases cover the implemented task create,
edit,
search,
timer start and stop,
completion,
reload persistence,
the create-error toast,
and keyboard opening.

### Known product gaps

- A failed create shows its error toast,
   and the dialog's fire-and-forget save callback leaves the rejected request unhandled in the page.
- Unimplemented specification surfaces (AI suggestions,
   attachments,
   reminders,
   sync connectors,
   and the PWA service worker) are not asserted here.

## Architecture overview

Single h3 server process handling both page routes (HTML) and API routes (JSON).

1. **CSS**:
    h-css generates rule strings from typed declaration records;
    no separate compiler runs
2. **Client JS**:
    tsdown bundles one entry per page (inbox,
    in-progress,
    task-details,
    search,
    settings) via `pants --no-pantsd export-codegen //package/done/app:build.js.client`
3. **Server**:
    h3 `H3` route registration plus h3 static serving for built client assets from `dist/client/`
4. **Database**:
    SQLite (@tursodatabase/database) with Turso's native FTS index,
    initialized via side-effect import at startup
5. **Client**:
    Vanilla TypeScript with custom elements;
    reads server-embedded JSON from `<script id="page-data">`,
    builds DOM imperatively

## Mount prefix

The deployment spec puts the browser under `/u/<user-id>/` and has the reverse proxy strip that prefix before forwarding.
The proxy tells the app the stripped prefix in the `X-Forwarded-Prefix` request header on every proxied request.
The server validates it at the request boundary (`src/server/app-base-path.ts`),
refuses any value that is not a plain path with HTTP 400,
and embeds the normalized prefix in each page's `<meta name="done-base-path">`.
One address builder (`src/lib/base-path.ts` for the server and `src/client/lib/app-path.ts` for the browser) joins that prefix with every page link,
client navigation,
API request and bundle address,
so a root deployment sends no header and keeps root addresses.

## Monorepo dependencies

- `@monochromatic-dev/hyperscript-core`:
   h-css,
   h-html,
   h-dom factories

This package runs only within the Monochromatic monorepo.

## Decision: no ORM

Drizzle ORM was evaluated as the strongest TypeScript ORM candidate for this project.
It was rejected because the database layer relies heavily
on SQLite-specific features that Drizzle cannot model natively:

- **Native FTS index** (`USING fts`) and **`fts_match()`/`fts_score()`** functions for full-text search
- **`json_each()`** table-valued function for querying JSON arrays stored in columns
- **Partial indexes** (`WHERE due_date IS NOT NULL`,
   etc.)

Adopting Drizzle would mean writing some queries with the query builder and others as raw `sql` template escape hatches:
two query styles in one codebase.
That is worse than consistently using raw `@tursodatabase/database` everywhere.

The current approach uses named SQL constants extracted to the top of each file,
which keeps query text readable and scannable without introducing a second abstraction layer.

## CSS framework comparison variants

Done's UI is built with h-css (typed TypeScript composition;
see `PHILOSOPHY.css.md`).
One package re-implements the same product against another CSS framework,
so the approaches can be diffed side by side at the same scale of UI:

- [`package-paused/done/variant-postcss`](../../../package-paused/done/variant-postcss/):
  PostCSS `@mixin` + `@apply` (via `@monochromatic-dev/css-cli`)

It is paused,
so it no longer takes over the changes of this package,
and it is not intended to be shipped.
See each variant's README for the per-file differences.

## Further reading

- `PLAN.md`:
   Implementation plan with DB schema,
   AI prompts,
   and deployment details
- `SPEC.md`:
   Product specification (task model,
   screens,
   sync targets)
- `FRAMEWORK_EVALUATION.md`:
   Historical evaluation of vanilla TS plus Bun before the Node migration
- `PHILOSOPHY.css.md` (repo root):
   Why h-css over `@apply`,
   CSS-in-JS,
   and external CSS files
- `package/hyperscript/core/README.md`:
   h-css API reference
