//! The glass over the screen on which windows are shown on the move: pictures of them that stay alive, which the graphics
//! card bends and stretches. Shared by the genie effect and by the change between a window and the whole screen.

use crate::bindings::*;
use std::ffi::c_void;
use windows_core::{BOOL, HRESULT, Interface, PCSTR, PCWSTR, w};

/// The left and right end of a slice, at its upper and its lower edge.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Edge {
    pub left: f32,
    pub right: f32,
    pub y: f32,
}

/// The matrix that takes a picture of `width` by `height` between two edges, as if seen in perspective. By rows.
pub fn between_edges(width: f32, height: f32, up: Edge, down: Edge) -> [[f32; 4]; 4] {
    let (above, below) = ((up.right - up.left).max(0.1), (down.right - down.left).max(0.1));
    // How much farther away the lower edge is.
    let far = above / below;
    [
        [above / width, 0.0, 0.0, 0.0],
        [(down.left * far - up.left) / height, (down.y * far - up.y) / height, 0.0, (far - 1.0) / height],
        [0.0, 0.0, 1.0, 0.0],
        [up.left, up.y, 0.0, 1.0],
    ]
}

pub type SharedVisual = unsafe extern "system" fn(HWND, HWND, u32, *const DWM_THUMBNAIL_PROPERTIES, *mut c_void, *mut *mut c_void, *mut HTHUMBNAIL) -> HRESULT;
pub type SourceSize = unsafe extern "system" fn(HWND, BOOL, *mut SIZE) -> HRESULT;

type Function = unsafe extern "system" fn() -> isize;

/// Two functions that Windows uses for its own previews, and has only by number.
pub fn functions() -> Option<(SharedVisual, SourceSize)> {
    const SHARED_VISUAL: usize = 147;
    const SOURCE_SIZE: usize = 162;
    const LOAD_LIBRARY_SEARCH_SYSTEM32: u32 = 0x800;
    unsafe {
        let dwm = LoadLibraryExW(w!("dwmapi.dll"), std::ptr::null_mut(), LOAD_LIBRARY_SEARCH_SYSTEM32);
        let find = |number: usize| GetProcAddress(dwm, PCSTR(number as _));
        let make = std::mem::transmute::<Function, SharedVisual>(find(SHARED_VISUAL)?);
        Some((make, std::mem::transmute::<Function, SourceSize>(find(SOURCE_SIZE)?)))
    }
}

/// The glass over the screen, hidden until a window is minimized, with what is on it.
pub struct Glass {
    pub window: HWND,
    pub device: IDCompositionDesktopDevice,
    pub root: IDCompositionVisual2,
    /// Its picture stays until this goes.
    _target: IDCompositionTarget,
    pub slices: Vec<Slice>,
}

pub struct Slice {
    picture: HTHUMBNAIL,
    pub visual: IDCompositionVisual2,
    pub matrix: IDCompositionMatrixTransform3D,
}

impl Drop for Slice {
    fn drop(&mut self) {
        unsafe { _ = DwmUnregisterThumbnail(self.picture) };
    }
}

impl Drop for Glass {
    fn drop(&mut self) {
        self.slices.clear();
        unsafe { _ = DestroyWindow(self.window) };
    }
}

impl Glass {
    pub fn new() -> Option<Self> {
        unsafe {
            let none: HWND = std::ptr::null_mut();
            // No surface of its own, nothing to click, never in front of the person.
            let style = WS_EX_NOREDIRECTIONBITMAP | WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TOPMOST;
            let mut device = none.cast();
            DCompositionCreateDevice2(none.cast(), &IDCompositionDesktopDevice::IID, &mut device).ok().ok()?;
            let device = IDCompositionDesktopDevice::from_raw(device);
            let root = device.CreateVisual().ok()?;
            // Soft edges would let what is behind show between one slice and the next.
            root.SetBorderMode(DCOMPOSITION_BORDER_MODE_HARD).ok().ok()?;
            let window = CreateWindowExW(style as u32, w!("Static"), PCWSTR::null(), WS_POPUP, 0, 0, 0, 0, none, none.cast(), none.cast(), none.cast());
            let target = device.CreateTargetForHwnd(window, true).ok()?;
            target.SetRoot(&root).ok().ok()?;
            _ = device.Commit();
            Some(Self { window, device, root, _target: target, slices: vec![] })
        }
    }

    /// Lies over all monitors, in front of everything.
    pub fn show(&self, desk: &[i32; 4]) {
        unsafe { _ = SetWindowPos(self.window, HWND_TOPMOST, desk[0], desk[1], desk[2], desk[3], (SWP_NOACTIVATE | SWP_SHOWWINDOW) as u32) };
    }

    /// Clears it, however far the effect got.
    pub fn clear(&mut self) {
        unsafe {
            _ = ShowWindow(self.window, SW_HIDE);
            _ = self.root.RemoveAllVisuals();
            self.slices.clear();
            _ = self.device.Commit();
        }
    }

    /// Adds the slice of a window that goes from one row to another.
    pub fn add(&mut self, of: HWND, make: SharedVisual, width: i32, from: i32, to: i32) -> Option<()> {
        self.add_part(of, make, SIZE { cx: width, cy: to - from }, Some(RECT { left: 0, top: from, right: width, bottom: to }))
    }

    /// Adds a part of a window, or all of it however big it gets, which then always fills the same place.
    pub fn add_part(&mut self, of: HWND, make: SharedVisual, size: SIZE, part: Option<RECT>) -> Option<()> {
        const ENABLE_3D: u32 = 0x400_0000;
        let from = if part.is_some() { DWM_TNP_RECTSOURCE } else { 0 };
        let p = DWM_THUMBNAIL_PROPERTIES {
            dwFlags: (DWM_TNP_RECTDESTINATION | from | DWM_TNP_VISIBLE) as u32 | ENABLE_3D,
            rcDestination: RECT { left: 0, top: 0, right: size.cx, bottom: size.cy },
            rcSource: part.unwrap_or_default(),
            fVisible: true.into(),
            ..Default::default()
        };
        unsafe {
            let (mut visual, mut picture) = (std::ptr::null_mut(), std::ptr::null_mut());
            make(self.window, of, 2, &p, self.device.as_raw(), &mut visual, &mut picture).ok().ok()?;
            let visual = IDCompositionVisual2::from_raw(visual);
            let matrix = self.device.CreateMatrixTransform3D().ok()?;
            visual.SetEffect(&matrix).ok().ok()?;
            self.root.AddVisual(&visual, false, None).ok().ok()?;
            self.slices.push(Slice { picture, visual, matrix });
        }
        Some(())
    }
}

pub fn put(matrix: &IDCompositionMatrixTransform3D, m: [[f32; 4]; 4]) {
    // The same sixteen numbers, one after the other.
    unsafe { _ = matrix.SetMatrix((&raw const m).cast()) };
}

/// Whoever has turned off the animations of Windows wants none of this either.
pub fn is_wanted() -> bool {
    const SPI_GETANIMATION: u32 = 0x48;
    let mut wanted = [8u32, 1];
    unsafe { _ = SystemParametersInfoW(SPI_GETANIMATION, 8, wanted.as_mut_ptr().cast(), 0) };
    wanted[1] != 0
}

/// The monitors all together.
pub fn desk() -> [i32; 4] {
    [SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN].map(|n| unsafe { GetSystemMetrics(n) })
}

/// A place counted from their corner.
pub fn shift(desk: &[i32; 4], r: RECT) -> RECT {
    RECT { left: r.left - desk[0], right: r.right - desk[0], top: r.top - desk[1], bottom: r.bottom - desk[1] }
}
