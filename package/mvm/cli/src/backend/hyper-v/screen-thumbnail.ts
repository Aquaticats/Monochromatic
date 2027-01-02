/**
 Asking Hyper-V's management service for a machine's screen thumbnail, having
 Windows PowerShell write its PNG with System.Drawing, and reading the script's
 answer lines.

 @module
 */


import {
  powerShellQuote,
} from '@monochromatic-dev/shell-argument-core/ts/shell-quote.ts';

//region Values

/**
 Width of the thumbnail mvm asks Hyper-V for, matching the width of the one the
 Windows wait script already saved.
 */
const HYPERV_SCREEN_WIDTH = 1_024;

/**
 Height of the thumbnail mvm asks Hyper-V for, matching the height of the one
 the Windows wait script already saved.
 */
const HYPERV_SCREEN_HEIGHT = 768;

/**
 Bytes Hyper-V puts before the thumbnail picture: four bytes the wait script
 already skips when it copies the picture into a bitmap.
 */
const HYPERV_SCREEN_HEADER_BYTES = 4;

/**
 Bytes of one 16-bit RGB565 thumbnail pixel.
 */
const THUMBNAIL_BYTES_PER_PIXEL = 2;

//endregion Values

//region Script and answer

/**
 What the Hyper-V screen script printed.

 @example
 ```ts
 parseHyperVScreenAnswer('SCREEN_PNG\n'); // { kind: 'png' }
 ```
 */
export type HyperVScreenAnswer =
  | {
    readonly kind: 'gone';
  }
    | { readonly kind: 'png'; }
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
 PowerShell that asks Hyper-V's management service for a machine's thumbnail,
 has Windows PowerShell write it as PNG with System.Drawing, and prints what it
 found instead when the machine is gone, off or gives no picture.

 @param machineId - Hyper-V identifier of the machine

 @param pngPath - file path the PNG is saved at on the host

 @param width - thumbnail width to ask for

 @param height - thumbnail height to ask for

 @returns PowerShell statements

 @example
 ```ts
 const script = hyperVScreenScript({
   machineId: 'abc',
   pngPath: 'C:\\ProgramData\\mvm\\w\\screen.png',
   width: 1024,
   height: 768,
 });
 ```
 */
export function hyperVScreenScript({
  height = HYPERV_SCREEN_HEIGHT,
  machineId,
  pngPath,
  width = HYPERV_SCREEN_WIDTH,
}: {
  readonly height?: number;
  readonly machineId: string;
  readonly pngPath: string;
  readonly width?: number;
},): string {
  /**
   Text width the script writes.
   */
  const widthText = String(width,);
  /**
   Text height the script writes.
   */
  const heightText = String(height,);
  return [
    '# mvm-hyper-v-screenshot',
    '$ErrorActionPreference = \'Stop\'',
    `$mvmId = ${powerShellQuote(machineId,)}`,
    `$mvmPng = ${powerShellQuote(pngPath,)}`,
    '$mvmVm = Get-VM -Id $mvmId -ErrorAction SilentlyContinue',
    'if ($null -eq $mvmVm) { Write-Output \'SCREEN_GONE\'; exit 0 }',
    'if ($mvmVm.State -ne \'Running\') { Write-Output ("SCREEN_STATE " + $mvmVm.State); exit 0 }',
    'try {',
    String.raw`  $mvmCs = Get-WmiObject -Namespace root\virtualization\v2 -Class Msvm_ComputerSystem -Filter ("Name='" + $mvmId + "'") -ErrorAction Stop`,
    String.raw`  $mvmVsms = Get-WmiObject -Namespace root\virtualization\v2 -Class Msvm_VirtualSystemManagementService -ErrorAction Stop`,
    `  $mvmThumb = $mvmVsms.GetVirtualSystemThumbnailImage($mvmCs, ${widthText}, ${heightText})`,
    '  $mvmBytes = $null',
    '  if ($mvmThumb -is [byte[]]) { $mvmBytes = $mvmThumb } elseif ($null -ne $mvmThumb.ImageData) { $mvmBytes = $mvmThumb.ImageData } elseif ($null -ne $mvmThumb.ThumbnailImage) { $mvmBytes = $mvmThumb.ThumbnailImage }',
    '  if ($null -eq $mvmBytes) { throw \'the thumbnail call returned no picture\' }',
    '  Add-Type -AssemblyName System.Drawing',
    `  $mvmBitmap = New-Object System.Drawing.Bitmap(${widthText}, ${heightText}, [System.Drawing.Imaging.PixelFormat]::Format16bppRgb565)`,
    `  $mvmRect = New-Object System.Drawing.Rectangle(0, 0, ${widthText}, ${heightText})`,
    '  $mvmData = $mvmBitmap.LockBits($mvmRect, [System.Drawing.Imaging.ImageLockMode]::WriteOnly, $mvmBitmap.PixelFormat)',
    `  for ($mvmY = 0; $mvmY -lt ${heightText}; $mvmY += 1) { [System.Runtime.InteropServices.Marshal]::Copy([byte[]]$mvmBytes, ${String(HYPERV_SCREEN_HEADER_BYTES,)} + ($mvmY * ${widthText} * ${String(THUMBNAIL_BYTES_PER_PIXEL,)}), [IntPtr]::Add($mvmData.Scan0, $mvmY * $mvmData.Stride), ${widthText} * ${String(THUMBNAIL_BYTES_PER_PIXEL,)}) }`,
    '  $mvmBitmap.UnlockBits($mvmData)',
    '  $mvmBitmap.Save($mvmPng, [System.Drawing.Imaging.ImageFormat]::Png)',
    '  $mvmBitmap.Dispose()',
    '  Write-Output \'SCREEN_PNG\'',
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
  for (const line of stdout.split('\n',)) {
    /**
     Trimmed line.
     */
    const trimmed = line.trim();
    if (trimmed === 'SCREEN_GONE')
      return { kind: 'gone', };
    if (trimmed === 'SCREEN_PNG')
      return { kind: 'png', };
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
