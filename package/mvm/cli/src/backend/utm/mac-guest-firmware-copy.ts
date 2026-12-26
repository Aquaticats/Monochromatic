/**
 Shell lines a Windows create runs before starting its starter: UTM's app
 bundle firmware carries the APFS compressed flag, so copy it into the attempt
 folder as an uncompressed file or refuse naming the compressed source.

 @module
 */

//region Firmware copy

/**
 Shell lines that copy UTM's firmware file into the attempt folder and check
 that the copied file is uncompressed, naming the source when it is missing.

 @returns shell lines reading the `folder` shell variable

 @example
 ```ts
 const lines = windowsGuestFirmwareCopyScript();
 ```
 */
export function windowsGuestFirmwareCopyScript(): string {
  /**
   Firmware file path given for tests, when any.
   */
  const overridePath = process.env
    .MVM_UTM_QEMU_FIRMWARE_PATH;
  /**
   Firmware file path to copy.
   */
  const firmware = overridePath ?? '/Applications/UTM.app/Contents/Resources/qemu/edk2-aarch64-code.fd';
  /**
   Shell condition deciding whether the copy runs.
   */
  const guard = (overridePath === undefined) ? '[ -d /Applications/UTM.app ]' : 'true';
  /**
   Firmware path single-quoted for shell.
   */
  const quoted = firmware.replaceAll(
    '\'',
    String.raw`'\''`,
  );
  return `if ${guard}; then
  firmware='${quoted}'
  if [ ! -f "$folder/edk2-aarch64-code.fd" ]; then
    if ! cp "$firmware" "$folder/edk2-aarch64-code.fd" 2>/dev/null; then
      echo "the Windows guest start needs an uncompressed firmware copy, but copying $firmware (APFS compressed in UTM's app bundle) into $folder failed" >&2
      exit 1
    fi
  fi
  if [ ! -f "$folder/edk2-aarch64-code.fd" ]; then
    echo "the Windows guest start needs an uncompressed firmware copy, but $firmware (APFS compressed in UTM's app bundle) is missing in $folder" >&2
    exit 1
  fi
  if ls -lO "$folder/edk2-aarch64-code.fd" 2>/dev/null | grep -q compressed; then
    echo "the Windows guest start needs an uncompressed firmware copy, but $firmware (APFS compressed in UTM's app bundle) copied to $folder still carries the compressed flag" >&2
    exit 1
  fi
fi`;
}

//endregion Firmware copy
