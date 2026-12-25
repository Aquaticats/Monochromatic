/**
 A private D-Bus bus whose notification service records each call, for the test of a plugin whose hook posts a
 desktop notification.

 The service and the program that builds it are the notification package's test fixtures. A plugin's package takes
 them from here, because this package depends on that one. They need Cargo and `dbus-daemon`, so this module stands
 apart from `index.ts`: a test that posts nothing needs neither.

 @module
 */

export {
  NO_BUS,
  type RecordedCall,
  startRecordingService,
} from '@monochromatic-dev/desktop-notification-core/ts/recording-service-fixture.ts';
export { buildRustPrograms, } from '@monochromatic-dev/desktop-notification-core/ts/rust-programs-fixture.ts';
