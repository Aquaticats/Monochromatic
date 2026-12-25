#!/usr/bin/env bash
# Temporary: everything one rented machine answers before the branch is done.
set -uo pipefail
here="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
app="$(dirname -- "$here")"
root="$(git -C "$app" rev-parse --show-toplevel)"
export SLINT_ENABLE_EXPERIMENTAL_FEATURES=internal-types
bash "$here/run.sh" 0 'window-stack:1 window:10 sound:2'
as_root() { if [ "$(id -u)" = 0 ]; then "$@"; else sudo "$@"; fi; }
as_root env DEBIAN_FRONTEND=noninteractive apt-get install -y -qq --no-install-recommends fonts-noto-cjk dbus xdg-user-dirs strace gcc-mingw-w64-x86-64 >/dev/null
cd -- "$app" || exit 1
cargo clippy --release --all-targets -- -D warnings 2>&1 | tail -60; echo "CLIPPY status=$?"
as_root mkdir --parents --mode=700 /run/mp && as_root chown "$(id -u)" /run/mp
unprivileged=()
if setpriv --bounding-set=-dac_override,-dac_read_search true 2>/dev/null; then
  unprivileged=(setpriv "--bounding-set=-dac_override,-dac_read_search" "--inh-caps=-dac_override,-dac_read_search")
fi
SLINT_EMIT_DEBUG_INFO=1 XDG_RUNTIME_DIR=/run/mp "${unprivileged[@]}" cargo nextest run --locked --no-fail-fast 2>&1 | grep -v ' PASS \| SKIP ' | tail -60; echo "SUITE status=$?"
# The new test with what it tests taken out: it must fail.
cp src/engine_quit.rs /tmp/engine_quit.rs.kept
sed -i 's/^            end();$/            drop(end);/' src/engine_quit.rs
SLINT_EMIT_DEBUG_INFO=1 XDG_RUNTIME_DIR=/run/mp cargo nextest run --locked -E 'test(a_quit_from_outside)' 2>&1 | grep -v '^ *Compiling' | tail -30; echo "WITHOUT-THE-MEND status=$?"
cp /tmp/engine_quit.rs.kept src/engine_quit.rs
rustup target add x86_64-pc-windows-gnu && cargo check --locked --target x86_64-pc-windows-gnu 2>&1 | tail -8; echo "WINDOWS-CHECK status=$?"
cd -- "$root" || exit 1
pants --no-pantsd run //:chromapm.install 2>&1 | tail -5; echo "TOOLS status=$?"
export PATH="$root/.cache/chromapm-bin:$PATH"
pants --no-pantsd export-codegen //:check.files 2>&1 | tail -20; echo "CHECK-FILES status=$?"
for file in engine.rs engine_quit.rs engine_quit_from_any_thread.rs engine_quit_tests.rs main.rs media_controls_feed.rs; do
  echo "LINT $file"
  monochromatic-lint "package/music-player/desktop-app/src/$file" > /tmp/lint.out 2>&1; status=$?
  grep -v 'avoidable-closure' /tmp/lint.out | grep '"severity":"error"\|"severity":"warn"' | cut -c1-260 | head -12
  echo "LINT $file status=$status"
done
echo VERIFY_DONE
