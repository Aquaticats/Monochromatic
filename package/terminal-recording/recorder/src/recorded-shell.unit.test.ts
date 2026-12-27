/**
 Tests for the shell entries a scenario can name.
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  RECORDED_SHELL_NAMES,
  recordedShellOf,
} from '../dist/final/node/index.mjs';

await describe({
  name: '',
  children: [
    describe({
      name: recordedShellOf.name,
      children: [
        it({
          name: 'returns the bash entry when the scenario names no shell',
          fn: async () => {
            const entry = recordedShellOf(undefined,);
            expect(entry.name,).toBe('bash',);
            expect(entry.executable,).toBe('/bin/bash',);
            expect(entry.command,).toBe(
              '/bin/bash --noprofile --rcfile /recording/input/recording-bashrc -i',
            );
            const [startup,] = entry.startupFiles;
            expect(startup?.relativePath,).toBe('recording-bashrc',);
            expect(startup?.content,).toContain(`PS1='recorder@recording:\\w\\$ '`,);
            expect(startup?.content,).toContain('source "$HOME/.bashrc"',);
          },
        },),
        it({
          name: 'gives fish its own executable, command and start file',
          fn: async () => {
            const entry = recordedShellOf('fish',);
            expect(entry.name,).toBe('fish',);
            expect(entry.executable,).toBe('/usr/bin/fish',);
            expect(entry.command.startsWith('/usr/bin/fish ',),).toBe(true,);
            expect(entry.command,).toContain('--no-config',);
            expect(entry.command,).toContain('--private',);
            expect(entry.command,).toContain('--init-command',);
            expect(entry.command,).toContain('/recording/input/recording-fish',);
            const [startup,] = entry.startupFiles;
            expect(startup?.relativePath,).toBe('recording-fish',);
            expect(startup?.content,).toContain('function fish_prompt',);
            expect(startup?.content,).toContain('function fish_greeting',);
            expect(startup?.content,).toContain('$HOME/.config/fish/config.fish',);
          },
        },),
        it({
          name: 'gives zsh its own executable, command, ZDOTDIR and start file',
          fn: async () => {
            const entry = recordedShellOf('zsh',);
            expect(entry.name,).toBe('zsh',);
            expect(entry.executable,).toBe('/usr/bin/zsh',);
            expect(entry.command.startsWith('ZDOTDIR=/recording/input/recording-zsh /usr/bin/zsh ',),)
              .toBe(true,);
            expect(entry.command,).toContain('--no-globalrcs',);
            expect(entry.command,).toContain('--interactive',);
            const [startup,] = entry.startupFiles;
            expect(startup?.relativePath,).toBe('recording-zsh/.zshrc',);
            expect(startup?.content,).toContain("PROMPT='recorder@recording:%~$ '");
            expect(startup?.content,).toContain('unsetopt PROMPT_SP',);
            expect(startup?.content,).toContain('HISTFILE=',);
            expect(startup?.content,).toContain('unset ZDOTDIR',);
            expect(startup?.content,).toContain('source "$HOME/.zshrc"',);
          },
        },),
        it({
          name: 'gives pwsh its own executable, command, profile folder and start file',
          fn: async () => {
            const entry = recordedShellOf('pwsh',);
            expect(entry.name,).toBe('pwsh',);
            expect(entry.executable,).toBe('/usr/local/bin/pwsh',);
            expect(entry.command.startsWith('XDG_CONFIG_HOME=/recording/input/recording-pwsh /usr/local/bin/pwsh ',),)
              .toBe(true,);
            expect(entry.command,).toContain('-NoLogo',);
            expect(entry.command,).toContain('-Interactive',);
            const [startup,] = entry.startupFiles;
            expect(startup?.relativePath,).toBe(
              'recording-pwsh/powershell/Microsoft.PowerShell_profile.ps1',
            );
            expect(startup?.content,).toContain('function prompt',);
            expect(startup?.content,).toContain('recorder@recording:');
            expect(startup?.content,).toContain('-PredictionSource None',);
            expect(startup?.content,).toContain('-HistorySaveStyle SaveNothing',);
            expect(startup?.content,).toContain('Remove-Item Env:XDG_CONFIG_HOME');
            expect(startup?.content,).toContain(
              '$HOME/.config/powershell/Microsoft.PowerShell_profile.ps1',
            );
          },
        },),
        it({
          name: 'lists every supported shell with one or more start files of its own',
          fn: async () => {
            expect(RECORDED_SHELL_NAMES,).toContain('bash',);
            expect(RECORDED_SHELL_NAMES,).toContain('fish',);
            expect(RECORDED_SHELL_NAMES,).toContain('zsh',);
            expect(RECORDED_SHELL_NAMES,).toContain('pwsh',);
            for (const name of RECORDED_SHELL_NAMES) {
              const entry = recordedShellOf(name,);
              expect(entry.startupFiles.length,).toBeGreaterThan(0,);
              for (const startup of entry.startupFiles) {
                expect(startup.relativePath.startsWith('/',),).toBe(false,);
                expect(startup.relativePath,).not.toContain('..',);
                expect(startup.content.length,).toBeGreaterThan(0,);
              }
            }
          },
        },),
        it({
          name: 'refuses a shell name it has no entry for',
          fn: async () => {
            let caught: unknown;
            try {
              recordedShellOf('nu' as never,);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(Error,);
            expect((caught as Error).message,).toContain('does not know shell "nu"',);
          },
        },),
      ],
    },),
  ],
},);
