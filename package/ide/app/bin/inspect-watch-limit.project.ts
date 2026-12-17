/* oxlint-disable eslint/no-await-in-loop -- The script drives one browser, IDE or compositor session, and each step reads the state the previous step produced. */
// project for inspect-watch-limit.
import { join } from 'node:path';
import {
  mkdir,
  writeFile
} from 'node:fs/promises';
import {
  artifact,
  folders,
  VALUE_3,
  VALUE_8
} from './inspect-watch-limit.setup.ts';
/**
 Sibling folders of eight files each beside the displayed file, as in the idle-cost measurement.
 */
export const project: string = join(
  artifact,
  'project'
);
for (let index = 0; index < folders; index++) {
  /**
   The folder value.
   */
  const folder = join(
    project,
    `folder-${
       String(index)
         .padStart(
          VALUE_3,
          '0'
        )}`
  );
  (await mkdir(
    folder,
    { recursive: true }
  ));
  for (let entry = 0; entry < VALUE_8; entry++) (await writeFile(
    join(
      folder,
      `file-${  entry
       }.txt`
    ),
    'limit fixture\n'
  ));
}
/**
 The displayed value.
 */
export const displayed: string = join(
  project,
  'view.txt'
);
(await writeFile(
  displayed,
  'I am a big cat.\n'
));
/**
 The font config value.
 */
const fontConfig = join(
  artifact,
  'fonts.conf'
);
(await writeFile(
  fontConfig,
  '<fontconfig><dir>/usr/share/fonts</dir><cachedir prefix="xdg">fontconfig</cachedir></fontconfig>'
));
for (const name of [
  'config',
  'cache',
  'data'
]) (await mkdir(join(
  artifact,
  name
)));
/**
 The measurement reads the IDE's debug lines; a build that logs warnings by default shows more when RUST_LOG asks.
 */
export const environment: NodeJS.ProcessEnv = {
  ...process.env,
  RUST_LOG: 'ide_app=debug,monochromatic_ide=debug',
  SLINT_BACKEND: 'winit',
  FONTCONFIG_FILE: fontConfig,
  XDG_CONFIG_HOME: join(
    artifact,
    'config'
  ),
  XDG_CACHE_HOME: join(
    artifact,
    'cache'
  ),
  XDG_DATA_HOME: join(
    artifact,
    'data'
  )
};
