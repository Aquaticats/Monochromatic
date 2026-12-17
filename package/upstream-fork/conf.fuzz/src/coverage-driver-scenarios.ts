/**
 Construction, schema, encryption, and migration scenarios for the
 deterministic conf coverage driver.
 
 @module
 */

import { writeFileSync, } from 'node:fs';

import {
  type Conf,
  createConf,
} from '@monochromatic-dev/upstream-fork-conf/ts';

import {
  ENCRYPTED_VALUE,
  ENCRYPTION_KEY,
  FRESH_VALUE,
  GARBAGE_CIPHERTEXT,
  MIGRATED_VERSION,
  MIGRATION_FAILURE,
  MIGRATION_VALUE,
  NON_OBJECT_SCHEMA,
  ROOT_SCHEMA_WITH_PROPERTIES,
  SEED_VERSION,
  TRUNCATED_FRAMED_GCM_CIPHERTEXT,
  UNSUPPORTED_ALGORITHM,
  ensure,
  seedMigrationStep,
  swallow,
} from './coverage-driver-fixtures.ts';
import { createTempStoreDir, } from './store-adapters.ts';

//region Exercise

/**
 Exercises construction and option validation paths.
 
 @example
 ```ts
 exerciseConstruction();
 ```
 */
export function exerciseConstruction(): void {
  swallow(function missingProjectName() {
    createConf({});
  },);
  {
    /**
     Disposable temp directory for the construction scenario.
     */
    using dir = createTempStoreDir();
    swallow(function invalidSchema() {
      createConf({
        cwd: dir.path,
        schema: NON_OBJECT_SCHEMA,
      },);
    },);
    swallow(function rootSchemaProperties() {
      createConf({
        cwd: dir.path,
        rootSchema: ROOT_SCHEMA_WITH_PROPERTIES,
      },);
    },);
    swallow(function invalidEncryptionAlgorithm() {
      createConf({
        cwd: dir.path,
        encryptionKey: ENCRYPTION_KEY,
        encryptionAlgorithm: UNSUPPORTED_ALGORITHM,
      },);
    },);
    swallow(function missingProjectVersion() {
      createConf({
        cwd: dir.path,
        migrations: {
          '1.0.0': seedMigrationStep,
        },
      },);
    },);
  }
}

/**
 Exercises schema validation paths.
 
 @example
 ```ts
 exerciseSchema();
 ```
 */
export function exerciseSchema(): void {
  /**
   Disposable temp directory for the schema scenario.
   */
  using dir = createTempStoreDir();
  /**
   Store validating writes against a small schema.
   */
  const schemaStore = createConf({
    cwd: dir.path,
    schema: {
      theme: {
        type: 'string',
        default: 'light',
      },
    },
  });
  schemaStore.set({
    key: 'theme',
    value: FRESH_VALUE,
  },);
  swallow(function schemaViolation() {
    schemaStore.set({
      key: 'theme',
      value: 5,
    },);
  },);
}

/**
 Exercises authenticated encryption round-trips and decryption failures.
 
 @example
 ```ts
 exerciseEncryption();
 ```
 */
export function exerciseEncryption(): void {
  /**
   Disposable temp directory for the encryption scenario.
   */
  using dir = createTempStoreDir();
  /**
   Store persisted through the authenticated encryption wire format.
   */
  const encrypted = createConf({
    cwd: dir.path,
    encryptionKey: ENCRYPTION_KEY,
    encryptionAlgorithm: 'aes-256-gcm',
  });
  encrypted.set({
    key: 'theme',
    value: ENCRYPTED_VALUE,
  },);
  ensure({
    holds: encrypted.get('theme',) === ENCRYPTED_VALUE,
    label: 'encrypted round-trip',
  },);
  // oxlint-disable-next-line no-restricted-syntax/no-sync -- deterministic synchronous fixture writes raw ciphertext before invoking the synchronous conf API (package/upstream-fork/conf/DECISION.sync-api.md).
  writeFileSync(
    encrypted.path,
    GARBAGE_CIPHERTEXT,
  );
  swallow(function decryptionFailure() {
    encrypted.get('theme',);
  },);
  // oxlint-disable-next-line no-restricted-syntax/no-sync -- deterministic synchronous fixture writes a truncated framed gcm payload before invoking the synchronous conf API (package/upstream-fork/conf/DECISION.sync-api.md).
  writeFileSync(
    encrypted.path,
    TRUNCATED_FRAMED_GCM_CIPHERTEXT,
  );
  swallow(function truncatedAuthenticationTagFailure() {
    encrypted.get('theme',);
  },);
  /**
   Store configured to clear rather than throw on unreadable contents.
   */
  const tolerant = createConf({
    cwd: dir.path,
    encryptionKey: ENCRYPTION_KEY,
    encryptionAlgorithm: 'aes-256-gcm',
    clearInvalidConfig: true,
  });
  ensure({
    holds: tolerant.get({
      key: 'theme',
      defaultValue: 'cleared',
    },) === 'cleared',
    label: 'cleared invalid config',
  },);
}

/**
 Migration handler throwing the configured failure.
 */
function failingMigrationStep(): void {
  throw MIGRATION_FAILURE;
}

/**
 Migration handler writing the migrated phase value.

 @param store - Store being migrated.
 */
function stepTwo(store: Conf): void {
  store.set({
    key: 'phase',
    value: MIGRATION_VALUE,
  },);
}

/**
 Exercises successful and failing migration paths.
 
 @example
 ```ts
 exerciseMigrations();
 ```
 */
export function exerciseMigrations(): void {
  {
    /**
     Disposable temp directory for the successful migration scenario.
     */
    using dir = createTempStoreDir();
    /**
     Seed store whose file exists without recorded bookkeeping,
     so the migration run below covers the unversioned-file path.
     */
    const seed = createConf({
      cwd: dir.path,
      projectVersion: SEED_VERSION,
    });
    seed.set({
      key: 'phase',
      value: 'old',
    },);

    /**
     Store migrating the seeded file up to {@link MIGRATED_VERSION}.
     */
    const migrated = createConf({
      cwd: dir.path,
      projectVersion: MIGRATED_VERSION,
      migrations: {
        '1.0.0': seedMigrationStep,
        '2.0.0': stepTwo,
      },
    },);
    ensure({
      holds: migrated.get('phase',) === MIGRATION_VALUE,
      label: 'migration step',
    },);
  }

  {
    /**
     Disposable temp directory for the failing migration scenario.
     */
    using dir = createTempStoreDir();
    /**
     Seed store for the failing-migration path.
     */
    const seed = createConf({
      cwd: dir.path,
      projectVersion: SEED_VERSION,
    });
    seed.set({
      key: 'phase',
      value: 'old',
    },);
    swallow(function failingMigration() {
      createConf({
        cwd: dir.path,
        projectVersion: MIGRATED_VERSION,
        migrations: {
          '2.0.0': failingMigrationStep,
        },
      },);
    },);
  }
}

//endregion Exercise
