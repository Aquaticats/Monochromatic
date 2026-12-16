/**
 Deterministic coverage driver:
 exercises the conf-fork public store surface and its error paths with
 fixed inputs,
 so the V8 coverage it produces is reproducible.
 Run under `NODE_V8_COVERAGE` by the `fuzz:coverage` task,
 then summarized by `coverage-report.ts`.
 
 @module
 */

import { exerciseItems, } from './coverage-driver-items.ts';
import {
  exerciseConstruction,
  exerciseEncryption,
  exerciseMigrations,
  exerciseSchema,
} from './coverage-driver-scenarios.ts';

//region Exercise

/**
 Exercises construction,
 defaults,
 the item surface with its error paths,
 store replacement with bookkeeping preservation,
 item counts and iteration,
 change subscriptions,
 schema validation,
 encryption round-trips,
 and migrations.
 
 @example
 ```ts
 exercise();
 ```
 */
function exercise(): void {
  exerciseConstruction();
  exerciseItems();
  exerciseSchema();
  exerciseEncryption();
  exerciseMigrations();
}

//endregion Exercise

exercise();
