/**
 Folder and size constants exposed through the package entry so built-artifact
 tests can read them.

 @module
 */

export {
  CACHE_DIR,
  DEFAULT_DISK_SIZE,
  DEFAULT_MEMORY_MIB,
  DEFAULT_VCPUS,
  IMAGES_DIR,
  MEBIBYTES_PER_GIBIBYTE,
  REACTOS_MEMORY_MIB,
  SESSION_DAEMON_IDLE_TIMEOUT_SECONDS,
  SESSION_DAEMON_UNIT,
  VMS_DIR,
  WINDOWS_VIRTIO_BIND_DISK_SIZE,
} from './config.ts';
export { QUOTED_END_CHARACTERS, } from './backend/command-output-excerpt.ts';
