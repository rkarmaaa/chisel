//! The monitors, by a name that stays the same when Windows numbers them anew.

use crate::bindings::*;
use windows_core::{BOOL, PCWSTR};

#[derive(Debug, Clone, PartialEq)]
pub struct Monitor {
    /// What Windows calls the device, with the socket it is in.
    pub id: String,
    /// Left, top, right, bottom.
    pub at: [i32; 4],
    /// The same without the taskbar.
    pub work: [i32; 4],
    pub primary: bool,
}

/// All of them, the main one first.
pub fn all() -> Vec<Monitor> {
    unsafe extern "system" fn each(monitor: HMONITOR, _: HDC, _: *mut RECT, list: LPARAM) -> BOOL {
        let list = unsafe { &mut *(list as *mut Vec<Monitor>) };
        list.extend(of(monitor as isize));
        true.into()
    }
    let mut list: Vec<Monitor> = vec![];
    unsafe { _ = EnumDisplayMonitors(std::ptr::null_mut(), std::ptr::null(), Some(each), &raw mut list as isize) };
    list.sort_by_key(|m| (!m.primary, m.at[0], m.at[1]));
    list
}

/// The one with this handle of Windows'.
pub fn of(handle: isize) -> Option<Monitor> {
    const INTERFACE_NAME: u32 = 1;
    const PRIMARY: u32 = 1;
    let sides = |r: RECT| [r.left, r.top, r.right, r.bottom];
    unsafe {
        let mut info = MONITORINFOEXW { base: MONITORINFO { cbSize: size_of::<MONITORINFOEXW>() as u32, ..Default::default() }, ..Default::default() };
        GetMonitorInfoW(handle as HMONITOR, (&raw mut info).cast()).as_bool().then_some(())?;
        let mut device = DISPLAY_DEVICEW { cb: size_of::<DISPLAY_DEVICEW>() as u32, ..Default::default() };
        let found = EnumDisplayDevicesW(PCWSTR(info.szDevice.as_ptr()), 0, &mut device, INTERFACE_NAME).as_bool();
        // Screens from far away may have no name of their own.
        let id = if found && device.DeviceID[0] != 0 { text(&device.DeviceID) } else { text(&info.szDevice) };
        Some(Monitor { id, at: sides(info.base.rcMonitor), work: sides(info.base.rcWork), primary: info.base.dwFlags & PRIMARY != 0 })
    }
}

fn text(s: &[u16]) -> String {
    String::from_utf16_lossy(&s[..s.iter().position(|c| *c == 0).unwrap_or(s.len())])
}

#[cfg(test)]
mod tests {
    #[test]
    fn monitors_have_a_name_and_a_size() {
        // A computer without a screen, such as the one that makes the releases, has none.
        for m in super::all() {
            assert!(!m.id.is_empty() && m.at[2] > m.at[0] && m.at[3] > m.at[1], "{m:?}");
        }
    }
}
