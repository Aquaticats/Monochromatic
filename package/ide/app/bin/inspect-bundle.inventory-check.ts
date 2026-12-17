// inventoryCheck for inspect-bundle.
import {
  lstat,
  stat
} from 'node:fs/promises';
import { isHexadecimalText } from './hexadecimal-text.ts';
import { join } from 'node:path';
import {
  demand,
  isFile,
  executable,
  OWNER_EXECUTE_BIT,
  binary,
  VALUE_4,
  ASCII_DELETE,
  ASCII_E,
  ASCII_L,
  ASCII_F,
  listedGrammars,
  helixRevisionLength,
  expectedFiles,
  notEmbedded,
  VALUE_8,
  runtime
} from './inspect-bundle.setup.ts';
import type { Check } from './inspect-bundle.check-type.ts';

export const inventoryCheck: Check = async function inventoryValue() {
    demand({
      condition: (await isFile(executable)),
      message: `${executable  } is missing or not a regular file`
    });
    demand({
      condition: ((await lstat(executable))
        .mode
        & OWNER_EXECUTE_BIT) !== 0,
      message: `${executable  } is not executable`
    });
    demand({
      condition: (await binary())
        .subarray(
        0,
        VALUE_4
        )
        .equals(Buffer.from([
          ASCII_DELETE,
          ASCII_E,
          ASCII_L,
          ASCII_F
        ])),
      message: `${executable  } is not an ELF executable`
    });
    /**
     The anonymous value.
     */
    const {
      revision,
      libraries
    } = (await listedGrammars());
    demand({
      condition: ((typeof revision) === 'string') && isHexadecimalText({
        text: revision,
        length: helixRevisionLength
      }),
      message: 'runtime/manifest.json does not name the Helix revision'
    });
    /**
     The files value.
     */
    const files = (await expectedFiles());
    /**
     The missing value.
     */
    const missing = (await notEmbedded(files.map(function mapPath([path]) {
      return path; 
    })));
    demand({
      condition: missing.length === 0,
      message: `the executable does not embed ${
         missing.length
         } of ${
         files.length
         } runtime files byte for byte: ${
         missing.slice(
          0,
          VALUE_8
        )
           .join(', ')}`
    });
    /**
     The embedded bytes value.
     */
    const sizes = await Promise.all(files.map(async function sizeOf([, path]) {
      return (await stat(path)).size; 
    }));
    /**
     The embedded bytes value.
     */
    const embeddedBytes = sizes.reduce(
      function sumSizes(
        sum,
        size
      ) { return sum + size; },
      0
    );
    /**
     The highlight rules value.
     */
    const highlightRules = files.filter(function filterPath([path]) {
      return path.endsWith('/highlights.scm'); 
    })
      .length;
    return {
      size: (await stat(executable))
        .size,
      embeddedFiles: files.length,
      embeddedBytes,
      grammars: libraries.length,
      highlightRules,
      helixRevision: revision
    };
  };
