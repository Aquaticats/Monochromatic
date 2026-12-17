/**
 One owner for records whose keys come from outside.

 `nullRecord` builds a record with no prototype,
 so untrusted key names stay ordinary own properties and cannot reach
 `Object.prototype`.
 The package README records the lint-rule decision and the records that look
 alike but answer different questions.

 @module
 */

export { nullRecord, } from './null-record.ts';
