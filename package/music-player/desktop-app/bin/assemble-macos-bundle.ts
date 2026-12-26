#!/usr/bin/env node
/**
Assembles `dist/Music Player.app` from the macOS binary, the icon and `macos/Info.plist`, filling in the two numeric
version fields from the product version in `Cargo.toml`.

Usage, from the package folder:

```sh
node package/music-player/desktop-app/bin/assemble-macos-bundle.ts
```

Reads `MP_MACOS_BINARY` for the binary path, which defaults to `dist/music-player`.
*/
import {
  chmodSync,
  copyFileSync,
  existsSync,
  mkdirSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from 'node:fs';
import { macOsInfoPlistVersions, } from './release-version-fields.ts';

/**
The binary the bundle carries.
*/
const bin = process.env.MP_MACOS_BINARY ?? 'dist/music-player';

if (!existsSync(bin,)) {
  throw new Error(`macOS binary not found at ${bin}. Build on the Mac then copy target/release/music-player to ${bin}. Build task: //package/music-player/desktop-app:build`,);
}

/**
The product version line of `Cargo.toml`.
*/
const versionLine = readFileSync(
  'Cargo.toml',
  'utf8',
).split('\n',)
  .find((line) => line.trimStart()
    .startsWith('version',),);

if (versionLine === undefined)
  throw new Error('Cargo.toml states no product version',);

/**
The product version without quotes.
*/
const ver = versionLine.slice(
  versionLine.indexOf('"',) + 1,
  versionLine.lastIndexOf('"',),
);

/**
The numeric values macOS's Info.plist takes for this version.
*/
const plistVersions = macOsInfoPlistVersions(ver,);

/**
The bundle folder.
*/
const app = 'dist/Music Player.app';

rmSync(
  app,
  {
    recursive: true,
    force: true,
  },
);
mkdirSync(
  `${app}/Contents/MacOS`,
  { recursive: true, },
);
mkdirSync(
  `${app}/Contents/Resources`,
  { recursive: true, },
);
copyFileSync(
  bin,
  `${app}/Contents/MacOS/music-player`,
);
chmodSync(
  `${app}/Contents/MacOS/music-player`,
  0o755,
);
/**
The Info.plist template with its numeric version tokens filled in.
*/
const plist = readFileSync(
  'macos/Info.plist',
  'utf8',
)
  .split('__MP_VERSION__',)
  .join(plistVersions.shortVersion,)
  .split('__MP_BUILD_VERSION__',)
  .join(plistVersions.buildVersion,);
writeFileSync(
  `${app}/Contents/Info.plist`,
  plist,
);
copyFileSync(
  'asset/music-player.icns',
  `${app}/Contents/Resources/music-player.icns`,
);
console.log(`assembled ${app} version ${ver}`,);
