//! The tap: a small DLL that Windows' XAML diagnostics load into Explorer.
//!
//! It mirrors the taskbar's element tree, applies the style sheet it receives over a
//! named pipe, and puts everything back when the other end of that pipe goes away.
#![allow(non_snake_case)]
#![allow(linker_messages)] // COM entry points are looked up by name, so exporting them is fine.

#[allow(non_snake_case, non_camel_case_types, non_upper_case_globals, dead_code, unused, clippy::all)]
mod bindings;
mod engine;
mod extras;
mod paint;
mod gaps;
mod picker;
mod scene;
mod search;
mod server;
mod ui;

use bindings::*;
use std::ffi::c_void;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{Mutex, Once};
use windows_core::{BSTR, GUID, HRESULT, IUnknown, Interface, Ref, implement};

/// Must match `TAP_CLSID` in the host.
const TAP_CLSID: GUID = GUID::from_u128(0x8f3b1c52_6d0e_4b7a_9a41_c415e1c4150e);

const S_OK: HRESULT = HRESULT(0);
const E_POINTER: HRESULT = HRESULT(0x8000_4003_u32 as i32);
const E_FAIL: HRESULT = HRESULT(0x8000_4005_u32 as i32);

/// Moves a COM pointer between threads. XAML diagnostics objects are free-threaded.
struct Shared<T>(T);
unsafe impl<T> Send for Shared<T> {}
unsafe impl<T> Sync for Shared<T> {}
impl<T> Shared<T> {
    fn get(self) -> T {
        self.0
    }
}

/// A panic must never unwind into Explorer's own code.
fn guard<T>(fallback: T, f: impl FnOnce() -> T) -> T {
    catch_unwind(AssertUnwindSafe(f)).unwrap_or(fallback)
}

#[implement(IClassFactory)]
struct Factory;

impl IClassFactory_Impl for Factory_Impl {
    fn CreateInstance(&self, outer: Ref<IUnknown>, iid: *const GUID, out: *mut *mut c_void) -> windows_core::Result<()> {
        if outer.is_some() {
            return Err(E_FAIL.into());
        }
        let site: IUnknown = Site(Mutex::new(Shared(None))).into();
        unsafe { site.query(iid, out).ok() }
    }

    fn LockServer(&self, _: windows_core::BOOL) -> HRESULT {
        S_OK
    }
}

#[implement(IObjectWithSite)]
struct Site(Mutex<Shared<Option<IUnknown>>>);

impl IObjectWithSite_Impl for Site_Impl {
    fn SetSite(&self, site: Ref<IUnknown>) -> HRESULT {
        guard(E_FAIL, || {
            let site = site.as_ref().cloned();
            self.0.lock().unwrap().0 = site.clone();
            if let Some(site) = site { start(site) } else { S_OK }
        })
    }

    fn GetSite(&self, iid: *const GUID, out: *mut *mut c_void) -> windows_core::Result<()> {
        match &self.0.lock().unwrap().0 {
            Some(s) => unsafe { s.query(iid, out).ok() },
            None => Err(E_FAIL.into()),
        }
    }
}

fn start(site: IUnknown) -> HRESULT {
    static ONCE: Once = Once::new();
    let (Ok(diag), Ok(service)) = (site.cast::<IXamlDiagnostics>(), site.cast::<IVisualTreeService3>()) else {
        return E_FAIL;
    };
    ONCE.call_once(|| {
        ui::pin_module();
        let mut init = BSTR::new();
        if let Ok(data) = unsafe { diag.GetInitializationData() } {
            init = data;
        }
        let name = String::from_utf16_lossy(&init);
        let send = Shared((diag, service));
        // Advising from the thread that called SetSite deadlocks, because the initial tree
        // is delivered on that same thread.
        _ = std::thread::Builder::new().name("chisel".into()).spawn(move || {
            let (diag, service) = send.get();
            _ = catch_unwind(AssertUnwindSafe(|| {
                unsafe { _ = CoInitializeEx(std::ptr::null_mut(), 0) };
                let watcher: IVisualTreeServiceCallback2 = engine::Watcher::new(diag, service.clone()).into();
                let hr = unsafe { service.AdviseVisualTreeChange(&watcher) };
                server::run(&name, hr);
            }));
        });
    });
    S_OK
}

#[unsafe(no_mangle)]
extern "system" fn DllGetClassObject(clsid: *const GUID, iid: *const GUID, out: *mut *mut c_void) -> HRESULT {
    if clsid.is_null() || iid.is_null() || out.is_null() {
        return E_POINTER;
    }
    unsafe {
        *out = std::ptr::null_mut();
        if *clsid != TAP_CLSID {
            return HRESULT(0x8004_0111_u32 as i32); // CLASS_E_CLASSNOTAVAILABLE
        }
        let factory: IUnknown = Factory.into();
        factory.query(iid, out)
    }
}

/// The module stays loaded: Explorer may still hold objects and callbacks that live in it.
#[unsafe(no_mangle)]
extern "system" fn DllCanUnloadNow() -> HRESULT {
    HRESULT(1)
}
