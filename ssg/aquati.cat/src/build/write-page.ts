/**
 File writing utility for the SSG dist directory.
 
 Creates parent directories as needed and writes content to the
 output path under `dist/`.
 */
import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { SITE_BUILD_FOLDER, } from './site-build-folder.ts';

/**
 Output directory for generated static files: `dist/`, or the folder a whole-site build collects in.
 */
export const DIST: string = SITE_BUILD_FOLDER;

/**
 Writes content to a file in the dist directory, creating parent dirs as needed.
 
 @param relativePath - path relative to dist/
 
 @param content - file content to write
 
 @example
 ```ts
 await writePage({ relativePath: 'index.html', content: '<html>...</html>' });
 ```
 */
export async function writePage(
  {
    relativePath,
    content,
  }: {
    readonly relativePath: string;
    readonly content: string;
  },
): Promise<void> {
  /**
   Absolute target so mkdir and writeFile reach the same dist location.
   */
  const fullPath = join(
    DIST,
    relativePath,
  );
  await mkdir(
    join(
      fullPath,
      '..',
    ),
    { recursive: true, },
  );
  await writeFile(
    fullPath,
    content,
    'utf8',
  );
}
