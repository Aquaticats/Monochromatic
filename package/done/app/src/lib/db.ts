/**
 Database initialization module; imported as a side-effect by `server.ts`.
 
 On import, this module:
 1. Resolves the database path from CLI args / env / default
 2. Ensures the directory exists
 3. Opens the SQLite database with WAL mode
 4. Runs migrations (creates tables, indexes, and the native FTS index)
 
 The default export (`db`) is the open Database instance used by `lib/db/tasks.ts`.
 */
import {
  connect,
  type Database,
} from '@tursodatabase/database';
import { mkdir, } from 'node:fs/promises';
import { dirname, } from 'node:path';
import { runMigrations, } from './db-migrations.ts';
import { resolveDatabasePath, } from './database-path.ts';

/**
 Creates the parent directory for the database file if it does not exist.
 Skips creation for `:memory:` databases.
 
 @param databasePath - Resolved filesystem path
 
 @example
 ```ts
 ensureDatabaseDirectoryExists('/home/user/.local/share/done/tasks.db');
 ```
 */
async function ensureDatabaseDirectoryExists(databasePath: string,): Promise<void> {
  if (databasePath === ':memory:')
    return;
  /**
   Parent directory of the database file, created recursively below.
   */
  const directoryPath = dirname(databasePath,);
  await mkdir(
    directoryPath,
    { recursive: true, },
  );
}

/**
 Resolved database file path.
 */
const databasePath = resolveDatabasePath();
await ensureDatabaseDirectoryExists(databasePath,);

/**
 Open SQLite database connection with WAL mode and foreign keys.
 */
const db: Database = await connect(
  databasePath,
  { experimental: ['index_method',], },
);
await db.exec('PRAGMA journal_mode = WAL',);
await db.exec('PRAGMA foreign_keys = ON',);

await runMigrations(db,);

export default db;
