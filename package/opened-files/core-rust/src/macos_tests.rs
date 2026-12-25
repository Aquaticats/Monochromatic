//! Tests of the macOS delegate method and its path reading,
//! without an `NSApplication`,
//! a window or an event loop.

/// Imports the trait that gives a class its name.
/// What:
///     `ClassType` adds the `class()` associated function.
/// Why:
///     `ClassBuilder::new` needs `NSObject::class()` as the superclass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // NSObject class reference.
/// ```
use objc2::ClassType as ObjectClassType;
/// Imports the message-sending macro.
/// What:
///     `msg_send!` sends one Objective-C message at compile time.
/// Why:
///     The test allocates the delegate and sends `application:openURLs:` to it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // delegate.application_openURLs(urls);
/// ```
use objc2::msg_send;
/// Imports the owned Objective-C object types.
/// What:
///     `Allocated` is an object from `alloc` before `init`;
///     `Retained` keeps an object alive until dropped.
/// Why:
///     The test allocates a delegate object and keeps it alive while messaging it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every object is garbage-collected.
/// ```
use objc2::rc::{
    Allocated,
    Retained,
};
/// Imports the Objective-C runtime types the test builds its own delegate class from.
/// What:
///     `AnyClass` is a class,
/// `AnyObject` an object,
/// `ClassBuilder` builds a class at runtime,
///     `NSObject` is the root class,
/// `ClassType` gives a class its name.
/// Why:
///     The test uses a class of its own instead of winit's,
/// so no window or app exists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: no dynamic Objective-C runtime in JS.
/// ```
use objc2::runtime::{
    AnyClass,
    AnyObject,
    ClassBuilder,
    NSObject,
};
/// Imports the Foundation array and string types.
/// What:
///     `NSArray` is an ordered list of Objective-C objects;
///     `NSString` is an Objective-C string.
/// Why:
///     The test builds `NSArray<NSURL>` and the path strings of the addresses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type NSArray<T> = T[];
/// ```
use objc2_foundation::{
    NSArray,
    NSString,
    NSURL,
};
/// Imports the C string and its builder for a test path with invalid UTF-8 bytes.
/// What:
///     `CStr` is a NUL-terminated C string borrow;
///     `CString` owns one NUL-terminated byte string.
/// Why:
///     `fileSystemRepresentation` is a NUL-terminated C string;
///     a test of non-UTF-8 bytes builds one with `CString::new`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: strings are byte arrays on Unix.
/// ```
use std::ffi::{
    CStr,
    CString,
    OsString,
};
/// Imports the byte constructor of an operating-system string.
/// What:
///     `OsStringExt` adds `from_vec` to `OsString` on Unix.
/// Why:
///     The expected path of the non-UTF-8 test is built from its exact bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Buffer.toString('utf8') loses invalid bytes; the test keeps raw bytes.
/// ```
use std::os::unix::ffi::OsStringExt;
/// Imports the owned path type.
/// What:
///     `PathBuf` is an owned file path.
/// Why:
///     Received songs and folders are checked as paths in order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathBuf = string;
/// ```
use std::path::PathBuf;
/// Imports the shared owner and the lock for collecting delivered paths.
/// What:
///     `Arc` counts owners of one value across threads;
///     `Mutex` gives its holders turns.
/// Why:
///     The delivery callback receives paths on the delegate method's call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: one array shared by reference.
/// ```
use std::sync::{
    Arc,
    Mutex,
};

/// Imports the module under test.
/// What:
///     `super::*` brings every item of `macos.rs` into the test module.
/// Why:
///     The tests call the private installer,
/// the selector and the path reader directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as macos from './macos';
/// ```
use super::*;

/// What:
///     `delegate_class` registers a fresh Objective-C class with `name` under `NSObject`.
///     `name` is the C string class name.
/// Why:
///     Each test needs a class of its own,
///     with a name nothing else registered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function delegateClass(name: string): AnyClass { return classBuilder(name, NSObject).register(); }
/// ```
fn delegate_class(name: &CStr) -> &'static AnyClass {
    // What:     `ClassBuilder::new(name, NSObject::class())` prepares a fresh subclass of NSObject.
    // Why:      `NSObject` gives the instance `alloc` and `init`; no other class is touched.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const builder = ClassBuilder.new(name, NSObject);
    // ```
    let builder =
        ClassBuilder::new(name, NSObject::class()).expect("the headless test class name is unused");
    // What:     `builder.register()` finishes and registers the class.
    // Why:      Objective-C messaging needs a registered class.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return builder.register();
    // ```
    return builder.register();
}

/// What:
///     `delegate_instance` allocates and initializes an instance of `class`.
/// Why:
///     The message is sent to an instance,
///     as AppKit sends it to winit's delegate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function delegateInstance(cls: AnyClass): AnyObject { return new cls(); }
/// ```
fn delegate_instance(class: &'static AnyClass) -> Retained<AnyObject> {
    // What:     `msg_send![class, alloc]` is an `Allocated<AnyObject>`: the object before `init`.
    // Why:      Objective-C creates objects in two steps, allocation then initialization.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const allocated = Object.create(cls);
    // ```
    let allocated: Allocated<AnyObject> = unsafe { msg_send![class, alloc] };
    // What:     `msg_send![allocated, init]` returns the initialized retained object.
    // Why:      NSObject's `init` completes the object.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return allocated.init();
    // ```
    let instance: Retained<AnyObject> = unsafe { msg_send![allocated, init] };
    // What:     `instance` is the tail expression and returns the delegate.
    // Why:      The caller sends Objective-C messages to this object.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return instance;
    // ```
    return instance;
}

/// What:
///     `file_url` builds an `NSURL` for the file path `text`.
///     `text` is the path as text.
/// Why:
///     Finder hands the delegate file addresses,
///     not paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fileUrl(text: string): URL { return URL.fileURLWithPath(text); }
/// ```
fn file_url(text: &str) -> Retained<NSURL> {
    // What:     `NSString::from_str(text)` makes the Objective-C string of the path.
    // Why:      `NSURL::fileURLWithPath` takes an `NSString`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const nsText = NSString.fromStr(text);
    // ```
    let ns_text: Retained<NSString> = NSString::from_str(text);
    // What:     `NSURL::fileURLWithPath(&ns_text)` returns the file address.
    // Why:      AppKit's `openURLs:` list holds these addresses.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return NSURL.fileURLWithPath(nsText);
    // ```
    return NSURL::fileURLWithPath(&ns_text);
}

/// What:
///     `folder_url` builds an `NSURL` for the folder path `text`.
/// Why:
///     A folder opened in Finder arrives as a file address too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function folderUrl(text: string): URL { return URL.fileURLWithPath(text, true); }
/// ```
fn folder_url(text: &str) -> Retained<NSURL> {
    // What:     `NSString::from_str(text)` makes the Objective-C string of the path.
    // Why:      `NSURL::fileURLWithPath_isDirectory` takes an `NSString`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const nsText = NSString.fromStr(text);
    // ```
    let ns_text: Retained<NSString> = NSString::from_str(text);
    // What:     `NSURL::fileURLWithPath_isDirectory(&ns_text, true)` marks the address as a folder.
    // Why:      Finder sends folder addresses this way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return NSURL.fileURLWithPath(nsText, true);
    // ```
    return NSURL::fileURLWithPath_isDirectory(&ns_text, true);
}

/// What:
///     `send_open_urls` sends `application:openURLs:` to `delegate` with `urls`.
/// Why:
///     This is the Objective-C message AppKit sends to the app's delegate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sendOpenUrls(delegate: AnyObject, urls: NSURL[]): void {
///   delegate.application_openURLs(urls);
/// }
/// ```
fn send_open_urls(
    delegate: &AnyObject,
    urls: &[Retained<NSURL>],
) {
    // What:     `NSArray::from_retained_slice(urls)` wraps the retained URLs in an `NSArray`.
    // Why:      The delegate method's second argument is an `NSArray<NSURL>`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const array = [...urls];
    // ```
    let array: Retained<NSArray<NSURL>> = NSArray::from_retained_slice(urls);
    // What:     `msg_send![delegate, application: delegate, openURLs: &*array]` sends the message;
    //           the sending application argument is the delegate itself because the added
    //           method does not read it.
    // Why:      Objective-C dispatch looks up the method added to the delegate's class.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // delegate.application_openURLs(delegate, array);
    // ```
    let _: () = unsafe { msg_send![delegate, application: delegate, openURLs: &*array] };
}

/// What:
///     `the_missing_class_or_delegate_is_reported_without_a_panic` calls the installer with
///     no delegate and with a delegate of the wrong class.
/// Why:
///     A later winit may rename its class or drop the delegate;
///     the player must still start,
///     with one log line and no panic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('missing class or delegate is reported', () => {
///   expect(installOn(undefined, WINIT_DELEGATE_CLASS)).toBeUndefined();
///   expect(installOn(otherDelegate, WINIT_DELEGATE_CLASS)).toBeUndefined();
/// });
/// ```
#[test]
fn the_missing_class_or_delegate_is_reported_without_a_panic() {
    // What:     `install_on(None, WINIT_DELEGATE_CLASS)` simulates AppKit having no delegate.
    // Why:      The player must go on starting and log one line instead of panicking.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const absent = installOn(undefined, WINIT_DELEGATE_CLASS);
    // ```
    let absent: bool = install_on(None, WINIT_DELEGATE_CLASS);
    // What:     `assert!(!absent, ...)` fails unless the installer returned `false`.
    // Why:      The method cannot be added when there is no delegate to attach to.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(absent).toBe(false);
    // ```
    assert!(
        !absent,
        "a missing delegate must add nothing and must not panic"
    );
    // What:     `class` is a class of this test with a name that is not winit's.
    // Why:      Its instance stands for a delegate a later winit might use.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cls = delegateClass('OpenedFilesDifferentDelegate');
    // ```
    let class: &'static AnyClass = delegate_class(c"OpenedFilesDifferentDelegate");
    // What:     `delegate` is an instance of that class.
    // Why:      The installer is asked about a delegate whose class name is not winit's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const delegate = delegateInstance(cls);
    // ```
    let delegate: Retained<AnyObject> = delegate_instance(class);
    // What:     `install_on(Some(&delegate), WINIT_DELEGATE_CLASS)` asks with the wrong class name.
    // Why:      A later winit's different delegate is left alone, with one log line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const different = installOn(delegate, WINIT_DELEGATE_CLASS);
    // ```
    let different: bool = install_on(Some(&delegate), WINIT_DELEGATE_CLASS);
    // What:     `assert!(!different, ...)` fails if a foreign class was accepted.
    // Why:      Another class must not receive the added method.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(different).toBe(false);
    // ```
    assert!(
        !different,
        "a delegate of another class must add nothing and must not panic"
    );
}

/// What:
///     `the_added_method_delivers_paths_in_order_after_waiting_for_the_callback` adds the
///     method to a test class,
///     sends two opens and checks the paths.
/// Why:
///     The method must store what arrives before the engine stands and hand every path on in order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('added method queues and delivers paths in order', () => { ... });
/// ```
#[test]
fn the_added_method_delivers_paths_in_order_after_waiting_for_the_callback() {
    // What:     `class` is the test delegate class that receives the added method.
    // Why:      It stands for winit's delegate class without creating an application.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cls = delegateClass('OpenedFilesHeadlessDelegate');
    // ```
    let class: &'static AnyClass = delegate_class(c"OpenedFilesHeadlessDelegate");
    // What:     `delegate` is the instance AppKit's message is sent to.
    // Why:      The method is added to its class and dispatch must find it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const delegate = delegateInstance(cls);
    // ```
    let delegate: Retained<AnyObject> = delegate_instance(class);
    // What:     `added` is whether installing the method under this test class's name succeeded.
    // Why:      It must be true when the class and delegate match.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const added = installOn(delegate, 'OpenedFilesHeadlessDelegate');
    // ```
    let added: bool = install_on(Some(&delegate), c"OpenedFilesHeadlessDelegate");
    // What:     `assert!(added, ...)` fails if the method was not added.
    // Why:      The class must receive the method when its name matches.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(added).toBe(true);
    // ```
    assert!(added, "the method is added to the test delegate class");
    // What:     `holder` is this test's holder over the shared delivery state.
    // Why:      It registers the callback that the added method delivers to.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const holder = new Holder(deliveryState());
    // ```
    let holder: Holder = Holder::new(Arc::clone(delivery_state()));
    // What:     `assert!(class.instance_method(OPEN_URLS_SELECTOR).is_some(), ...)` checks the class now has the selector.
    // Why:      Without the added method, messaging the delegate would fail.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(cls.instanceMethod('application:openURLs:')).toBeDefined();
    // ```
    assert!(
        class.instance_method(sel!(application:openURLs:)).is_some(),
        "the class must now have application:openURLs:"
    );
    // What:     `song_one`, `folder` and `song_two` are file addresses with spaces and non-ASCII letters.
    // Why:      The test checks that such names arrive unchanged and in order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const songOne = fileUrl('/music/音乐 con espacios/曲 uno.flac');
    // ```
    let song_one: Retained<NSURL> = file_url("/music/音乐 con espacios/曲 uno.flac");
    // What:     `folder` is a folder address.
    // Why:      Finder can open a folder as well as a song.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = folderUrl('/music/音乐 con espacios');
    // ```
    let folder: Retained<NSURL> = folder_url("/music/音乐 con espacios");
    // What:     `song_two` is the second song in the same open call.
    // Why:      The order of several addresses must be kept.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const songTwo = fileUrl('/music/zweiter.flac');
    // ```
    let song_two: Retained<NSURL> = file_url("/music/zweiter.flac");
    // What:     `first_batch` is the array of those addresses in order.
    // Why:      It stands for one Finder open of several chosen items.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const firstBatch = [songOne, folder, songTwo];
    // ```
    let first_batch: Vec<Retained<NSURL>> = vec![song_one, folder, song_two];
    // What:     `send_open_urls(&delegate, &first_batch)` delivers the first open before any callback is registered.
    // Why:      This is the open that must wait in the delivery state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // sendOpenUrls(delegate, firstBatch);
    // ```
    send_open_urls(&delegate, &first_batch);
    // What:     `received` collects each callback's paths.
    // Why:      The test reads what the program would receive.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const received = [];
    // ```
    let received: Arc<Mutex<Vec<Vec<PathBuf>>>> = Arc::new(Mutex::new(Vec::new()));
    // What:     `sink` is one more owner of `received` for the callback.
    // Why:      The callback is `'static` and outlives this stack frame.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sink = received;
    // ```
    let sink: Arc<Mutex<Vec<Vec<PathBuf>>>> = Arc::clone(&received);
    // What:     `holder.deliver_to(move |opened| ...)` registers the callback and delivers the queued open.
    // Why:      The waiting paths must arrive in arrival order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // holder.deliverTo((opened) => sink.push(opened.paths));
    // ```
    holder.deliver_to(move |opened| {
        // What:     `sink.lock()` takes the lock; `.expect(...)` fails the test if poisoned.
        // Why:      The collected batches are shared across calls.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const guard = sink.lock();
        // ```
        let mut guard = sink.lock().expect("the received list is not poisoned");
        // What:     `guard.push(opened.paths)` records this callback's paths.
        // Why:      The test compares the recorded order with the sent order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // guard.push(opened.paths);
        // ```
        guard.push(opened.paths);
    });
    // What:     `expected_first` is the paths the test sent, in the same order.
    // Why:      It names the exact bytes the callback must have received.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const expectedFirst = ['/music/音乐 con espacios/曲 uno.flac', '/music/音乐 con espacios', '/music/zweiter.flac'];
    // ```
    let expected_first: Vec<PathBuf> = vec![
        PathBuf::from("/music/音乐 con espacios/曲 uno.flac"),
        PathBuf::from("/music/音乐 con espacios"),
        PathBuf::from("/music/zweiter.flac"),
    ];
    // What:     `after_first` reads the batches delivered so far.
    // Why:      It checks that the waiting open arrived once and in order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const afterFirst = received.lock();
    // ```
    let after_first = received.lock().expect("the received list is not poisoned");
    // What:     `assert_eq!(*after_first, vec![expected_first.clone()], ...)` compares the first batch.
    // Why:      The callback must get exactly the waiting open's paths, in order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(afterFirst).toEqual([expectedFirst]);
    // ```
    assert_eq!(
        *after_first,
        vec![expected_first.clone()],
        "the queued open must arrive once with its paths in order"
    );
    // What:     `drop(after_first)` releases the lock before the next callback runs.
    // Why:      The callback would block on the same lock if it were still held.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // lock released
    // ```
    drop(after_first);
    // What:     `later` is a later open sent while the player runs.
    // Why:      Later opens must go straight to the callback.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const later = [fileUrl('/music/音乐 con espacios/曲 dos.flac')];
    // ```
    let later: Vec<Retained<NSURL>> = vec![file_url("/music/音乐 con espacios/曲 dos.flac")];
    // What:     `send_open_urls(&delegate, &later)` sends the later open.
    // Why:      It must reach the registered callback.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // sendOpenUrls(delegate, later);
    // ```
    send_open_urls(&delegate, &later);
    // What:     `after_later` reads every batch after the later open.
    // Why:      It checks the later open arrived after the first batch.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const afterLater = received.lock();
    // ```
    let after_later = received.lock().expect("the received list is not poisoned");
    // What:     `assert_eq!(after_later.len(), 2, ...)` and comparing the second batch checks the later open.
    // Why:      The callback must get two batches in the order they were sent.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(afterLater[1]).toEqual(['/music/音乐 con espacios/曲 dos.flac']);
    // ```
    assert_eq!(
        after_later.len(),
        2,
        "the later open must arrive as a second batch"
    );
    assert_eq!(
        after_later[1],
        vec![PathBuf::from("/music/音乐 con espacios/曲 dos.flac")],
        "the later open's path must arrive in order"
    );
    // What:     `holder.release_name()` checks the no-op quit step.
    // Why:      The player calls it on every system at quit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // holder.releaseName();
    // ```
    holder.release_name();
}

/// What:
///     `a_non_utf8_path_representation_keeps_its_bytes` reads a C string with bytes that are
///     not valid UTF-8 into a path and compares the path's bytes.
/// Why:
///     macOS file names can hold such bytes,
///     and reading them as text would lose them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('non-UTF-8 path bytes are kept', () => { ... });
/// ```
#[test]
fn a_non_utf8_path_representation_keeps_its_bytes() {
    // What:     `raw` is a path with bytes `\xff` and `\xfe` that no UTF-8 text can hold.
    // Why:      It exercises the byte path of the reader.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const raw = Uint8Array.from([...Buffer.from('/music/'), 0xff, 0xfe, ...Buffer.from('.flac')]);
    // ```
    let raw: Vec<u8> = b"/music/\xff\xfe caf\xc3\xa9.flac".to_vec();
    // What:     `c_path` is the same bytes as a NUL-terminated C string.
    // Why:      `fileSystemRepresentation` hands the path as a C string.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cPath = raw; // C string adds a NUL
    // ```
    let c_path: CString = CString::new(raw.clone()).expect("the test path has no interior NUL");
    // What:     `path` is the reader's result for those bytes.
    // Why:      It must carry the same bytes, including the invalid ones.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = pathFromFileSystemRepresentation(cPath);
    // ```
    let path: PathBuf = path_from_file_system_representation(c_path.as_c_str());
    // What:     `expected` is the owned operating-system string built from the same bytes.
    // Why:      Equality compares the exact path bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const expected = Buffer.from(raw);
    // ```
    let expected: PathBuf = PathBuf::from(OsString::from_vec(raw));
    // What:     `assert_eq!(path, expected, ...)` checks the bytes survived.
    // Why:      A UTF-8 conversion would have replaced the invalid bytes and failed here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(path).toEqual(expected);
    // ```
    assert_eq!(
        path, expected,
        "a non-UTF-8 path representation must keep every byte"
    );
}
