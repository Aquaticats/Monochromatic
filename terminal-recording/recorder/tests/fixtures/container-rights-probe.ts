#!/usr/bin/env node

/**
 Fixture command that proves the scenario's requested capability, sysctl,
 packages and kernel module are available inside the recording container.

 The staged file loses its extension, so it holds no TypeScript syntax.
 */
(() => {
  const { spawnSync, } = process.getBuiltinModule('node:child_process',);
  const { mkdirSync, mkdtempSync, readFileSync, writeFileSync, } = process.getBuiltinModule('node:fs',);
  const { tmpdir, } = process.getBuiltinModule('node:os',);
  const { join, } = process.getBuiltinModule('node:path',);
  const commands = [
    { command: 'ip', args: ['link', 'add', 'dev', 'wgprobe', 'type', 'wireguard',], },
    { command: 'ip', args: ['link', 'delete', 'dev', 'wgprobe',], },
    { command: 'wg', args: ['--version',], },
    { command: 'sops', args: ['--version',], },
    { command: 'age', args: ['--version',], },
    { command: 'age-keygen', args: ['--version',], },
    { command: 'rg', args: ['--version',], },
    {
      command: 'sh',
      args: [
        '-c',
        'test -e /usr/lib/libEGL.so.1 && test -e /usr/lib/libGLESv2.so.2 && test -f /usr/share/glvnd/egl_vendor.d/50_mesa.json',
      ],
    },
    { command: 'wayland-scanner', args: ['--version',], },
    {
      command: 'sh',
      args: [
        '-c',
        'test -e /usr/lib/libxkbcommon.so.0 && test -f /usr/share/X11/xkb/symbols/us',
      ],
    },
    {
      command: 'sh',
      args: [
        '-c',
        'test -f /usr/share/wayland-protocols/stable/xdg-shell/xdg-shell.xml',
      ],
    },
    { command: 'nc', args: ['-h',], },
    { command: 'cargo', args: ['--version',], },
    { command: 'rustc', args: ['--version',], },
    { command: 'rustdoc', args: ['--version',], },
  ];
  for (const entry of commands) {
    const result = spawnSync(entry.command, entry.args, { encoding: 'utf8', },);
    if (result.status !== 0) {
      console.error(`${entry.command} failed: ${result.stderr}`,);
      process.exit(1,);
    }
    if (entry.command === 'cargo' && !result.stdout.includes('nightly',)) {
      console.error(`cargo is not nightly: ${result.stdout}`,);
      process.exit(1,);
    }
  }
  const crate = mkdtempSync(join(tmpdir(), 'rust-probe-',),);
  mkdirSync(join(crate, 'src',),);
  writeFileSync(
    join(crate, 'Cargo.toml',),
    '[package]\nname = "rust-probe"\nversion = "0.1.0"\nedition = "2024"\n\n[workspace]\n',
  );
  writeFileSync(
    join(crate, 'src', 'main.rs',),
    'fn main() { println!("{}", "rust probe ok"); }\n',
  );
  const compiled = spawnSync(
    'cargo',
    ['run', '--quiet', '--manifest-path', join(crate, 'Cargo.toml',),],
    { encoding: 'utf8', },
  );
  if (compiled.status !== 0 || !compiled.stdout.includes('rust probe ok',)) {
    console.error(`cargo run failed: ${compiled.stderr}`,);
    process.exit(1,);
  }
  if (readFileSync('/proc/sys/net/ipv4/conf/all/src_valid_mark', 'utf8',).trim() !== '1') {
    console.error('src_valid_mark is not 1',);
    process.exit(1,);
  }
  console.log('rights probe ok',);
})();
