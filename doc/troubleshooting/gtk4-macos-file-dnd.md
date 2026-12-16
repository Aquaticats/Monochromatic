# GTK4 on macOS before 4.24.0: Finder file drops return no path and outbound drags are rejected

Native file drag-and-drop between a gtk4-rs app and Finder on macOS does not work out of the box:
inbound drops deliver the file but `g_file_get_path` returns `None`,
and outbound drags to Finder are rejected.
Measured on `m1` (macOS 26.5.2),
gtk4-rs against Homebrew GTK 4.x,
over RustDesk.
The drags do reach the app (the source and target callbacks fire),
so this is GTK/macOS handling,
not a remote-input artifact.

## Symptom

### Inbound (Finder -> GTK): delivered, but the path needs recovering

A file dropped from Finder is received by a stock `GtkDropTarget` (`GdkFileList`) and the drop is accepted,
but each file's `path()` is `None`.
Logging the URI shows why:

```txt
inbound file drop  path=None  uri=file%3A///Volumes/Data/Backup/user/focus.out.txt
```

`%3A` is a percent-encoded colon:
the macOS GDK backend encoded the scheme separator,
producing `file%3A///...` instead of `file:///...`.
That is not a valid `file:` URI,
so `g_file_get_path` returns `None`.
It is not a permission/TCC issue:
the full correct path is present in the URI.

### Outbound (GTK -> Finder): rejected

A `GtkDragSource` that hands out a file starts (its `prepare` callback fires) but Finder rejects the
drop and the cursor bounces back.
Tested two ways,
both rejected:

- `GdkFileList` content (`ContentProvider::for_value`).
- `text/uri-list` content with a correctly-encoded `file:///Volumes/.../dragme.txt` URI
  (`ContentProvider::for_bytes`),
   verified in the log:

  ```txt
  outbound drag prepared (text/uri-list) uri=file:///Volumes/MacData/agent-spikes/dragme.txt
  ```

## Root cause

### Inbound scheme encoding

GTK's macOS pasteboard reader concatenates `file://` with the path and percent-encodes the result with
`NSCharacterSet URLPathAllowedCharacterSet`,
which excludes the colon.
At GTK 4.22.5,
[`gdk/macos/gdkmacospasteboard.c:192-193`][gtk-4.22.5-encoding] contains:

```c
uriString = [@"file://" stringByAppendingString:uriString];
uriString = [uriString stringByAddingPercentEncodingWithAllowedCharacters:[NSCharacterSet URLPathAllowedCharacterSet]];
```

GTK's merge request [!9966][gtk-mr-9966] changes that block to `NSURL fileURLWithPath:` and `absoluteString`,
drawn from the native macOS API;
GTK 4.24.2 [`gdk/macos/gdkmacospasteboard.c:202-204`][gtk-4.24.2-fix] has the corrected form.
The inbound quirk is therefore in GTK versions before that fix,
and the measured binary used the encoding shown in section `Inbound scheme encoding`.

### Outbound pasteboard representation

A correctly-encoded URI is also rejected,
so the outbound failure is not the inbound colon-encoding bug.
The macOS drag source advertises MIME types through `_gdk_macos_pasteboard_to_ns_type`,
at [`gdk/macos/gdkmacospasteboard.c:328-340`][gtk-4.22.5-types].
The backend does not write the dragged file to the `NSPasteboard` as an `NSURL` file item for a Finder drag-copy;
a native AppKit `NSDraggingItem` with `NSURL::fileURLWithPath` is what Finder accepted.

## Verification

Version and venue under test:
macOS 26.5.2 on `m1`,
Homebrew GTK 4.x with gtk4-rs,
over RustDesk.
The source trace was read against GTK 4.22.5 and GTK 4.24.2.
The repository's file-manager app carries both sides of the fix:
the inbound recovery in `package/file-manager/app/src/dnd.rs` (`recover_path`)
and the outbound shim in `package/file-manager/app/src/mac_drag.rs` (`start_file_drag`).

Runnable harness:
build and run the macOS file-manager app,
drag a file from Finder onto the app window,
and drag a listed file from the app back to a Finder folder.

Working catalog:

- Inbound:
  the log shows `path=None  uri=file%3A///...`;
  unescaping the URI and rebuilding the `GFile` returns the correct path.
- Outbound:
  the native AppKit drag source copies the file into the Finder folder
  and logs `started native macOS file drag session`.

Failing catalog:

- Inbound:
  stock `GtkDropTarget` (`GdkFileList`) gives `path() == None` and the malformed URI above.
- Outbound:
  `GtkDragSource` with `GdkFileList` content is rejected by Finder.
- Outbound:
  `GtkDragSource` with `text/uri-list` content carrying a correctly-encoded file URI is rejected by Finder.
- Outbound with a malformed URI is not a separate failure:
  fixing the encoding alone does not make the GTK drag source acceptable to Finder.

## Verified workarounds

### Inbound: recover the path from the URI

Do not rely on `g_file_get_path` for dropped files on affected macOS GTK versions.
Unescape the URI (or fix the scheme) and rebuild the `GFile`:

```rust
let uri = file.uri();                                  // "file%3A///Volumes/.../name"
let fixed = glib::Uri::unescape_string(&uri, None);    // -> "file:///Volumes/.../name"
let path = fixed.and_then(|u| gio::File::for_uri(&u).path());
```

The repository's implementation is `recover_path` in `package/file-manager/app/src/dnd.rs`;
it returns `file.path()` when present and otherwise unescapes the URI and rebuilds the `GFile`.
Tradeoff:
every dropped file pays one URI unescape and rebuild,
and the workaround is needed only while the running GTK carries the encoding bug;
upgrading to a GTK release with the `NSURL` fix removes it.

### Outbound: native AppKit drag source

Use a native AppKit drag source in Rust (`objc2`),
analogous to the Windows OLE shim in `gtk4-windows-outbound-file-drag.md`.
Dragging the handle to a Finder folder copies the file,
and the source logs `started native macOS file drag session`.
Wire it,
like the Windows shim,
from a `GtkGestureDrag` `drag-begin` (guarded to macOS);
keep `GtkDragSource` on Linux/Wayland.

Tradeoff:
this adds macOS-only AppKit code beside GTK's drag source,
bypasses GTK's content-provider path for outbound file drags,
and offers only a copy operation;
the app must keep both the Wayland `GtkDragSource` and this shim wired per platform.
It works around the backend gap without changing GTK and does not repair GTK's own drag source.

#### Reference implementation

macOS-only dependencies (resolved during the measured spike to objc2 0.6.4,
objc2-app-kit 0.3.2,
objc2-foundation 0.3.2):

```toml
# package/file-manager/app/Cargo.toml, macOS-only dependency block
[target.'cfg(target_os = "macos")'.dependencies]
objc2 = "0.6"
objc2-foundation = { version = "0.3", features = ["NSString", "NSURL", "NSArray", "NSGeometry"] }
objc2-app-kit = { version = "0.3", features = [
    "NSApplication", "NSResponder", "NSView", "NSWindow", "NSEvent",
    "NSDragging", "NSDraggingItem", "NSDraggingSession", "NSPasteboard", "NSImage",
] }
```

The drag (`mac_drag.rs`,
excerpt with tracing warnings omitted):

```rust
// package/file-manager/app/src/mac_drag.rs (excerpt; tracing warnings omitted)
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, ProtocolObject};
use objc2::{AnyThread, MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{
    NSApplication, NSDragOperation, NSDraggingContext, NSDraggingItem, NSDraggingSession,
    NSDraggingSource, NSImage,
};
use objc2_foundation::{
    NSArray, NSObject, NSObjectProtocol, NSPoint, NSRect, NSSize, NSString, NSURL,
};

const DRAG_ICON_SIZE: f64 = 32.0;

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "MonochromaticGtkDragSource"]
    struct DragSource;

    unsafe impl NSObjectProtocol for DragSource {}

    unsafe impl NSDraggingSource for DragSource {
        #[unsafe(method(draggingSession:sourceOperationMaskForDraggingContext:))]
        fn source_operation_mask(
            &self,
            _session: &NSDraggingSession,
            _context: NSDraggingContext,
        ) -> NSDragOperation {
            NSDragOperation::Copy
        }
    }
);

impl DragSource {
    fn new(mtm: MainThreadMarker) -> Retained<Self> {
        unsafe { msg_send![Self::alloc(mtm), init] }
    }
}

pub fn start_file_drag(path: &str) {
    let Some(mtm) = MainThreadMarker::new() else { return };
    let app = NSApplication::sharedApplication(mtm);
    let Some(window) = app.keyWindow() else { return };
    let Some(view) = window.contentView() else { return };
    let Some(event) = app.currentEvent() else { return };

    let source = DragSource::new(mtm);
    unsafe {
        let url = NSURL::fileURLWithPath(&NSString::from_str(path));
        let item = NSDraggingItem::initWithPasteboardWriter(
            NSDraggingItem::alloc(),
            ProtocolObject::from_ref(&*url),
        );
        let size = NSSize::new(DRAG_ICON_SIZE, DRAG_ICON_SIZE);
        let frame = NSRect::new(NSPoint::new(0.0, 0.0), size);
        let image = NSImage::initWithSize(NSImage::alloc(), size);
        let contents: &AnyObject = &image;
        item.setDraggingFrame_contents(frame, Some(contents));

        let items = NSArray::from_slice(&[&*item]);
        let _session = view.beginDraggingSessionWithItems_event_source(
            &items,
            &event,
            ProtocolObject::from_ref(&*source),
        );
    }
}
```

objc2 0.6 / objc2-app-kit 0.3.2 gotchas (each cost a compile iteration):

- `NSObject` must be imported into the module even though it only appears inside `#[unsafe(super(NSObject))]`:
   `define_class!` resolves the superclass in the caller's scope,
   so an unimported `NSObject` fails with `E0425 cannot find type`.
- `NSDraggingSource` is a main-thread-only protocol (bound `NSObjectProtocol + MainThreadOnly`),
   so the class must be declared `#[thread_kind = MainThreadOnly]`;
   without it the error is a cryptic `E0271 ThreadKind == dyn MainThreadOnly` on the `unsafe impl` line.
   A `MainThreadOnly` class allocates with `MainThreadOnly::alloc(mtm)`,
   not `AnyThread::alloc()`.
- `NSURL: NSPasteboardWriting` conformance lives in objc2-app-kit (feature `NSPasteboard`),
   not objc2-foundation,
   and is invisible on the objc2-foundation `NSURL` page.
- `setDraggingFrame_contents` wants `Option<&AnyObject>`;
   widen explicitly
  (`let contents: &AnyObject = &image;`),
   since `Some(&*image)` will not infer the coercion.
- In `define_class!`,
   the method carries the full selector `#[unsafe(method(draggingSession:sourceOperationMaskForDraggingContext:))]`;
   all five `NSDraggingSource` methods are optional,
   so implementing only the mask method compiles.

### Cross-platform DnD picture

- Linux (Wayland,
   primary):
   full native DnD both directions,
   no workarounds.
- Windows:
   inbound works (stock `GtkDropTarget`);
   outbound needs a native Win32 OLE shim (built and verified).
  See `gtk4-windows-outbound-file-drag.md`.
- macOS:
   inbound works with an in-app URI-unescape;
   outbound works via a native `objc2` AppKit drag shim (built and verified;
   reference implementation above).

The pattern:
GTK's non-Wayland backends need per-platform native drag sources for outbound file DnD to the OS file manager.
This does not change the GTK4 toolkit decision (it is the only option satisfying the Wayland DnD hard constraint;
the winit-based alternatives have no Wayland DnD at all),
but these shims are a known,
bounded cost for the Windows and macOS targets.

## What does not work

- On the affected macOS GTK version,
  a dropped `GdkFileList` gives `None` from `g_file_get_path` and `GFile::path()`,
  because the scheme colon is encoded.
- Sending `GdkFileList` content through `GtkDragSource` to Finder:
  rejected regardless of a correct URI.
- Sending correctly-encoded `text/uri-list` content through `GtkDragSource` to Finder:
  rejected,
  so the inbound encoding fix alone does not solve outbound drops.
- Assuming the outbound failure and the inbound encoding bug have one cause:
  the correctly-encoded outbound test disproves that.

## Upstream filing decision

The `.out-of-scope/` directory has no GTK,
Finder,
or macOS drag-and-drop exemption.

1.  **Is it really upstream's fault?**
    The inbound scheme encoding is a GTK regression,
    fixed upstream by merge request [!9966][gtk-mr-9966] in GTK 4.24.0.
    The outbound behavior is a backend limitation observed at the consumer boundary.
2.  **Can upstream fix it?**
    The inbound fix exists upstream;
    no outbound GTK patch was proposed because the consumer-side AppKit shim works.
3.  **Are they supporting this use case?**
    Yes;
    Finder file drag-and-drop is the expected behavior on macOS.
4.  **Would the repo welcome our contribution?**
    Not evaluated because the inbound fix is already upstream and no outbound change is proposed.
5.  **Will they likely fix it?**
    The inbound fix is merged in GTK 4.24.0;
    no maintainer signal is inferred for the outbound gap.
6.  **Have we prototyped a minimal compatible fix?**
    The inbound fix is upstream;
    the outbound consumer-side shim is built and verified in `package/file-manager/app/src/mac_drag.rs`.

No upstream issue,
comment,
or patch was sent.

[gtk-4.22.5-encoding]: https://gitlab.gnome.org/GNOME/gtk/-/blob/bd25f1e2dc2c2fbf3b8864e61afe642910ba359c/gdk/macos/gdkmacospasteboard.c#L192-L193
[gtk-4.22.5-types]: https://gitlab.gnome.org/GNOME/gtk/-/blob/bd25f1e2dc2c2fbf3b8864e61afe642910ba359c/gdk/macos/gdkmacospasteboard.c#L328-L340
[gtk-4.24.2-fix]: https://gitlab.gnome.org/GNOME/gtk/-/blob/2938ffc815387baf7c7894dfe6e345fa35761eaf/gdk/macos/gdkmacospasteboard.c#L202-L204
[gtk-mr-9966]: https://gitlab.gnome.org/GNOME/gtk/-/merge_requests/9966
