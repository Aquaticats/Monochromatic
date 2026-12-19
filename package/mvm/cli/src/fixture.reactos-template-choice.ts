/**
 Child process for `reactos-template-choice.unit.test.ts`: chooses a ReactOS
 template against the build sources its arguments name and prints the outcome as
 one line of JSON. The images folder is read from `XDG_CACHE_HOME`, which the
 test points at a throwaway folder, so it runs as its own process. The answer's
 line starts with `CHOICE `, because mvm's own log lines share standard output.

 @module
 */

import {
  REACTOS_IMAGE,
  reactosTemplateForCreate,
} from '../dist/final/node/index.mjs';

const [masterCommitsUrl = '', buildServiceUrl = '',] = process.argv.slice(2,);

try {
  const choice = await reactosTemplateForCreate({
    sources: { bootcdFolderUrl: 'http://127.0.0.1:9/bootcd/', buildServiceUrl, masterCommitsUrl, },
    spec: REACTOS_IMAGE,
  },);
  console.log('CHOICE ' + JSON.stringify({ notes: choice.notes, templatePath: choice.templatePath, },),);
}
catch (error) {
  console.log('CHOICE ' + JSON.stringify({ error: String(error,), },),);
}
