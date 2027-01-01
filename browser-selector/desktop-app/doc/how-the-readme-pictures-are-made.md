# How the README pictures are made

The two pictures in `package/browser-selector/desktop-app/asset/readme/`
show the picker in a headless `monochromatic-nested-wayland-session` at 560 by 320 logical pixels and scale 2,
once light and once dark.
The address is `https://example.test/reading`.
The four rows are invented browsers from desktop entries in a disposable home,
and `XDG_DATA_DIRS` points at an empty folder so no browser installed on the computer appears.
Set `scratch` to a short folder under `${HOME}/temp/agent`,
because a private D-Bus socket address holds at most 107 bytes,
and `programs` to an unpacked release archive.

```sh
# From the repository root, with `scratch` and `programs` set.
mkdir --parents --mode=700 "$scratch/home/.local/share/applications" "$scratch/home/.config" "$scratch/no-system-data" "$scratch/out" "$scratch/runtime"
printf '[Desktop Entry]\nType=Application\nName=Alder Browser\nExec=/usr/bin/true %%U\nMimeType=x-scheme-handler/http;x-scheme-handler/https;\n' > "$scratch/home/.local/share/applications/alder-browser.desktop"
printf '[Desktop Entry]\nType=Application\nName=Birch Browser\nExec=/usr/bin/true %%U\nMimeType=x-scheme-handler/http;x-scheme-handler/https;\n' > "$scratch/home/.local/share/applications/birch-browser.desktop"
printf '[Desktop Entry]\nType=Application\nName=Cedar Browser\nExec=/usr/bin/true %%U\nMimeType=x-scheme-handler/http;x-scheme-handler/https;\n' > "$scratch/home/.local/share/applications/cedar-browser.desktop"
printf '[Desktop Entry]\nType=Application\nName=Dune Browser\nExec=/usr/bin/true %%U\nMimeType=x-scheme-handler/http;x-scheme-handler/https;\n' > "$scratch/home/.local/share/applications/dune-browser.desktop"
printf '[Added Associations]\nx-scheme-handler/http=alder-browser.desktop;birch-browser.desktop;cedar-browser.desktop;dune-browser.desktop;\nx-scheme-handler/https=alder-browser.desktop;birch-browser.desktop;cedar-browser.desktop;dune-browser.desktop;\n' > "$scratch/home/.config/mimeapps.list"

for scheme in light dark; do
  socket="$scratch/$scheme.sock"
  env --unset=DBUS_SESSION_BUS_ADDRESS --unset=WAYLAND_DISPLAY --unset=DISPLAY --unset=XAUTHORITY \
    HOME="$scratch/home" XDG_RUNTIME_DIR="$scratch/runtime" XDG_DATA_DIRS="$scratch/no-system-data" LANG=C.UTF-8 \
    monochromatic-nested-wayland-session --headless --gpu software --socket "$socket" --size 560x320 --scale 2 \
    --color-scheme "$scheme" -- "$programs/monochromatic-browser-selector-server" --picker-on-its-own \
    https://example.test/reading &
  session=$!
  while [ ! -S "$socket" ]; do sleep 0.1; done
  sleep 2
  python3 -c 'import socket,sys; s=socket.socket(socket.AF_UNIX); s.connect(sys.argv[1]); s.sendall(("screenshot "+sys.argv[2]+"\n").encode()); s.shutdown(socket.SHUT_WR); print(s.recv(4096).decode().strip())' "$socket" "$scratch/out/$scheme.png"
  python3 -c 'import socket,sys; s=socket.socket(socket.AF_UNIX); s.connect(sys.argv[1]); s.sendall(b"quit\n"); s.shutdown(socket.SHUT_WR); print(s.recv(4096).decode().strip())' "$socket"
  wait "$session"
  magick "$scratch/out/$scheme.png" -alpha off "$scratch/out/$scheme-rgb.png"
  avifenc --ignore-exif --ignore-xmp --ignore-icc --speed 6 --qcolor 80 --yuv 444 --advanced c:tune=ssim \
    "$scratch/out/$scheme-rgb.png" "package/browser-selector/desktop-app/asset/readme/picker-$scheme.avif"
done
```
