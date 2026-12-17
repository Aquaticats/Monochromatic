/**
 Explicit testing seam for the task REST handlers.

 The `index` entry carries no database code: importing it must not open a
 database, run migrations, or touch a data file. Importing any module that
 reaches `lib/db.ts` does, because that module connects while it evaluates.

 This entry exists so unit tests can drive the handlers through the bundle
 this package builds, which is what `test-import/require-eventual-artifact`
 enforces, while the database side effect stays confined to a test process
 that points `DB_PATH` at an in-memory database before the import resolves.

 @module
 */

/**
 Task CRUD and timer handlers, exported for built-artifact verification.

 @internal
 */
export {
  handleCreateTask,
  handleDeleteTask,
  handleUpdateTask,
} from './server/api/tasks.ts';

/**
 Timer and completion handlers, exported for built-artifact verification.

 @internal
 */
export {
  handleCompleteTask,
  handleStartTimer,
  handleStopTimer,
} from './server/api/timer.ts';

/**
 Task data-access operations backed by the test process's in-memory database,
 exported for built-artifact verification of stored task state.

 @internal
 */
export {
  createTask,
  deleteTask,
  getTaskById,
  updateTask,
} from './lib/db/tasks.ts';

/**
 Page loaders and AI autofill handlers, exported for built-artifact verification.

 @internal
 */
export {
  handleAutofillWithReaders,
} from './server/api/ai-autofill.ts';

/**
 Page loaders exported for built-artifact concurrency verification.

 @internal
 */
export {
  renderInboxPageWithReaders,
} from './server/page/inbox.ts';

/**
 Search page loader exported for built-artifact concurrency verification.

 @internal
 */
export {
  searchPage,
} from './server/page/search.ts';
