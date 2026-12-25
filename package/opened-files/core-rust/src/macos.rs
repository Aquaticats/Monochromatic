//! macOS:
//! the open URLs that AppKit sends to the running application's delegate.
//!
//! macOS does not start a second program for a song opened in Finder.
//! It sends `application:openURLs:` to the running app's delegate,
//! which is winit's own class `WinitApplicationDelegate`.
//! winit 0.30 has no such method,
//! so [`install_macos_open_handler`] adds one to the class with `class_addMethod` after the event loop exists,
//! and sets the delegate again.
//! The added method turns each file URL into its path bytes and stores them in the shared
//! [`DeliveryState`](crate::delivery::DeliveryState);
//! paths that arrive before the engine registers its callback wait there,
//! and later ones are handed to it in order.
//!
//! When the class or the delegate is not there under that name,
//! [`install_macos_open_handler`] logs one line and returns `None` instead of panicking,
//! so the player still starts.

/// Imports the raw C string and the byte view of an operating-system string.
/// What:
///     `CStr` reads a NUL-terminated C string of bytes;
///     `OsStrExt` gives those bytes to `OsStr::from_bytes`.
/// Why:
///     `NSURL::fileSystemRepresentation` gives a C string of path bytes,
///     which may hold bytes that are not UTF-8;
///     reading them as bytes keeps spaces,
/// non-ASCII letters and non-UTF-8 names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Buffer.from(ptr).toString('latin1') preserves the raw bytes.
/// ```
use std::ffi::CStr as PathCStr;
use std::os::unix::ffi::OsStrExt as PathBytesExt;
/// Imports the borrowed path type.
/// What:
///     `Path` is a borrowed file path,
///     the sibling of the owned `PathBuf`.
/// Why:
///     Tests call the path reader with a borrow of an operating-system string.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::Path;
/// Imports the owned path type.
/// What:
///     `PathBuf` is an owned file path,
///     the sibling of the borrowed `Path`.
/// Why:
///     A received path is kept after the URL's bytes are no longer borrowed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathBuf = string;
/// ```
use std::path::PathBuf;
/// Imports the shared owner of one value across threads.
/// What:
///     `Arc` counts the owners of one value across threads,
///     the sibling of the single-thread `Rc`.
/// Why:
///     The delegate method's thread and the program's thread share the delivery state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every object is shared by reference.
/// ```
use std::sync::Arc;
/// Imports the one-time cell holding the delivery state.
/// What:
///     `OnceLock` holds one value set once,
///     safely shared by every thread,
///     the sibling of `OnceCell` without a race.
/// Why:
///     The Objective-C method is a plain function pointer with no closure data,
///     so it reaches the one process-wide delivery state through this static cell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: let delivery: DeliveryState | undefined = undefined;
/// ```
use std::sync::OnceLock;

/// Imports how one C string is passed to the Objective-C runtime.
/// What:
///     `CStr` is a NUL-terminated C string literal or borrow.
/// Why:
///     Class names,
/// selectors and method type encodings are C strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CStr = string;
/// ```
use std::ffi::CStr;
/// Imports the length of time the shared crate signature names.
/// What:
///     `Duration` is a length of time.
/// Why:
///     The shared `hand_over_or_serve` entry point takes it on every system.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Duration = number; // milliseconds
/// ```
use std::time::Duration;

/// Imports the shared queue and callback of received opens.
/// What:
///     `DeliveryState` holds the paths that arrived before the program's callback is registered,
///     then hands every open to that callback in arrival order.
/// Why:
///     The added method stores each received open there and the holder gives it to the program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DeliveryState } from './delivery';
/// ```
use crate::delivery::DeliveryState;
/// Imports what one received open says and what became of a start.
/// What:
///     `Opened` holds the paths and token;
///     `Started` has the three start outcomes.
/// Why:
///     The method builds `Opened` and the platform entry point returns `Started`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Opened, Started } from './lib';
/// ```
use crate::{
    Opened,
    Started,
};
/// Imports the proof that code runs on the main thread.
/// What:
///     `MainThreadMarker` is a token that can only be made on the main AppKit thread.
/// Why:
///     `NSApplication` may only be messaged on the main thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: one main thread.
/// ```
use objc2::MainThreadMarker;
/// Imports the owned reference to an Objective-C object.
/// What:
///     `Retained` keeps an Objective-C object alive until it is dropped,
///     the sibling of a borrowed `&AnyObject`.
/// Why:
///     The shared application's delegate must stay alive while the method is added to it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every object is garbage-collected.
/// ```
use objc2::rc::Retained;
/// Imports the Objective-C runtime's dynamic class,
/// object,
/// selector and implementation types.
/// What:
///     `AnyClass` is an Objective-C class looked up by name;
///     `AnyObject` is any Objective-C object;
///     `Sel` is a method selector;
///     `Imp` is a bare method implementation pointer.
/// Why:
///     The method is added to winit's class at runtime and receives its arguments as raw objects.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: no dynamic Objective-C runtime in JS.
/// ```
use objc2::runtime::{
    AnyClass,
    AnyObject,
    Imp,
    Sel,
};
/// Imports the selector macro.
/// What:
///     `sel!` names one Objective-C method.
/// Why:
///     `application:openURLs:` is the AppKit delegate method this module adds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const selector = 'application:openURLs:';
/// ```
use objc2::sel;
/// Imports the application class.
/// What:
///     `NSApplication` is the one shared application object.
/// Why:
///     [`install_macos_open_handler`] reads the delegate from the shared application and sets it again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NSApplication } from 'appkit';
/// ```
use objc2_app_kit::NSApplication;
/// Imports the array and the file address type.
/// What:
///     `NSArray` is an ordered list of Objective-C objects;
///     `NSURL` is the address of a file or other resource.
/// Why:
///     `application:openURLs:` receives an `NSArray<NSURL>` of the files chosen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type NSArray<T> = T[];
/// type NSURL = URL;
/// ```
use objc2_foundation::{
    NSArray,
    NSURL,
};

/// What:
///     `WINIT_DELEGATE_CLASS` is the Objective-C class name winit 0.30 gives its application delegate.
/// Why:
///     The method is added to that class by name,
///     and a later winit with another name
///     makes [`install_macos_open_handler`] report one line instead of failing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WINIT_DELEGATE_CLASS = 'WinitApplicationDelegate';
/// ```
const WINIT_DELEGATE_CLASS: &CStr = c"WinitApplicationDelegate";

/// What:
///     `open_urls_selector` names the AppKit delegate method that receives the files to open.
/// Why:
///     AppKit sends this selector,
///     with the application and an array of file addresses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const openUrlsSelector = 'application:openURLs:';
/// ```
fn open_urls_selector() -> Sel {
    // What:     `sel!(application:openURLs:)` is the interned selector for the method.
    // Why:      Objective-C finds the added method by this selector.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return 'application:openURLs:';
    // ```
    return sel!(application:openURLs:);
}

/// What:
///     `OPEN_URLS_TYPE_ENCODING` is the Objective-C type encoding of the added method:
///     `void` return,
///     `self` and `_cmd` objects,
///     then two object arguments.
/// Why:
///     `class_addMethod` needs the exact encoding of the method's return and arguments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OPEN_URLS_TYPE_ENCODING = 'v@:@@';
/// ```
const OPEN_URLS_TYPE_ENCODING: &CStr = c"v@:@@";

/// What:
///     `DELIVERY` is the one delivery state of this process,
///     created on first use.
/// Why:
///     The added Objective-C method is a plain function with no closure,
///     so it reaches the queue and callback through this static cell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const delivery = new DeliveryState();
/// ```
static DELIVERY: OnceLock<Arc<DeliveryState>> = OnceLock::new();

/// What:
///     `delivery_state` returns the process's one delivery state,
///     creating it with an empty queue and no callback on first call.
/// Why:
///     The method and the holder must point at the same state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function deliveryState(): DeliveryState {
///   if (!delivery) delivery = new DeliveryState();
///   return delivery;
/// }
/// ```
fn delivery_state() -> &'static Arc<DeliveryState> {
    // What:     `get_or_init` returns the state already stored or stores the value the closure builds.
    // Why:      The first call creates it and every later call shares it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return delivery ??= new DeliveryState();
    // ```
    return DELIVERY.get_or_init(|| {
        // What:     `Arc::new(DeliveryState::new())` shares one empty queue and no callback.
        // Why:      Every holder and the added method reach this same state.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new DeliveryState();
        // ```
        return Arc::new(DeliveryState::new());
    });
}

/// What:
///     `path_from_file_system_representation` turns the C string of a URL's
///     `fileSystemRepresentation` into a path with the same bytes.
///     `bytes` is the borrowed NUL-terminated byte string.
/// Why:
///     macOS file names can hold spaces,
///     letters outside ASCII and bytes that are not UTF-8;
///     reading the representation's bytes keeps all of them unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathFromFileSystemRepresentation(bytes: Uint8Array): string {
///   return Buffer.from(bytes).toString('utf8'); // bytes kept as-is on Unix
/// }
/// ```
pub(crate) fn path_from_file_system_representation(bytes: &PathCStr) -> PathBuf {
    // What:     `bytes.to_bytes()` borrows the C string's bytes without the trailing NUL.
    // Why:      A path is arbitrary bytes and need not be UTF-8.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const raw = bytes; // the NUL was stripped by CStr
    // ```
    let path_bytes: &[u8] = bytes.to_bytes();
    // What:     `Path::new` borrows those bytes as a path view.
    // Why:      `PathBuf::from` takes a path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = raw;
    // ```
    let path: &Path = Path::new(std::ffi::OsStr::from_bytes(path_bytes));
    // What:     `path.to_path_buf()` copies the borrowed path into an owned `PathBuf`.
    // Why:      The bytes belong to the URL and do not outlive the call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return path.slice();
    // ```
    return path.to_path_buf();
}

/// What:
///     `path_of_url` reads one received `url`'s path,
///     or `None` when it is not a file address.
/// Why:
///     AppKit can send other URLs;
///     only file addresses name songs or folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathOfUrl(url: &NSURL): string | undefined {
///   if (!url.isFileURL()) return undefined;
///   return pathFromFileSystemRepresentation(url.fileSystemRepresentation());
/// }
/// ```
pub(crate) fn path_of_url(url: &NSURL) -> Option<PathBuf> {
    // What:     `url.isFileURL()` asks AppKit whether the address names a file on disk.
    // Why:      A web address names no path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!url.isFileURL()) return undefined;
    // ```
    if !url.isFileURL() {
        return None;
    }
    // What:     `url.fileSystemRepresentation()` returns the path bytes as a non-null C string pointer.
    // Why:      Its bytes preserve non-UTF-8 names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ptr = url.fileSystemRepresentation();
    // ```
    let representation = url.fileSystemRepresentation();
    // What:     `representation.as_ptr()` is the raw pointer, and `CStr::from_ptr` borrows the
    //           NUL-terminated bytes until the URL is dropped.
    // Why:      `path_from_file_system_representation` takes a `CStr`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = cstr(ptr);
    // ```
    let bytes: &CStr = unsafe { PathCStr::from_ptr(representation.as_ptr()) };
    // What:     `Some(...)` wraps the present path in the `Option` success variant.
    // Why:      The address is a file address and has a path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return pathFromFileSystemRepresentation(bytes);
    // ```
    return Some(path_from_file_system_representation(bytes));
}

/// What:
///     `open_urls_received` is the body of the added `application:openURLs:` method:
///     it reads every file address in `urls`,
///     in order,
///     and hands them to the shared delivery state as one `Opened`.
///     `urls` is the borrowed array of addresses.
/// Why:
///     The Objective-C method stays a thin wrapper and this conversion is a plain function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openUrlsReceived(urls: &NSArray<NSURL>): void {
///   const paths = [];
///   for (const url of urls) {
///     const path = pathOfUrl(url);
///     if (path !== undefined) paths.push(path);
///   }
///   deliveryState().openReceived({ paths, activationToken: undefined });
/// }
/// ```
pub(crate) fn open_urls_received(urls: &NSArray<NSURL>) {
    // What:     `Vec<PathBuf>::new()` is an empty growable list of owned paths.
    // Why:      Every file address of the call becomes one path in the same order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const paths: string[] = [];
    // ```
    let mut paths: Vec<PathBuf> = Vec::new();
    // What:     `urls.to_vec()` copies the array's retained elements into a `Vec`.
    // Why:      It gives a simple iteration over each `NSURL` in order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const items = [...urls];
    // ```
    for url in urls.to_vec() {
        // What:     `match` joins a file path or leaves out an address that is not a file address.
        // Why:      Only a file address names a path the player can read.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const path = pathOfUrl(url);
        // if (path !== undefined) paths.push(path);
        // ```
        match path_of_url(&url) {
            Some(path) => paths.push(path),
            None => {
                tracing::warn!("an address that is not a file address was left out of the open")
            }
        }
    }
    // What:     `Opened { paths, activation_token: None }` builds the value the callback receives;
    //           macOS sends no activation token with this method.
    // Why:      The program gets the received paths in the same shape as on Linux.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const opened = { paths, activationToken: undefined };
    // ```
    let opened: Opened = Opened {
        paths,
        activation_token: None,
    };
    // What:     `delivery_state().open_received(opened)` hands the open to the callback,
    //           or queues it while no callback is registered yet.
    // Why:      AppKit calls this before or after the engine stands.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // deliveryState().openReceived(opened);
    // ```
    delivery_state().open_received(opened);
}

/// What:
///     `application_open_urls` is the Objective-C method body added to the delegate class:
///     it takes `application:openURLs:`'s arguments and calls [`open_urls_received`].
///     `_this`,
///     `_cmd` and `_application` are the receiver,
///     selector and sending application,
///     none of which is read.
/// Why:
///     `class_addMethod` needs a plain `extern "C-unwind"` function pointer,
///     and this wraps one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function applicationOpenUrls(this, cmd, application, urls) {
///   openUrlsReceived(urls);
/// }
/// ```
unsafe extern "C-unwind" fn application_open_urls(
    _this: *mut AnyObject,
    _cmd: Sel,
    _application: *mut AnyObject,
    urls: *mut NSArray<NSURL>,
) {
    // What:     `&*urls` borrows the array the sender passed, which stays alive for this call.
    // Why:      `open_urls_received` reads it as a borrowed `NSArray`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // openUrlsReceived(urls as NSArray<NSURL>);
    // ```
    unsafe {
        open_urls_received(&*urls);
    }
}

/// What:
///     `add_open_urls_method` adds `application:openURLs:` to `class` when the class lacks it
///     and answers whether it added the method.
///     `class` is the borrowed Objective-C class.
/// Why:
///     A later winit that already has the method keeps its own,
///     and a class without it receives ours.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function addOpenUrlsMethod(cls: AnyClass): boolean {
///   if (cls.instanceMethod(OPEN_URLS_SELECTOR)) return false;
///   return class_addMethod(cls, OPEN_URLS_SELECTOR, applicationOpenUrls, 'v@:@@');
/// }
/// ```
pub(crate) fn add_open_urls_method(class: &AnyClass) -> bool {
    // What:     `class.instance_method(selector)` finds a method already on the class or a superclass.
    // Why:      We must not replace a method the class already has.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (class.instanceMethod(selector) !== null) return false;
    // ```
    let selector: Sel = open_urls_selector();
    if class.instance_method(selector).is_some() {
        return false;
    }
    // What:     `class as *const AnyClass` is the raw class pointer that
    //           `objc2::ffi::class_addMethod` takes as a mutable pointer;
    //           `std::mem::transmute` turns the typed function into the bare `Imp` pointer the runtime wants.
    // Why:      Adding a method requires the runtime's C call and an untyped function pointer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const imp = applicationOpenUrls; // same code address
    // ```
    let implementation: Imp = unsafe {
        std::mem::transmute::<
            unsafe extern "C-unwind" fn(*mut AnyObject, Sel, *mut AnyObject, *mut NSArray<NSURL>),
            Imp,
        >(application_open_urls)
    };
    // What:     `objc2::ffi::class_addMethod` registers the method under the selector with its
    //           type encoding and returns whether it succeeded.
    // Why:      Objective-C dispatch then calls our function for `application:openURLs:`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return class_addMethod(cls, selector, imp, 'v@:@@');
    // ```
    let added: bool = unsafe {
        objc2::ffi::class_addMethod(
            (class as *const AnyClass).cast_mut(),
            selector,
            implementation,
            OPEN_URLS_TYPE_ENCODING.as_ptr(),
        )
        .as_bool()
    };
    // What:     The function's tail expression returns whether the method was added.
    // Why:      `install` checks that the class has the method before using it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return added;
    // ```
    return added;
}

/// What:
///     `install_on` adds the open method to the class of `delegate`,
///     when `delegate` is present and its class is named `expected_class_name`,
///     and returns a [`Holder`].
///     When it cannot,
///     it logs one warning line and returns `None`.
///     `delegate` is the borrowed application delegate (or nothing when AppKit has none);
///     `expected_class_name` is the class name the caller expects.
/// Why:
///     This is the part the tests call with a delegate of their own,
///     without creating an `NSApplication` or entering the event loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function installOn(delegate: AnyObject | undefined, expectedClassName: string): Holder | undefined {
///   if (!delegate || delegate.class().name() !== expectedClassName) { warn(...); return undefined; }
///   if (!addOpenUrlsMethod(delegate.class())) { warn(...); return undefined; }
///   return new Holder(deliveryState());
/// }
/// ```
pub(crate) fn install_on(
    delegate: Option<&AnyObject>,
    expected_class_name: &CStr,
) -> Option<Holder> {
    // What:     `delegate` is the `Option` of the borrowed delegate; `None` means AppKit has none.
    // Why:      A later winit or an early call has no delegate to attach to.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!delegate) { warn(...); return undefined; }
    // ```
    let Some(found_delegate) = delegate else {
        tracing::warn!(
            class = %expected_class_name.to_string_lossy(),
            "the open-URLs method was not added: the application has no delegate; Finder opens reach the player only as arguments"
        );
        return None;
    };
    // What:     `found_delegate.class()` is the object's dynamic class,
    //           and `.name()` is its NUL-terminated class name.
    // Why:      A later winit may use another class name, whose method we must not touch.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cls = delegate.class();
    // ```
    let class: &AnyClass = found_delegate.class();
    // What:     `class.name() == expected_class_name` compares the class name with the expected one.
    // Why:      Only winit's known delegate class is safe to extend.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (cls.name() !== expectedClassName) { warn(...); return undefined; }
    // ```
    if class.name() != expected_class_name {
        tracing::warn!(
            class = %expected_class_name.to_string_lossy(),
            "the open-URLs method was not added: the application delegate is not of that class; Finder opens reach the player only as arguments"
        );
        return None;
    }
    // What:     `add_open_urls_method` adds the method and reports whether the class now has it.
    // Why:      A later winit that already has it, or a runtime refusal, is told in one line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const added = addOpenUrlsMethod(cls);
    // ```
    let added: bool = add_open_urls_method(class);
    // What:     `if !added` logs one warning and returns `None`.
    // Why:      The player starts as today without the Finder method.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!added) { warn(...); return undefined; }
    // ```
    if !added {
        tracing::warn!(
            class = %expected_class_name.to_string_lossy(),
            "the open-URLs method was not added: the runtime refused it; Finder opens reach the player only as arguments"
        );
        return None;
    }
    // What:     `Some(Holder::new(Arc::clone(delivery_state())))` wraps the new holder in `Option`.
    // Why:      The program gets a holder with the same `deliver_to` as on Linux.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return new Holder(deliveryState());
    // ```
    return Some(Holder::new(Arc::clone(delivery_state())));
}

/// What:
///     `install_macos_open_handler` adds `application:openURLs:` to the running application's
///     delegate class,
///     sets the delegate again,
///     and returns a [`Holder`] through which the program receives the paths.
///     It returns `None` with one warning line when the class or the delegate is missing or
///     named differently (a later winit).
/// Why:
///     The player calls this after Slint has made its event loop and before it runs;
///     the method then receives Finder's open calls both before and after the window stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function installMacosOpenHandler(): Holder | undefined {
///   const mtm = MainThreadMarker.new();
///   if (!mtm) { warn(...); return undefined; }
///   const app = NSApplication.sharedApplication(mtm);
///   const holder = installOn(app.delegate(), 'WinitApplicationDelegate');
///   if (!holder) return undefined;
///   app.setDelegate(app.delegate());
///   return holder;
/// }
/// ```
pub fn install_macos_open_handler() -> Option<Holder> {
    // What:     `MainThreadMarker::new()` is `Some` only on the main thread;
    //           `None` means this is not the AppKit thread.
    // Why:      `NSApplication` may only be messaged on the main thread.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const mtm = MainThreadMarker.current();
    // ```
    let main_thread: Option<MainThreadMarker> = MainThreadMarker::new();
    // What:     `match` handles the two possibilities of `main_thread`.
    // Why:      A call from another thread must not panic or touch AppKit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (main_thread === undefined) { warn(...); return undefined; }
    // const mtm = main_thread;
    // ```
    let mtm: MainThreadMarker = match main_thread {
        Some(marker) => marker,
        None => {
            tracing::warn!(
                class = %WINIT_DELEGATE_CLASS.to_string_lossy(),
                "the open-URLs method was not added: not on the main thread; Finder opens reach the player only as arguments"
            );
            return None;
        }
    };
    // What:     `NSApplication::sharedApplication(mtm)` returns the one shared application object.
    // Why:      Its delegate is the object AppKit sends `application:openURLs:` to.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const app = NSApplication.sharedApplication(mtm);
    // ```
    let application: Retained<NSApplication> = NSApplication::sharedApplication(mtm);
    // What:     `application.delegate()` returns the current delegate, or `None`.
    // Why:      A delegate not there means this winit no longer sets one we know.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const delegate = app.delegate();
    // ```
    let delegate = application.delegate();
    // What:     `delegate.as_ref()` borrows the retained delegate so its raw pointer can be
    //           viewed as a plain `&AnyObject`; `Retained::as_ptr` hands out that pointer.
    // Why:      `install_on` checks its class name and adds the method to that class.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const delegateObject = delegate ? delegate : undefined;
    // ```
    let delegate_object: Option<&AnyObject> = match delegate.as_ref() {
        Some(held) => Some(unsafe { &*(Retained::as_ptr(held) as *const AnyObject) }),
        None => None,
    };
    // What:     `install_on(delegate_object, class name)` adds the method and reports the holder.
    // Why:      Finding or missing the delegate is the one place that logs the warning.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const holder = installOn(delegateObject, WINIT_DELEGATE_CLASS);
    // ```
    let holder: Option<Holder> = install_on(delegate_object, WINIT_DELEGATE_CLASS);
    // What:     `if holder.is_some()` sets the same delegate back on the application.
    // Why:      The plan adds the method and sets the delegate again so AppKit sees the class anew.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (holder && delegate) app.setDelegate(delegate);
    // ```
    if holder.is_some()
        && let Some(previous) = delegate.as_deref()
    {
        application.setDelegate(Some(previous));
    }
    // What:     `return holder;` returns the holder or `None`.
    // Why:      The program gets a receiver with the same `deliver_to` as on Linux.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return holder;
    // ```
    return holder;
}

/// What:
///     `Holder` receives the opens AppKit sends to the running application.
///     It holds the shared delivery state and has no name to give up on quit.
/// Why:
///     The program uses the same `Holder` type and `deliver_to` on Linux and macOS.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Holder { delivery: DeliveryState; }
/// ```
pub struct Holder {
    /// The queue and callback that the added method fills.
    delivery: Arc<DeliveryState>,
}

/// Methods of the macOS holder.
impl Holder {
    /// What:
    ///     `new` builds a holder around `delivery`.
    /// Why:
    ///     The installation returns it and the tests can build one directly.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(delivery: DeliveryState): Holder { return new Holder(delivery); }
    /// ```
    fn new(delivery: Arc<DeliveryState>) -> Holder {
        // What:     The field takes the shared owner of the delivery state.
        // Why:      Both the added method and this holder reach the same queue.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new Holder(delivery);
        // ```
        return Holder {
            delivery,
        };
    }

    /// What:
    ///     `deliver_to` registers `deliver` for every later open and hands it the opens that
    ///     arrived before,
    ///     in arrival order.
    ///     `deliver` is any callable that takes an `Opened`,
    ///     may be called from any thread,
    ///     and is kept for the holder's life.
    /// Why:
    ///     The program wires the holder to its engine once the engine exists;
    ///     an open that came while the window was being built is waiting.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// deliverTo(deliver: (opened: Opened) => void): void { this.delivery.deliverTo(deliver); }
    /// ```
    pub fn deliver_to(
        &self,
        deliver: impl Fn(Opened) + Send + Sync + 'static,
    ) {
        // What:     The delivery state stores the callback and calls it for each queued open.
        // Why:      The delegate method fills the same state for each later open.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.delivery.deliverTo(deliver);
        // ```
        self.delivery.deliver_to(deliver);
    }

    /// What:
    ///     `release_name` does nothing on macOS.
    /// Why:
    ///     macOS takes no bus name to give up.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// releaseName(): void {}
    /// ```
    pub fn release_name(&self) {}
}

/// What:
///     `hand_over_or_serve` creates and returns this process's receiver as `Started::Holding`.
///     `_app_id`,
///     `_paths` and `_bound` are the unused inputs of the shared signature.
/// Why:
///     On macOS each launch is a player of its own;
///     the player installs the delegate method later and receives Finder's files through this holder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function handOverOrServe(appId: string, paths: string[], bound: number): Started {
///   return { kind: 'holding', holder: new Holder(deliveryState()) };
/// }
/// ```
pub(crate) fn hand_over_or_serve(
    _app_id: &str,
    _paths: &[PathBuf],
    _bound: Duration,
) -> Started {
    // What:     `Started::Holding(...)` wraps the holder that will receive Finder's opens.
    // Why:      The player has one way to receive on every system with this crate's hand-over.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { kind: 'holding', holder: new Holder(deliveryState()) };
    // ```
    return Started::Holding(Holder::new(Arc::clone(delivery_state())));
}

/// Unit tests of the macOS open-URLs method,
/// in the sidecar file `macos_tests.rs`.
/// Role of the module:
/// macOS:
/// the open URLs AppKit sends to the running application's delegate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './macos_tests';
/// ```
#[cfg(test)]
#[path = "macos_tests.rs"]
mod tests;
