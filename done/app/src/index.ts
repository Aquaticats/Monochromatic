/**
 Server-side library surface of the Done app.

 The server itself runs from source (`node src/server.ts`). This entry exists
 so unit tests load request parsing and schema migration code through the
 rolldown bundle under `dist/final/node` rather than through sibling source:
 a test that reaches source proves nothing about the artifact the package
 builds, which is what the `test-import/require-eventual-artifact` rule
 enforces.

 Every export is internal. The app declares no `exports` map and nothing
 outside the package imports this entry.

 @module
 */

/**
 Request-body validation and parsing, exported for built-artifact verification.

 @internal
 */
export {
  INVALID,
  isRecord,
  parseEnumValue,
  parseStringArray,
} from './server/api/tasks-parse.ts';

/**
 Task update parsing, exported for built-artifact verification.

 @internal
 */
export { parseTaskUpdateInput, } from './server/api/tasks-parse-update.ts';

/**
 Schema migrations and the guarded native FTS index, exported for
 built-artifact verification.

 @internal
 */
export {
  runMigrations,
  tryEnableFts,
} from './lib/db-migrations.ts';

/**
 Database path resolution, exported for built-artifact verification that the
 default path stays outside the package's tracked files.

 @internal
 */
export {
  DEFAULT_DATABASE_PATH,
  resolveDatabasePath,
} from './lib/database-path.ts';

/**
 Search statements the migration test's FTS and LIKE paths assert on, exported
 for built-artifact verification.

 @internal
 */
export {
  escapeLikeSearchPattern,
  SQL_SEARCH_FTS,
  SQL_SEARCH_LIKE,
} from './lib/db/tasks-sql.ts';

/**
 Editor metadata sentinel, exported for built-artifact autofill tests.

 @internal
 */
export { METADATA_UNSET, } from './client/component/task-detail-types.ts';

/**
 Drawer navigation and header builders, exported for built-artifact
 verification: the drawer must not offer a destination that only moves the
 scroll position, nor a placeholder identity.

 @internal
 */
export {
  buildHeader,
  buildNav,
} from './client/component/side-drawer-helpers.ts';

/**
 Drawer shadow DOM styles, exported for built-artifact verification: the popover
 panel carries the drawer link foreground colour its text and close button inherit.

 @internal
 */
export { SIDE_DRAWER_STYLES, } from './client/component/side-drawer-styles.ts';

/**
 Task list item helpers, exported for built-artifact verification of list
 semantics.

 @internal
 */
export {
  buildTaskListItems,
  createTaskListItem,
} from './client/lib/task-list.ts';

/**
 Task card shadow DOM renderer, exported for built-artifact verification of the
 open and complete controls.

 @internal
 */
export { renderTaskCardContent, } from './client/lib/task-card-render.ts';

/**
 Task shape shared by the task list builders and card renderer, exported for
 typing built-artifact test fixtures.

 @internal
 */
export type { Task, } from './lib/types.ts';

/**
 Generated global stylesheet, exported for built-artifact verification: the
 secondary-text token resolves in both color schemes and meets AA contrast.

 @internal
 */
export { globalStyles, } from './client/styles.ts';

/**
 Inbox page-data builder, exported for built-artifact verification that the
 Suggested list stays distinct from the unranked All list.

 @internal
 */
export { inboxPageData, } from './server/page/inbox-page-data.ts';

/**
 AI prompt builders, exported for built-artifact verification that user data
 stays inside its XML-style delimiters.

 @internal
 */
export {
  buildAutofillMessages,
  buildSuggestionMessages,
} from './lib/ai/prompts.ts';

/**
 Mount prefix parsing and address building, exported for built-artifact
 verification of the deployment contract.
 
 @internal
 */
export {
  APP_ROUTES,
  BASE_PATH_HEADER,
  BASE_PATH_META_NAME,
  InvalidBasePathError,
  joinBasePath,
  parseBasePath,
} from './lib/base-path.ts';

/**
 Client-side address builder reading the rendered page's prefix meta element,
 exported for built-artifact verification.
 
 @internal
 */
export { appPath, } from './client/lib/app-path.ts';

/**
 Search page stylesheet, exported for built-artifact verification: tag chips
 keep a visible keyboard focus indicator.

 @internal
 */
export { searchStyles, } from './client/search-styles.ts';

/**
 Task detail shadow DOM stylesheet, exported for built-artifact verification:
 the title input keeps a visible keyboard focus indicator.

 @internal
 */
export { TASK_DETAIL_STYLES, } from './client/component/task-detail-styles.ts';

/**
 Task detail DOM builder, exported for built-artifact verification: the title
 and description inputs carry accessible names instead of placeholder-only
 labels.

 @internal
 */
export { buildTaskDetailTree, } from './client/component/task-detail-render.ts';

/**
 Action button target lookup, exported for built-artifact verification that a
 clicked SVG glyph still resolves its owning action button.
 
 @internal
 */
export {
  NO_ACTION_BUTTON,
  actionButtonOf,
} from './client/lib/action-button.ts';

/**
 Task card shadow DOM stylesheet, exported for built-artifact verification that
 the complete checkbox meets the minimum touch target.

 @internal
 */
export { TASK_CARD_STYLES, } from './client/lib/task-card-styles.ts';

/**
 Toggle switch shadow DOM stylesheet, exported for built-artifact verification
 that the host meets the minimum touch target and stops motion on request.

 @internal
 */
export { TOGGLE_SWITCH_STYLES, } from './client/component/toggle-switch-styles.ts';

/**
 Minimum touch target size in rem, exported so built-artifact tests derive the
 expected minimum instead of repeating the value.

 @internal
 */
export { TOUCH_TARGET, } from './client/mixins.ts';
