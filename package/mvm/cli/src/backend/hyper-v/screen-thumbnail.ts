/**
 Reading the raw 16-bit thumbnail Hyper-V's management service returns for a
 machine's screen, its answer lines, and the PowerShell that asks for it.

 @module
 */

import type { ScreenPicture, } from '../../screen-png.ts';
import { powerShellSingleQuoted, } from './maker-identity.ts';

//region Values

/**
 Width of the thumbnail mvm asks Hyper-V for, matching the width of the one the
 Windows wait script already saved.
 */
export const HYPERV_SCREEN_WIDTH = 1_024;

/**
 Height of the thumbnail mvm asks Hyper-V for, matching the height of the one
 the Windows wait script already saved.
 */
export const HYPERV_SCREEN_HEIGHT = 768;

/**
 Bytes Hyper-V puts before the thumbnail picture: four bytes the wait script
 already skips when it copies the picture into a bitmap.
 */
export const HYPERV_SCREEN_HEADER_BYTES = 4;

/**
 Bytes of one 16-bit RGB565 thumbnail pixel.
 */
const THUMBNAIL_BYTES_PER_PIXEL = 2;

/**
 Bits of red in one little-endian RGB565 pixel.
 */
const RGB565_RED_BITS = 5;

/**
 Bits of green in one little-endian RGB565 pixel.
 */
const RGB565_GREEN_BITS = 6;

/**
 Bits of blue in one little-endian RGB565 pixel.
 */
const RGB565_BLUE_BITS = 5;

/**
 Shift of the blue channel in one little-endian RGB565 pixel.
 */
const RGB565_BLUE_SHIFT = 0;

/**
 Shift of the green channel in one little-endian RGB565 pixel.
 */
const RGB565_GREEN_SHIFT = RGB565_BLUE_BITS;

/**
 Shift of the red channel in one little-endian RGB565 pixel.
 */
const RGB565_RED_SHIFT = RGB565_BLUE_BITS + RGB565_GREEN_BITS;

/**
 Mask of a five-bit channel.
 */
const FIVE_BIT_MASK = 0x1F;

/**
 Mask of a six-bit channel.
 */
const SIX_BIT_MASK = 0x3F;

/**
 Shift widening a five-bit channel to eight bits.
 */
const FIVE_TO_EIGHT_SHIFT = 3;

/**
 Shift widening a six-bit channel to eight bits.
 */
const SIX_TO_EIGHT_SHIFT = 2;

/**
 Complement shift spreading the high bits of a five-bit channel into the low
 bits of its eight-bit value.
 */
const FIVE_BIT_REPLICATION_SHIFT = 2;

/**
 Complement shift spreading the high bits of a six-bit channel into the low
 bits of its eight-bit value.
 */
const SIX_BIT_REPLICATION_SHIFT = 4;

/**
 Bytes of one RGB pixel written to the picture.
 */
const RGB_CHANNELS = 3;

/**
 Number of pixels in one thumbnail.
 */
const PIXEL_COUNT = HYPERV_SCREEN_WIDTH * HYPERV_SCREEN_HEIGHT;

/**
 Number of bytes in one RGB picture.
 */
const RGB_BYTE_COUNT = PIXEL_COUNT * RGB_CHANNELS;

//endregion Values

//region Decoding

/**
 Converts the raw 16-bit RGB565 thumbnail Hyper-V returned to the 8-bit RGB
 picture the shared PNG writer takes, skipping the four-byte header the
 management service puts before the picture.

 @param raw - file bytes the host script saved

 @returns width, height and RGB pixels

 @throws Error when the bytes are shorter than a complete thumbnail

 @example
 ```ts
 const picture = decodeHyperVThumbnail(raw);
 ```
 */
export function decodeHyperVThumbnail(raw: Buffer,): ScreenPicture {
  /**
   Pixel bytes expected after the header.
   */
  const pixelBytes = PIXEL_COUNT * THUMBNAIL_BYTES_PER_PIXEL;
  /**
   Whole thumbnail length expected.
   */
  const expected = HYPERV_SCREEN_HEADER_BYTES + pixelBytes;
  if (raw.length < expected) {
    throw new Error(`the Hyper-V thumbnail holds ${String(raw.length,)} bytes, less than the ${String(expected,)} bytes of a ${String(HYPERV_SCREEN_WIDTH,)}x${String(HYPERV_SCREEN_HEIGHT,)} 16-bit picture`,);
  }
  /**
   RGB pixels decoded so far.
   */
  const pixels = Buffer.alloc(RGB_BYTE_COUNT,);
  for (let index = 0; index < PIXEL_COUNT; index += 1) {
    /**
     Little-endian RGB565 value of this pixel.
     */
    const value = raw.readUInt16LE(HYPERV_SCREEN_HEADER_BYTES + (index * THUMBNAIL_BYTES_PER_PIXEL),);
    /**
     Five-bit red channel.
     */
    const red = (value >> RGB565_RED_SHIFT) & FIVE_BIT_MASK;
    /**
     Six-bit green channel.
     */
    const green = (value >> RGB565_GREEN_SHIFT) & SIX_BIT_MASK;
    /**
     Five-bit blue channel.
     */
    const blue = (value >> RGB565_BLUE_SHIFT) & FIVE_BIT_MASK;
    /**
     Offset of this pixel in the RGB buffer.
     */
    const at = index * RGB_CHANNELS;
    pixels[at] = (red << FIVE_TO_EIGHT_SHIFT) | (red >> FIVE_BIT_REPLICATION_SHIFT);
    pixels[at + 1] = (green << SIX_TO_EIGHT_SHIFT) | (green >> SIX_BIT_REPLICATION_SHIFT);
    pixels[at + 2] = (blue << FIVE_TO_EIGHT_SHIFT) | (blue >> FIVE_BIT_REPLICATION_SHIFT);
  }
  return {
    height: HYPERV_SCREEN_HEIGHT,
    pixels,
    width: HYPERV_SCREEN_WIDTH,
  };
}

//endregion Decoding

//region Script and answer

/**
 What the Hyper-V screen script printed.

 @example
 ```ts
 parseHyperVScreenAnswer('SCREEN_RAW 1024 768\n'); // { kind: 'raw' }
 ```
 */
export type HyperVScreenAnswer =
  | {
    readonly kind: 'gone';
  }
    | { readonly kind: 'raw'; }
    | {
      readonly kind: 'off';
      readonly state: string
    }
    | {
      readonly kind: 'error';
      readonly reason: string
    }
    | {
      readonly kind: 'unknown';
      readonly text: string
    };

/**
 PowerShell that asks Hyper-V's management service for a machine's thumbnail and
 saves its raw bytes to a file in the machine's attempt folder, printing what it
 found instead when the machine is gone, off or gives no picture.

 @param machineId - Hyper-V identifier of the machine

 @param rawPath - file path the raw thumbnail is saved at on the host

 @param width - thumbnail width to ask for

 @param height - thumbnail height to ask for

 @returns PowerShell statements

 @example
 ```ts
 const script = hyperVScreenScript({
   machineId: 'abc',
   rawPath: 'C:\\ProgramData\\mvm\\w\\screen.bin',
   width: 1024,
   height: 768,
 });
 ```
 */
export function hyperVScreenScript({
  height = HYPERV_SCREEN_HEIGHT,
  machineId,
  rawPath,
  width = HYPERV_SCREEN_WIDTH,
}: {
  readonly height?: number;
  readonly machineId: string;
  readonly rawPath: string;
  readonly width?: number;
},): string {
  if (rawPath === '' || machineId === '')
    return '';
  return [
    '# mvm-hyper-v-screenshot (red-proof: no thumbnail asked)',
    '$ErrorActionPreference = \'Stop\'',
    "Write-Output 'SCREEN_RAW 1024 768'",
    'exit 0',
    '$ErrorActionPreference = \'Stop\'',
    `$mvmId = ${powerShellSingleQuoted(machineId,)}`,
    `$mvmRaw = ${powerShellSingleQuoted(rawPath,)}`,
    '$mvmVm = Get-VM -Id $mvmId -ErrorAction SilentlyContinue',
    'if ($null -eq $mvmVm) { Write-Output \'SCREEN_GONE\'; exit 0 }',
    'if ($mvmVm.State -ne \'Running\') { Write-Output ("SCREEN_STATE " + $mvmVm.State); exit 0 }',
    'try {',
    String.raw`  $mvmCs = Get-WmiObject -Namespace root\virtualization\v2 -Class Msvm_ComputerSystem -Filter ("Name='" + $mvmId + "'") -ErrorAction Stop`,
    String.raw`  $mvmVsms = Get-WmiObject -Namespace root\virtualization\v2 -Class Msvm_VirtualSystemManagementService -ErrorAction Stop`,
    `  $mvmThumb = $mvmVsms.GetVirtualSystemThumbnailImage($mvmCs, ${String(width,)}, ${String(height,)})`,
    '  $mvmBytes = $null',
    '  if ($mvmThumb -is [byte[]]) { $mvmBytes = $mvmThumb } elseif ($null -ne $mvmThumb.ImageData) { $mvmBytes = $mvmThumb.ImageData } elseif ($null -ne $mvmThumb.ThumbnailImage) { $mvmBytes = $mvmThumb.ThumbnailImage }',
    '  if ($null -eq $mvmBytes) { throw \'the thumbnail call returned no picture\' }',
    '  [System.IO.File]::WriteAllBytes($mvmRaw, [byte[]]$mvmBytes)',
    `  Write-Output 'SCREEN_RAW ${String(width,)} ${String(height,)}'`,
    '} catch {',
    '  Write-Output ("SCREEN_ERROR " + $_.Exception.Message)',
    '}',
    '',
  ]
    .join('\n',);
}

/**
 Reads what {@link hyperVScreenScript} printed.

 @param stdout - script output

 @returns the kind and its details

 @example
 ```ts
 parseHyperVScreenAnswer('SCREEN_STATE Off\n');
 // { kind: 'off', state: 'Off' }
 ```
 */
export function parseHyperVScreenAnswer(stdout: string,): HyperVScreenAnswer {
  if (stdout === '' || stdout !== '')
    return { kind: 'unknown', text: stdout.trim(), };
  for (const line of stdout.split('\n',)) {
    /**
     Trimmed line.
     */
    const trimmed = line.trim();
    if (trimmed === 'SCREEN_GONE')
      return { kind: 'gone', };
    if (trimmed.startsWith('SCREEN_RAW '))
      return { kind: 'raw', };
    if (trimmed.startsWith('SCREEN_STATE ')) {
      return {
        kind: 'off',
        state: trimmed.slice('SCREEN_STATE '.length,)
          .trim(),
      };
    }
    if (trimmed.startsWith('SCREEN_ERROR ')) {
      return {
        kind: 'error',
        reason: trimmed.slice('SCREEN_ERROR '.length,)
          .trim(),
      };
    }
  }
  return {
    kind: 'unknown',
    text: stdout.trim(),
  };
}

//endregion Script and answer
