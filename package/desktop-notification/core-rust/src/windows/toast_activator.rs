//! The COM class Windows activates when a toast is clicked.
//!
//! Windows grants the foreground right to the process that serves this class.
//! The class object is registered on a dedicated single-threaded apartment that pumps messages.

use std::ffi::c_void;
use std::sync::Once;
use std::sync::mpsc;
use std::time::Duration;

use windows::Win32::Foundation::CLASS_E_NOAGGREGATION;
use windows::Win32::System::Com::{
    CLSCTX_LOCAL_SERVER,
    COINIT_APARTMENTTHREADED,
    COINIT_DISABLE_OLE1DDE,
    CoInitializeEx,
    CoRegisterClassObject,
    CoRevokeClassObject,
    CoUninitialize,
    IClassFactory,
    IClassFactory_Impl,
    REGCLS_MULTIPLEUSE,
};
use windows::Win32::UI::Notifications::{
    INotificationActivationCallback,
    INotificationActivationCallback_Impl,
    NOTIFICATION_USER_INPUT_DATA,
};
use windows::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW,
    GetMessageW,
    MSG,
    TranslateMessage,
};
use windows::core::{
    BOOL,
    Error,
    GUID,
    IUnknown,
    Interface,
    PCWSTR,
    Ref,
    implement,
};

use crate::WINDOWS_TOAST_ACTIVATOR_CLASS_ID;

/// The class id in the form COM calls take.
const CLASS_GUID: GUID = GUID::from_u128(0x6530226e_3368_47d6_8c3e_a6292772aec8);

/// Whether the class server was already started.
static STARTED: Once = Once::new();

/// The class object COM creates for a toast activation.
#[implement(INotificationActivationCallback)]
struct ToastActivator;

impl INotificationActivationCallback_Impl for ToastActivator_Impl {
    fn Activate(
        &self,
        appusermodelid: &PCWSTR,
        invokedargs: &PCWSTR,
        data: *const NOTIFICATION_USER_INPUT_DATA,
        count: u32,
    ) -> windows::core::Result<()> {
        let id = unsafe { appusermodelid.to_string() }.unwrap_or_default();
        let arguments = unsafe { invokedargs.to_string() }.unwrap_or_default();
        let _ = (data, count);
        tracing::debug!(app_user_model_id = %id, %arguments, "the COM activator heard a toast activation");
        super::posted_toast::activate(&arguments);
        return Ok(());
    }
}

/// Builds one `ToastActivator` for each COM request.
#[implement(IClassFactory)]
struct ToastActivatorClassFactory;

impl IClassFactory_Impl for ToastActivatorClassFactory_Impl {
    fn CreateInstance(
        &self,
        punkouter: Ref<'_, IUnknown>,
        riid: *const GUID,
        ppvobject: *mut *mut c_void,
    ) -> windows::core::Result<()> {
        if !punkouter.is_null() {
            return Err(Error::from(CLASS_E_NOAGGREGATION));
        }
        let activator: INotificationActivationCallback = ToastActivator.into();
        let unknown: IUnknown = activator.into();
        let queried = unsafe { unknown.query(riid, ppvobject) };
        return queried.ok();
    }

    fn LockServer(
        &self,
        _flock: BOOL,
    ) -> windows::core::Result<()> {
        return Ok(());
    }
}

/// Register the class object once and keep its thread pumping messages.
/// Works when the player runs and when COM starts it with `-Embedding` for a leftover toast.
pub fn serve() {
    STARTED.call_once(|| {
        let (ready, started) = mpsc::channel::<Result<(), String>>();
        let spawned = std::thread::Builder::new()
            .name("desktop-notification-toast-activator".to_string())
            .spawn(move || serve_class(ready));
        if let Err(error) = spawned {
            tracing::warn!(%error, "could not start the toast activator thread");
            return;
        }
        match started.recv_timeout(Duration::from_secs(3)) {
            Ok(Ok(())) => tracing::debug!(class_id = WINDOWS_TOAST_ACTIVATOR_CLASS_ID, "the toast activator class is registered"),
            Ok(Err(reason)) => tracing::warn!(%reason, "the toast activator class could not be registered"),
            Err(_) => tracing::warn!("the toast activator thread did not register within three seconds"),
        }
    });
}

/// The COM apartment that owns the class object and dispatches activations.
fn serve_class(ready: mpsc::Sender<Result<(), String>>) {
    let initialized = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) }.ok();
    if let Err(error) = initialized {
        let _ = ready.send(Err(format!("cannot initialize COM for the toast activator: {error}")));
        return;
    }
    let factory: IClassFactory = ToastActivatorClassFactory.into();
    let registered = unsafe {
        CoRegisterClassObject(
            &CLASS_GUID,
            &factory,
            CLSCTX_LOCAL_SERVER,
            REGCLS_MULTIPLEUSE,
        )
    };
    let cookie = match registered {
        Ok(cookie) => cookie,
        Err(error) => {
            let _ = ready.send(Err(format!("cannot register the toast activator class: {error}")));
            unsafe {
                CoUninitialize();
            }
            return;
        }
    };
    let _ = ready.send(Ok(()));
    let mut message = MSG::default();
    loop {
        let received = unsafe { GetMessageW(&mut message, None, 0, 0) };
        if received.0 <= 0 {
            break;
        }
        unsafe {
            let _ = TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }
    unsafe {
        let _ = CoRevokeClassObject(cookie);
        CoUninitialize();
    }
}

#[cfg(test)]
#[path = "toast_activator_tests.rs"]
mod tests;
