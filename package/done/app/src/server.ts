/**
 Application entry point.
 
 Boot sequence:
 1. Side-effect import of `./lib/db.ts` opens the SQLite database and runs migrations
 2. Start h3 HTTP server with page routes and API routes
 
 Client JS bundles are built separately via `pants --no-pantsd export-codegen //package/done/app:build.js.client` (tsdown).
 Global CSS and component styles are generated at runtime via h-css (inlined in JS bundles).
 
 Request lifecycle (page):
   browser GET "/" -\> `inboxPage()` -\> `renderPage()` -\> HTML shell response
   -\> browser loads `\<script src="/dist/client/inbox.js"\>` (served by static handler)
   -\> client script calls `readPageData()` to hydrate from the `\<script id="page-data"\>` JSON blob
   -\> client script imperatively builds DOM into `\<main id="app"\>`
 
 Request lifecycle (API):
   browser fetch POST "/api/tasks/:id/complete"
   -\> matched by h3 router -\> handler reads/writes DB -\> JSON response
 */
import {
  defineHandler,
  getRouterParam,
  H3,
  serve,
  serveStatic,
  type ServeStaticOptions,
} from 'h3';
import {
  readFile,
  stat,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  logger,
  tagged,
} from '@monochromatic-dev/logger-core/ts';
// oxlint-disable-next-line import/no-unassigned-import -- side-effect: opens SQLite database and runs schema migrations
import './lib/db.ts';
import {
  ARGUMENT_ABSENT,
  getArgumentValue,
} from './lib/args.ts';
import { APP_ROUTES, } from './lib/base-path.ts';
import { registerApiRoutes, } from './server-api-routes.ts';
import {
  basePathOf,
  withBasePathMiddleware,
} from './server/app-base-path.ts';
import { inProgressPage, } from './server/page/in-progress.ts';
import { inboxPage, } from './server/page/inbox.ts';
import { searchPage, } from './server/page/search.ts';
import { settingsPage, } from './server/page/settings.ts';
import { taskDetailsPage, } from './server/page/task-details.ts';
//region Logging

/**
 Logger for this module: server requests log through the shared logger so their
 records carry a tag and land in the same sinks as the rest of the app.
 */
const l = tagged({
  tag: 'done-server',
  l: logger,
},);

//endregion Logging


/**
 Default HTTP port when neither `--port=` nor `PORT` env var is provided.
 */
const DEFAULT_PORT = 3_000;

/**
 Radix for decimal integer parsing.
 */
const DECIMAL_RADIX = 10;

/**
 Resolved cache-metadata shape h3's `getMeta` contract returns; carries the
 `undefined` "missing file" case without a literal `T | undefined` annotation.
 */
type StaticMeta = Awaited<ReturnType<ServeStaticOptions['getMeta']>>;

/**
 Reads a static asset's bytes from disk relative to the working directory.
 
 @param id - Request path resolved by h3, relative to project root
 
 @returns File contents
 */
function readStaticContents(id: string,): ReturnType<ServeStaticOptions['getContents']> {
  return readFile(
    join(
      '.',
      id,
    ),
  );
}

/**
 Resolves size/mtime cache metadata for a static asset.
 
 @param id - Request path resolved by h3, relative to project root
 
 @returns Cache metadata, or `undefined` when the file is missing or inaccessible
 */
async function getStaticMetadata(id: string,): Promise<StaticMeta> {
  try {
    /**
     Filesystem stats for the requested asset; drives both the is-file check and meta payload.
     */
    const stats = await stat(
      join(
        '.',
        id,
      ),
    );
    if (!stats.isFile())
      return undefined;
    return {
      size: stats.size,
      mtime: stats.mtimeMs,
    };
  }
  catch (staticStatError: unknown) {
    // Asset is missing or inaccessible; log the cause and report no cache metadata.
    l.debug(`static asset could not be stat-ed, so it gets no cache metadata: ${caughtValueText(staticStatError,)}`,);
    return undefined;
  }
}

/**
 Resolves the HTTP listen port from CLI arguments, environment, or default.
 Priority: `--port=N` \> `PORT` env var \> {@link DEFAULT_PORT}.
 
 @returns Resolved port number; reads the flag via {@link getArgumentValue},
 falling back through the priority chain when it returns {@link ARGUMENT_ABSENT}
 */
function resolvePort(): number {
  /**
   Highest-priority source: explicit `--port=` flag.
   */
  const argumentPort = getArgumentValue('port',);
  /**
   Mid-priority source: `PORT` env var when no flag is given.
   */
  const environmentPort = process.env
    .PORT;
  /**
   First-found source; absent flag falls back to the env var, then the default port.
   */
  const rawPort = argumentPort === ARGUMENT_ABSENT ? environmentPort : argumentPort;
  if (rawPort === undefined)
    return DEFAULT_PORT;

  /**
   Numeric parse with `NaN` falling back to the default.
   */
  const parsedPort = Number.parseInt(
    rawPort,
    DECIMAL_RADIX,
  );
  return Number.isNaN(parsedPort,) ? DEFAULT_PORT : parsedPort;
}

/**
 h3 application instance routing HTTP requests to handlers.
 */
const app = new H3();

app.use(withBasePathMiddleware,);

//region Page routes: return full HTML documents (via renderPage / inline HTML)

app.get(
  APP_ROUTES.home,
  defineHandler(function handleInbox(event,) {
    return inboxPage(basePathOf(event,),);
  },),
);
app.get(
  APP_ROUTES.inProgress,
  defineHandler(function handleInProgress(event,) {
    return inProgressPage(basePathOf(event,),);
  },),
);

app.get(
  APP_ROUTES.taskDetails,
  defineHandler(function handleTaskDetails(event,) {
    /**
     Route slug captured from `/tasks/:id`; undefined is a router invariant violation.
     */
    const id = getRouterParam(
      event,
      'id',
    );
    if (id === undefined)
      throw new Error('missing route parameter: id',);
    return taskDetailsPage({
      taskId: id,
      basePath: basePathOf(event,),
    },);
  },),
);

app.get(
  APP_ROUTES.search,
  defineHandler(function handleSearch(event,) {
    return searchPage({
      url: event.url,
      basePath: basePathOf(event,),
    },);
  },),
);
app.get(
  APP_ROUTES.settings,
  defineHandler(function handleSettings(event,) {
    return settingsPage(basePathOf(event,),);
  },),
);

//endregion Page routes

//region API routes: return JSON

registerApiRoutes(app,);

//endregion API routes

//region Static asset serving: bundled JS from dist/client/

app.get(
  APP_ROUTES.clientAssets,
  defineHandler(
    /**
     Serves one event through h3 static-response state.
     
     @param event - Incoming h3 event.
     
     @returns static response when an asset exists.
     
     @mutates event - `h3@2.0.1-rc.24 . serveStatic` may affect event through bundled path and header operations.
     
     @example
     ```ts
     await handleStaticAsset(event);
     ```
     */
    function handleStaticAsset(event,) {
      return serveStatic(
        event,
        {
          getContents: readStaticContents,
          getMeta: getStaticMetadata,
        },
      );
    },
  ),
);

//endregion Static asset serving

// Start server.
/**
 Resolved port the HTTP server listens on.
 */
const port = resolvePort();
/**
 Running HTTP server instance listening on the configured port.
 */
const _server = serve(
  app,
  { port, },
);

try {
  await _server.ready();
}
catch (error: unknown) {
  throw new Error(
    `done server could not listen on port ${String(port,)}: ${caughtValueText(error,)}`,
    { cause: error, },
  );
}

l.info(`Listening on ${_server.url}`,);
