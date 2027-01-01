windows_core::link!("user32.dll" "system" fn AppendMenuW(hmenu : HMENU, uflags : UINT, uidnewitem : UINT_PTR, lpnewitem : windows_core::PCWSTR) -> windows_core::BOOL);
windows_core::link!("kernel32.dll" "system" fn AttachConsole(dwprocessid : DWORD) -> windows_core::BOOL);
windows_core::link!("bcrypt.dll" "system" fn BCryptHash(halgorithm : BCRYPT_ALG_HANDLE, pbsecret : PUCHAR, cbsecret : ULONG, pbinput : PUCHAR, cbinput : ULONG, pboutput : PUCHAR, cboutput : ULONG) -> windows_core::NTSTATUS);
windows_core::link!("user32.dll" "system" fn CallNextHookEx(hhk : HHOOK, ncode : i32, wparam : WPARAM, lparam : LPARAM) -> LRESULT);
windows_core::link!("kernel32.dll" "system" fn CloseHandle(hobject : HANDLE) -> windows_core::BOOL);
windows_core::link!("ole32.dll" "system" fn CoCreateInstance(rclsid : *const IID, punkouter : *mut core::ffi::c_void, dwclscontext : DWORD, riid : *const IID, ppv : *mut LPVOID) -> windows_core::HRESULT);
windows_core::link!("ole32.dll" "system" fn CoInitializeEx(pvreserved : LPVOID, dwcoinit : DWORD) -> windows_core::HRESULT);
windows_core::link!("ole32.dll" "system" fn CoTaskMemFree(pv : LPVOID));
windows_core::link!("advapi32.dll" "system" fn ConvertSidToStringSidW(sid : PSID, stringsid : *mut windows_core::PWSTR) -> windows_core::BOOL);
windows_core::link!("gdi32.dll" "system" fn CreateCompatibleDC(hdc : HDC) -> HDC);
windows_core::link!("kernel32.dll" "system" fn CreateEventW(lpeventattributes : LPSECURITY_ATTRIBUTES, bmanualreset : windows_core::BOOL, binitialstate : windows_core::BOOL, lpname : windows_core::PCWSTR) -> HANDLE);
windows_core::link!("user32.dll" "system" fn CreatePopupMenu() -> HMENU);
windows_core::link!("gdi32.dll" "system" fn CreateSolidBrush(color : COLORREF) -> HBRUSH);
windows_core::link!("user32.dll" "system" fn CreateWindowExW(dwexstyle : DWORD, lpclassname : windows_core::PCWSTR, lpwindowname : windows_core::PCWSTR, dwstyle : DWORD, x : i32, y : i32, nwidth : i32, nheight : i32, hwndparent : HWND, hmenu : HMENU, hinstance : HINSTANCE, lpparam : LPVOID) -> HWND);
windows_core::link!("dcomp.dll" "system" fn DCompositionCreateDevice2(renderingdevice : *mut core::ffi::c_void, iid : *const IID, dcompositiondevice : *mut *mut core::ffi::c_void) -> windows_core::HRESULT);
windows_core::link!("user32.dll" "system" fn DefWindowProcW(hwnd : HWND, msg : UINT, wparam : WPARAM, lparam : LPARAM) -> LRESULT);
windows_core::link!("gdi32.dll" "system" fn DeleteDC(hdc : HDC) -> windows_core::BOOL);
windows_core::link!("gdi32.dll" "system" fn DeleteObject(ho : HGDIOBJ) -> windows_core::BOOL);
windows_core::link!("user32.dll" "system" fn DestroyIcon(hicon : HICON) -> windows_core::BOOL);
windows_core::link!("user32.dll" "system" fn DestroyMenu(hmenu : HMENU) -> windows_core::BOOL);
windows_core::link!("user32.dll" "system" fn DestroyWindow(hwnd : HWND) -> windows_core::BOOL);
windows_core::link!("user32.dll" "system" fn DispatchMessageW(lpmsg : *const MSG) -> LRESULT);
windows_core::link!("dwmapi.dll" "system" fn DwmFlush() -> windows_core::HRESULT);
windows_core::link!("dwmapi.dll" "system" fn DwmGetWindowAttribute(hwnd : HWND, dwattribute : DWORD, pvattribute : PVOID, cbattribute : DWORD) -> windows_core::HRESULT);
windows_core::link!("dwmapi.dll" "system" fn DwmSetWindowAttribute(hwnd : HWND, dwattribute : DWORD, pvattribute : LPCVOID, cbattribute : DWORD) -> windows_core::HRESULT);
windows_core::link!("dwmapi.dll" "system" fn DwmUnregisterThumbnail(hthumbnailid : HTHUMBNAIL) -> windows_core::HRESULT);
windows_core::link!("user32.dll" "system" fn EnumWindows(lpenumfunc : WNDENUMPROC, lparam : LPARAM) -> windows_core::BOOL);
windows_core::link!("user32.dll" "system" fn FindWindowExW(hwndparent : HWND, hwndchildafter : HWND, lpszclass : windows_core::PCWSTR, lpszwindow : windows_core::PCWSTR) -> HWND);
windows_core::link!("user32.dll" "system" fn FindWindowW(lpclassname : windows_core::PCWSTR, lpwindowname : windows_core::PCWSTR) -> HWND);
windows_core::link!("kernel32.dll" "system" fn FreeConsole() -> windows_core::BOOL);
windows_core::link!("user32.dll" "system" fn GetAncestor(hwnd : HWND, gaflags : UINT) -> HWND);
windows_core::link!("user32.dll" "system" fn GetClassNameW(hwnd : HWND, lpclassname : windows_core::PWSTR, nmaxcount : i32) -> i32);
windows_core::link!("user32.dll" "system" fn GetClientRect(hwnd : HWND, lprect : LPRECT) -> windows_core::BOOL);
windows_core::link!("kernel32.dll" "system" fn GetCurrentThread() -> HANDLE);
windows_core::link!("kernel32.dll" "system" fn GetCurrentThreadId() -> DWORD);
windows_core::link!("user32.dll" "system" fn GetCursorPos(lppoint : LPPOINT) -> windows_core::BOOL);
windows_core::link!("gdi32.dll" "system" fn GetDIBits(hdc : HDC, hbm : HBITMAP, start : UINT, clines : UINT, lpvbits : LPVOID, lpbmi : LPBITMAPINFO, usage : UINT) -> i32);
windows_core::link!("user32.dll" "system" fn GetDoubleClickTime() -> UINT);
windows_core::link!("user32.dll" "system" fn GetDpiForSystem() -> UINT);
windows_core::link!("user32.dll" "system" fn GetDpiForWindow(hwnd : HWND) -> UINT);
windows_core::link!("version.dll" "system" fn GetFileVersionInfoSizeW(lptstrfilename : windows_core::PCWSTR, lpdwhandle : LPDWORD) -> DWORD);
windows_core::link!("version.dll" "system" fn GetFileVersionInfoW(lptstrfilename : windows_core::PCWSTR, dwhandle : DWORD, dwlen : DWORD, lpdata : LPVOID) -> windows_core::BOOL);
windows_core::link!("user32.dll" "system" fn GetForegroundWindow() -> HWND);
windows_core::link!("user32.dll" "system" fn GetGUIThreadInfo(idthread : DWORD, pgui : PGUITHREADINFO) -> windows_core::BOOL);
windows_core::link!("user32.dll" "system" fn GetIconInfo(hicon : HICON, piconinfo : PICONINFO) -> windows_core::BOOL);
windows_core::link!("user32.dll" "system" fn GetMessageW(lpmsg : LPMSG, hwnd : HWND, wmsgfiltermin : UINT, wmsgfiltermax : UINT) -> windows_core::BOOL);
windows_core::link!("kernel32.dll" "system" fn GetModuleHandleW(lpmodulename : windows_core::PCWSTR) -> HMODULE);
windows_core::link!("user32.dll" "system" fn GetMonitorInfoW(hmonitor : HMONITOR, lpmi : LPMONITORINFO) -> windows_core::BOOL);
windows_core::link!("gdi32.dll" "system" fn GetObjectW(h : HANDLE, c : i32, pv : LPVOID) -> i32);
windows_core::link!("kernel32.dll" "system" fn GetProcAddress(hmodule : HMODULE, lpprocname : windows_core::PCSTR) -> FARPROC);
windows_core::link!("user32.dll" "system" fn GetShellWindow() -> HWND);
windows_core::link!("user32.dll" "system" fn GetSystemMetrics(nindex : i32) -> i32);
windows_core::link!("user32.dll" "system" fn GetSystemMetricsForDpi(nindex : i32, dpi : UINT) -> i32);
windows_core::link!("kernel32.dll" "system" fn GetTickCount() -> DWORD);
windows_core::link!("advapi32.dll" "system" fn GetTokenInformation(tokenhandle : HANDLE, tokeninformationclass : TOKEN_INFORMATION_CLASS, tokeninformation : LPVOID, tokeninformationlength : DWORD, returnlength : PDWORD) -> windows_core::BOOL);
windows_core::link!("user32.dll" "system" fn GetWindow(hwnd : HWND, ucmd : UINT) -> HWND);
#[cfg(target_arch = "x86")]
windows_core::link!("user32.dll" "system" "GetWindowLongW" fn GetWindowLongPtrW(hwnd : HWND, nindex : i32) -> LONG);
#[cfg(any(
    target_arch = "aarch64",
    target_arch = "arm64ec",
    target_arch = "x86_64"
))]
windows_core::link!("user32.dll" "system" fn GetWindowLongPtrW(hwnd : HWND, nindex : i32) -> LONG_PTR);
windows_core::link!("user32.dll" "system" fn GetWindowPlacement(hwnd : HWND, lpwndpl : *mut WINDOWPLACEMENT) -> windows_core::BOOL);
windows_core::link!("user32.dll" "system" fn GetWindowRect(hwnd : HWND, lprect : LPRECT) -> windows_core::BOOL);
windows_core::link!("user32.dll" "system" fn GetWindowTextW(hwnd : HWND, lpstring : windows_core::PWSTR, nmaxcount : i32) -> i32);
windows_core::link!("user32.dll" "system" fn GetWindowThreadProcessId(hwnd : HWND, lpdwprocessid : LPDWORD) -> DWORD);
windows_core::link!("user32.dll" "system" fn IsIconic(hwnd : HWND) -> windows_core::BOOL);
windows_core::link!("user32.dll" "system" fn IsWindow(hwnd : HWND) -> windows_core::BOOL);
windows_core::link!("user32.dll" "system" fn IsWindowVisible(hwnd : HWND) -> windows_core::BOOL);
windows_core::link!("user32.dll" "system" fn IsZoomed(hwnd : HWND) -> windows_core::BOOL);
windows_core::link!("user32.dll" "system" fn KillTimer(hwnd : HWND, uidevent : UINT_PTR) -> windows_core::BOOL);
windows_core::link!("user32.dll" "system" fn LoadCursorW(hinstance : HINSTANCE, lpcursorname : windows_core::PCWSTR) -> HCURSOR);
windows_core::link!("user32.dll" "system" fn LoadIconW(hinstance : HINSTANCE, lpiconname : windows_core::PCWSTR) -> HICON);
windows_core::link!("kernel32.dll" "system" fn LoadLibraryExW(lplibfilename : windows_core::PCWSTR, hfile : HANDLE, dwflags : DWORD) -> HMODULE);
windows_core::link!("kernel32.dll" "system" fn LocalFree(hmem : HLOCAL) -> HLOCAL);
windows_core::link!("user32.dll" "system" fn MessageBoxW(hwnd : HWND, lptext : windows_core::PCWSTR, lpcaption : windows_core::PCWSTR, utype : UINT) -> i32);
windows_core::link!("user32.dll" "system" fn MonitorFromRect(lprc : LPCRECT, dwflags : DWORD) -> HMONITOR);
windows_core::link!("user32.dll" "system" fn MonitorFromWindow(hwnd : HWND, dwflags : DWORD) -> HMONITOR);
windows_core::link!("kernel32.dll" "system" fn OpenProcess(dwdesiredaccess : DWORD, binherithandle : windows_core::BOOL, dwprocessid : DWORD) -> HANDLE);
windows_core::link!("advapi32.dll" "system" fn OpenProcessToken(processhandle : HANDLE, desiredaccess : DWORD, tokenhandle : PHANDLE) -> windows_core::BOOL);
windows_core::link!("user32.dll" "system" fn PeekMessageW(lpmsg : LPMSG, hwnd : HWND, wmsgfiltermin : UINT, wmsgfiltermax : UINT, wremovemsg : UINT) -> windows_core::BOOL);
windows_core::link!("user32.dll" "system" fn PostMessageW(hwnd : HWND, msg : UINT, wparam : WPARAM, lparam : LPARAM) -> windows_core::BOOL);
windows_core::link!("user32.dll" "system" fn PostQuitMessage(nexitcode : i32));
windows_core::link!("user32.dll" "system" fn PostThreadMessageW(idthread : DWORD, msg : UINT, wparam : WPARAM, lparam : LPARAM) -> windows_core::BOOL);
windows_core::link!("user32.dll" "system" fn PrivateExtractIconsW(szfilename : windows_core::PCWSTR, niconindex : i32, cxicon : i32, cyicon : i32, phicon : *mut HICON, piconid : *mut UINT, nicons : UINT, flags : UINT) -> UINT);
windows_core::link!("kernel32.dll" "system" fn ProcessIdToSessionId(dwprocessid : DWORD, psessionid : *mut DWORD) -> windows_core::BOOL);
windows_core::link!("kernel32.dll" "system" fn QueryFullProcessImageNameW(hprocess : HANDLE, dwflags : DWORD, lpexename : windows_core::PWSTR, lpdwsize : PDWORD) -> windows_core::BOOL);
windows_core::link!("advapi32.dll" "system" fn RegCloseKey(hkey : HKEY) -> LSTATUS);
windows_core::link!("advapi32.dll" "system" fn RegDeleteKeyValueW(hkey : HKEY, lpsubkey : windows_core::PCWSTR, lpvaluename : windows_core::PCWSTR) -> LSTATUS);
windows_core::link!("advapi32.dll" "system" fn RegEnumKeyExW(hkey : HKEY, dwindex : DWORD, lpname : windows_core::PWSTR, lpcchname : LPDWORD, lpreserved : LPDWORD, lpclass : windows_core::PWSTR, lpcchclass : LPDWORD, lpftlastwritetime : PFILETIME) -> LSTATUS);
windows_core::link!("advapi32.dll" "system" fn RegGetValueW(hkey : HKEY, lpsubkey : windows_core::PCWSTR, lpvalue : windows_core::PCWSTR, dwflags : DWORD, pdwtype : LPDWORD, pvdata : PVOID, pcbdata : LPDWORD) -> LSTATUS);
windows_core::link!("advapi32.dll" "system" fn RegOpenKeyExW(hkey : HKEY, lpsubkey : windows_core::PCWSTR, uloptions : DWORD, samdesired : REGSAM, phkresult : PHKEY) -> LSTATUS);
windows_core::link!("advapi32.dll" "system" fn RegSetKeyValueW(hkey : HKEY, lpsubkey : windows_core::PCWSTR, lpvaluename : windows_core::PCWSTR, dwtype : DWORD, lpdata : LPCVOID, cbdata : DWORD) -> LSTATUS);
windows_core::link!("user32.dll" "system" fn RegisterClassW(lpwndclass : *const WNDCLASSW) -> ATOM);
windows_core::link!("user32.dll" "system" fn RegisterWindowMessageW(lpstring : windows_core::PCWSTR) -> UINT);
windows_core::link!("shell32.dll" "system" fn SHChangeNotifyDeregister(ulid : ULONG) -> windows_core::BOOL);
windows_core::link!("shell32.dll" "system" fn SHChangeNotifyRegister(hwnd : HWND, fsources : i32, fevents : LONG, wmsg : UINT, centries : i32, pshcne : *const SHChangeNotifyEntry) -> ULONG);
windows_core::link!("shell32.dll" "system" fn SHCreateItemFromParsingName(pszpath : windows_core::PCWSTR, pbc : *mut core::ffi::c_void, riid : *const IID, ppv : *mut *mut core::ffi::c_void) -> windows_core::HRESULT);
windows_core::link!("shell32.dll" "system" fn SHEmptyRecycleBinW(hwnd : HWND, pszrootpath : windows_core::PCWSTR, dwflags : DWORD) -> windows_core::HRESULT);
windows_core::link!("shell32.dll" "system" fn SHParseDisplayName(pszname : windows_core::PCWSTR, pbc : *mut core::ffi::c_void, ppidl : *mut LPITEMIDLIST, sfgaoin : SFGAOF, psfgaoout : *mut SFGAOF) -> windows_core::HRESULT);
windows_core::link!("shell32.dll" "system" fn SHQueryRecycleBinW(pszrootpath : windows_core::PCWSTR, pshqueryrbinfo : LPSHQUERYRBINFO) -> windows_core::HRESULT);
windows_core::link!("user32.dll" "system" fn SendMessageTimeoutW(hwnd : HWND, msg : UINT, wparam : WPARAM, lparam : LPARAM, fuflags : UINT, utimeout : UINT, lpdwresult : PDWORD_PTR) -> LRESULT);
windows_core::link!("user32.dll" "system" fn SetCoalescableTimer(hwnd : HWND, nidevent : UINT_PTR, uelapse : UINT, lptimerfunc : TIMERPROC, utolerancedelay : ULONG) -> UINT_PTR);
windows_core::link!("kernel32.dll" "system" fn SetEvent(hevent : HANDLE) -> windows_core::BOOL);
windows_core::link!("user32.dll" "system" fn SetForegroundWindow(hwnd : HWND) -> windows_core::BOOL);
windows_core::link!("user32.dll" "system" fn SetProcessDpiAwarenessContext(value : DPI_AWARENESS_CONTEXT) -> windows_core::BOOL);
windows_core::link!("kernel32.dll" "system" fn SetThreadPriority(hthread : HANDLE, npriority : i32) -> windows_core::BOOL);
windows_core::link!("user32.dll" "system" fn SetTimer(hwnd : HWND, nidevent : UINT_PTR, uelapse : UINT, lptimerfunc : TIMERPROC) -> UINT_PTR);
windows_core::link!("user32.dll" "system" fn SetWinEventHook(eventmin : DWORD, eventmax : DWORD, hmodwineventproc : HMODULE, pfnwineventproc : WINEVENTPROC, idprocess : DWORD, idthread : DWORD, dwflags : DWORD) -> HWINEVENTHOOK);
windows_core::link!("user32.dll" "system" fn SetWindowPos(hwnd : HWND, hwndinsertafter : HWND, x : i32, y : i32, cx : i32, cy : i32, uflags : UINT) -> windows_core::BOOL);
windows_core::link!("user32.dll" "system" fn SetWindowsHookExW(idhook : i32, lpfn : HOOKPROC, hmod : HINSTANCE, dwthreadid : DWORD) -> HHOOK);
windows_core::link!("shell32.dll" "system" fn ShellExecuteW(hwnd : HWND, lpoperation : windows_core::PCWSTR, lpfile : windows_core::PCWSTR, lpparameters : windows_core::PCWSTR, lpdirectory : windows_core::PCWSTR, nshowcmd : INT) -> HINSTANCE);
windows_core::link!("shell32.dll" "system" fn Shell_NotifyIconW(dwmessage : DWORD, lpdata : PNOTIFYICONDATAW) -> windows_core::BOOL);
windows_core::link!("user32.dll" "system" fn ShowWindow(hwnd : HWND, ncmdshow : i32) -> windows_core::BOOL);
windows_core::link!("user32.dll" "system" fn SystemParametersInfoW(uiaction : UINT, uiparam : UINT, pvparam : PVOID, fwinini : UINT) -> windows_core::BOOL);
windows_core::link!("user32.dll" "system" fn TrackPopupMenu(hmenu : HMENU, uflags : UINT, x : i32, y : i32, nreserved : i32, hwnd : HWND, prcrect : *const RECT) -> windows_core::BOOL);
windows_core::link!("user32.dll" "system" fn TranslateMessage(lpmsg : *const MSG) -> windows_core::BOOL);
windows_core::link!("user32.dll" "system" fn UnhookWinEvent(hwineventhook : HWINEVENTHOOK) -> windows_core::BOOL);
windows_core::link!("user32.dll" "system" fn UnhookWindowsHookEx(hhk : HHOOK) -> windows_core::BOOL);
windows_core::link!("version.dll" "system" fn VerQueryValueW(pblock : LPCVOID, lpsubblock : windows_core::PCWSTR, lplpbuffer : *mut LPVOID, pulen : PUINT) -> windows_core::BOOL);
windows_core::link!("kernel32.dll" "system" fn WaitForSingleObject(hhandle : HANDLE, dwmilliseconds : DWORD) -> DWORD);
windows_core::link!("winhttp.dll" "system" fn WinHttpCloseHandle(hinternet : HINTERNET) -> windows_core::BOOL);
windows_core::link!("winhttp.dll" "system" fn WinHttpConnect(hsession : HINTERNET, pswzservername : windows_core::PCWSTR, nserverport : INTERNET_PORT, dwreserved : DWORD) -> HINTERNET);
windows_core::link!("winhttp.dll" "system" fn WinHttpOpen(pszagentw : windows_core::PCWSTR, dwaccesstype : DWORD, pszproxyw : windows_core::PCWSTR, pszproxybypassw : windows_core::PCWSTR, dwflags : DWORD) -> HINTERNET);
windows_core::link!("winhttp.dll" "system" fn WinHttpOpenRequest(hconnect : HINTERNET, pwszverb : windows_core::PCWSTR, pwszobjectname : windows_core::PCWSTR, pwszversion : windows_core::PCWSTR, pwszreferrer : windows_core::PCWSTR, ppwszaccepttypes : *mut windows_core::PCWSTR, dwflags : DWORD) -> HINTERNET);
windows_core::link!("winhttp.dll" "system" fn WinHttpQueryHeaders(hrequest : HINTERNET, dwinfolevel : DWORD, pwszname : windows_core::PCWSTR, lpbuffer : LPVOID, lpdwbufferlength : LPDWORD, lpdwindex : LPDWORD) -> windows_core::BOOL);
windows_core::link!("winhttp.dll" "system" fn WinHttpReadData(hrequest : HINTERNET, lpbuffer : LPVOID, dwnumberofbytestoread : DWORD, lpdwnumberofbytesread : LPDWORD) -> windows_core::BOOL);
windows_core::link!("winhttp.dll" "system" fn WinHttpReceiveResponse(hrequest : HINTERNET, lpreserved : LPVOID) -> windows_core::BOOL);
windows_core::link!("winhttp.dll" "system" fn WinHttpSendRequest(hrequest : HINTERNET, lpszheaders : windows_core::PCWSTR, dwheaderslength : DWORD, lpoptional : LPVOID, dwoptionallength : DWORD, dwtotallength : DWORD, dwcontext : DWORD_PTR) -> windows_core::BOOL);
windows_core::link!("winhttp.dll" "system" fn WinHttpSetTimeouts(hinternet : HINTERNET, nresolvetimeout : i32, nconnecttimeout : i32, nsendtimeout : i32, nreceivetimeout : i32) -> windows_core::BOOL);
windows_core::link!("user32.dll" "system" fn WindowFromPoint(point : POINT) -> HWND);
pub type ATOM = u16;
pub type BCRYPT_ALG_HANDLE = *mut core::ffi::c_void;
pub const BCRYPT_SHA256_ALG_HANDLE: BCRYPT_ALG_HANDLE = 65 as _;
pub const BHID_EnumItems: windows_core::GUID =
    windows_core::GUID::from_u128(0x94f60519_2850_4924_aa5a_d15e84868039);
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BITMAP {
    pub bmType: LONG,
    pub bmWidth: LONG,
    pub bmHeight: LONG,
    pub bmWidthBytes: LONG,
    pub bmPlanes: WORD,
    pub bmBitsPixel: WORD,
    pub bmBits: LPVOID,
}
impl Default for BITMAP {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BITMAPINFO {
    pub bmiHeader: BITMAPINFOHEADER,
    pub bmiColors: [RGBQUAD; 1],
}
impl Default for BITMAPINFO {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct BITMAPINFOHEADER {
    pub biSize: DWORD,
    pub biWidth: LONG,
    pub biHeight: LONG,
    pub biPlanes: WORD,
    pub biBitCount: WORD,
    pub biCompression: DWORD,
    pub biSizeImage: DWORD,
    pub biXPelsPerMeter: LONG,
    pub biYPelsPerMeter: LONG,
    pub biClrUsed: DWORD,
    pub biClrImportant: DWORD,
}
pub type BYTE = u8;
pub type COLORREF = u32;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct D2D_RECT_F {
    pub left: FLOAT,
    pub top: FLOAT,
    pub right: FLOAT,
    pub bottom: FLOAT,
}
pub type DCOMPOSITION_BACKFACE_VISIBILITY = i32;
pub type DCOMPOSITION_BITMAP_INTERPOLATION_MODE = i32;
pub type DCOMPOSITION_BORDER_MODE = i32;
pub const DCOMPOSITION_BORDER_MODE_HARD: DCOMPOSITION_BORDER_MODE = 1;
pub type DCOMPOSITION_COMPOSITE_MODE = i32;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DCOMPOSITION_FRAME_STATISTICS {
    pub lastFrameTime: LARGE_INTEGER,
    pub currentCompositionRate: DXGI_RATIONAL,
    pub currentTime: LARGE_INTEGER,
    pub timeFrequency: LARGE_INTEGER,
    pub nextEstimatedFrameTime: LARGE_INTEGER,
}
impl Default for DCOMPOSITION_FRAME_STATISTICS {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
pub type DCOMPOSITION_OPACITY_MODE = i32;
pub type DPI_AWARENESS_CONTEXT = *mut DPI_AWARENESS_CONTEXT__;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct DPI_AWARENESS_CONTEXT__ {
    pub unused: i32,
}
pub const DWMWA_CLOAKED: DWMWINDOWATTRIBUTE = 14;
pub const DWMWA_EXTENDED_FRAME_BOUNDS: DWMWINDOWATTRIBUTE = 9;
pub const DWMWA_TRANSITIONS_FORCEDISABLED: DWMWINDOWATTRIBUTE = 3;
pub const DWMWA_USE_IMMERSIVE_DARK_MODE: DWMWINDOWATTRIBUTE = 20;
pub type DWMWINDOWATTRIBUTE = i32;
#[repr(C, packed(1))]
#[derive(Clone, Copy, Default)]
pub struct DWM_THUMBNAIL_PROPERTIES {
    pub dwFlags: DWORD,
    pub rcDestination: RECT,
    pub rcSource: RECT,
    pub opacity: BYTE,
    pub fVisible: windows_core::BOOL,
    pub fSourceClientAreaOnly: windows_core::BOOL,
}
pub const DWM_TNP_OPACITY: i32 = 4;
pub const DWM_TNP_RECTDESTINATION: i32 = 1;
pub const DWM_TNP_RECTSOURCE: i32 = 2;
pub const DWM_TNP_VISIBLE: i32 = 8;
pub type DWORD = u32;
pub type DWORD_PTR = usize;
pub type DXGI_ALPHA_MODE = i32;
pub type DXGI_FORMAT = i32;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct DXGI_RATIONAL {
    pub Numerator: UINT,
    pub Denominator: UINT,
}
#[cfg(target_arch = "x86")]
pub type FARPROC = Option<unsafe extern "system" fn() -> i32>;
#[cfg(any(
    target_arch = "aarch64",
    target_arch = "arm64ec",
    target_arch = "x86_64"
))]
pub type FARPROC = Option<unsafe extern "system" fn() -> INT_PTR>;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct FILETIME {
    pub dwLowDateTime: DWORD,
    pub dwHighDateTime: DWORD,
}
pub type FLOAT = f32;
pub const GA_ROOT: i32 = 2;
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct GUITHREADINFO {
    pub cbSize: DWORD,
    pub flags: DWORD,
    pub hwndActive: HWND,
    pub hwndFocus: HWND,
    pub hwndCapture: HWND,
    pub hwndMenuOwner: HWND,
    pub hwndMoveSize: HWND,
    pub hwndCaret: HWND,
    pub rcCaret: RECT,
}
impl Default for GUITHREADINFO {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
pub const GWL_STYLE: i32 = -16;
pub const GW_OWNER: i32 = 4;
pub type HANDLE = *mut core::ffi::c_void;
pub type HBITMAP = *mut HBITMAP__;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct HBITMAP__ {
    pub unused: i32,
}
pub type HBRUSH = *mut HBRUSH__;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct HBRUSH__ {
    pub unused: i32,
}
pub type HCURSOR = *mut HICON__;
pub type HDC = *mut HDC__;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct HDC__ {
    pub unused: i32,
}
pub type HGDIOBJ = *mut core::ffi::c_void;
pub type HHOOK = *mut HHOOK__;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct HHOOK__ {
    pub unused: i32,
}
pub type HICON = *mut HICON__;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct HICON__ {
    pub unused: i32,
}
pub type HINSTANCE = *mut HINSTANCE__;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct HINSTANCE__ {
    pub unused: i32,
}
pub type HINTERNET = *mut core::ffi::c_void;
pub type HKEY = *mut HKEY__;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct HKEY__ {
    pub unused: i32,
}
pub type HLOCAL = *mut core::ffi::c_void;
pub type HMENU = *mut HMENU__;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct HMENU__ {
    pub unused: i32,
}
pub type HMODULE = *mut HINSTANCE__;
pub type HMONITOR = *mut HMONITOR__;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct HMONITOR__ {
    pub unused: i32,
}
pub type HOOKPROC =
    Option<unsafe extern "system" fn(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT>;
pub const HTCAPTION: i32 = 2;
pub const HTCLIENT: i32 = 1;
pub type HTHUMBNAIL = *mut core::ffi::c_void;
pub const HTMAXBUTTON: i32 = 9;
pub type HWINEVENTHOOK = *mut HWINEVENTHOOK__;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct HWINEVENTHOOK__ {
    pub unused: i32,
}
pub type HWND = *mut HWND__;
pub const HWND_TOPMOST: HWND = -1 as _;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct HWND__ {
    pub unused: i32,
}
windows_core::imp::define_interface!(
    IBindCtx,
    IBindCtx_Vtbl,
    0x0000000e_0000_0000_c000_000000000046
);
windows_core::imp::interface_hierarchy!(IBindCtx, windows_core::IUnknown);
#[repr(C)]
pub struct IBindCtx_Vtbl {
    pub base__: windows_core::IUnknown_Vtbl,
    RegisterObjectBound: usize,
    RevokeObjectBound: usize,
    ReleaseBoundObjects: usize,
    SetBindOptions: usize,
    GetBindOptions: usize,
    GetRunningObjectTable: usize,
    RegisterObjectParam: usize,
    GetObjectParam: usize,
    EnumObjectParam: usize,
    RevokeObjectParam: usize,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ICONINFO {
    pub fIcon: windows_core::BOOL,
    pub xHotspot: DWORD,
    pub yHotspot: DWORD,
    pub hbmMask: HBITMAP,
    pub hbmColor: HBITMAP,
}
impl Default for ICONINFO {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
windows_core::imp::define_interface!(
    IDCompositionAnimation,
    IDCompositionAnimation_Vtbl,
    0xcbfd91d9_51b2_45e4_b3de_d19ccfb863c5
);
windows_core::imp::interface_hierarchy!(IDCompositionAnimation, windows_core::IUnknown);
#[repr(C)]
pub struct IDCompositionAnimation_Vtbl {
    pub base__: windows_core::IUnknown_Vtbl,
    Reset: usize,
    SetAbsoluteBeginTime: usize,
    AddCubic: usize,
    AddSinusoidal: usize,
    AddRepeat: usize,
    End: usize,
}
windows_core::imp::define_interface!(
    IDCompositionClip,
    IDCompositionClip_Vtbl,
    0x64ac3703_9d3f_45ec_a109_7cac0e7a13a7
);
windows_core::imp::interface_hierarchy!(IDCompositionClip, windows_core::IUnknown);
#[repr(C)]
pub struct IDCompositionClip_Vtbl {
    pub base__: windows_core::IUnknown_Vtbl,
}
windows_core::imp::define_interface!(
    IDCompositionDesktopDevice,
    IDCompositionDesktopDevice_Vtbl,
    0x5f4633fe_1e08_4cb8_8c75_ce24333f5602
);
impl core::ops::Deref for IDCompositionDesktopDevice {
    type Target = IDCompositionDevice2;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
windows_core::imp::interface_hierarchy!(
    IDCompositionDesktopDevice,
    windows_core::IUnknown,
    IDCompositionDevice2
);
impl IDCompositionDesktopDevice {
    pub unsafe fn CreateTargetForHwnd(
        &self,
        hwnd: HWND,
        topmost: bool,
    ) -> windows_core::Result<IDCompositionTarget> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateTargetForHwnd)(
                windows_core::Interface::as_raw(self),
                hwnd,
                topmost.into(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CreateSurfaceFromHandle(
        &self,
        handle: HANDLE,
    ) -> windows_core::Result<windows_core::IUnknown> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateSurfaceFromHandle)(
                windows_core::Interface::as_raw(self),
                handle,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CreateSurfaceFromHwnd(
        &self,
        hwnd: HWND,
    ) -> windows_core::Result<windows_core::IUnknown> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateSurfaceFromHwnd)(
                windows_core::Interface::as_raw(self),
                hwnd,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[repr(C)]
pub struct IDCompositionDesktopDevice_Vtbl {
    pub base__: IDCompositionDevice2_Vtbl,
    pub CreateTargetForHwnd: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        HWND,
        windows_core::BOOL,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateSurfaceFromHandle: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        HANDLE,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateSurfaceFromHwnd: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        HWND,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_interface!(
    IDCompositionDevice2,
    IDCompositionDevice2_Vtbl,
    0x75f6468d_1b8e_447c_9bc6_75fea80b5b25
);
windows_core::imp::interface_hierarchy!(IDCompositionDevice2, windows_core::IUnknown);
impl IDCompositionDevice2 {
    pub unsafe fn Commit(&self) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).Commit)(windows_core::Interface::as_raw(self))
        }
    }
    pub unsafe fn WaitForCommitCompletion(&self) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).WaitForCommitCompletion)(
                windows_core::Interface::as_raw(self),
            )
        }
    }
    pub unsafe fn GetFrameStatistics(
        &self,
        statistics: *mut DCOMPOSITION_FRAME_STATISTICS,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).GetFrameStatistics)(
                windows_core::Interface::as_raw(self),
                statistics as _,
            )
        }
    }
    pub unsafe fn CreateVisual(&self) -> windows_core::Result<IDCompositionVisual2> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateVisual)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CreateSurfaceFactory<P0>(
        &self,
        renderingdevice: P0,
    ) -> windows_core::Result<IDCompositionSurfaceFactory>
    where
        P0: windows_core::Param<windows_core::IUnknown>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateSurfaceFactory)(
                windows_core::Interface::as_raw(self),
                renderingdevice.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CreateSurface(
        &self,
        width: UINT,
        height: UINT,
        pixelformat: DXGI_FORMAT,
        alphamode: DXGI_ALPHA_MODE,
    ) -> windows_core::Result<IDCompositionSurface> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateSurface)(
                windows_core::Interface::as_raw(self),
                width,
                height,
                pixelformat,
                alphamode,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CreateVirtualSurface(
        &self,
        initialwidth: UINT,
        initialheight: UINT,
        pixelformat: DXGI_FORMAT,
        alphamode: DXGI_ALPHA_MODE,
    ) -> windows_core::Result<IDCompositionVirtualSurface> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateVirtualSurface)(
                windows_core::Interface::as_raw(self),
                initialwidth,
                initialheight,
                pixelformat,
                alphamode,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CreateTranslateTransform(
        &self,
    ) -> windows_core::Result<IDCompositionTranslateTransform> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateTranslateTransform)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CreateScaleTransform(&self) -> windows_core::Result<IDCompositionScaleTransform> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateScaleTransform)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CreateRotateTransform(
        &self,
    ) -> windows_core::Result<IDCompositionRotateTransform> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateRotateTransform)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CreateSkewTransform(&self) -> windows_core::Result<IDCompositionSkewTransform> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateSkewTransform)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CreateMatrixTransform(
        &self,
    ) -> windows_core::Result<IDCompositionMatrixTransform> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateMatrixTransform)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CreateTransformGroup(
        &self,
        transforms: *const Option<IDCompositionTransform>,
        elements: UINT,
    ) -> windows_core::Result<IDCompositionTransform> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateTransformGroup)(
                windows_core::Interface::as_raw(self),
                transforms as _,
                elements,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CreateTranslateTransform3D(
        &self,
    ) -> windows_core::Result<IDCompositionTranslateTransform3D> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateTranslateTransform3D)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CreateScaleTransform3D(
        &self,
    ) -> windows_core::Result<IDCompositionScaleTransform3D> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateScaleTransform3D)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CreateRotateTransform3D(
        &self,
    ) -> windows_core::Result<IDCompositionRotateTransform3D> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateRotateTransform3D)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CreateMatrixTransform3D(
        &self,
    ) -> windows_core::Result<IDCompositionMatrixTransform3D> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateMatrixTransform3D)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CreateTransform3DGroup(
        &self,
        transforms3d: *const Option<IDCompositionTransform3D>,
        elements: UINT,
    ) -> windows_core::Result<IDCompositionTransform3D> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateTransform3DGroup)(
                windows_core::Interface::as_raw(self),
                transforms3d as _,
                elements,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CreateEffectGroup(&self) -> windows_core::Result<IDCompositionEffectGroup> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateEffectGroup)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CreateRectangleClip(&self) -> windows_core::Result<IDCompositionRectangleClip> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateRectangleClip)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CreateAnimation(&self) -> windows_core::Result<IDCompositionAnimation> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateAnimation)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[repr(C)]
pub struct IDCompositionDevice2_Vtbl {
    pub base__: windows_core::IUnknown_Vtbl,
    pub Commit: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
    pub WaitForCommitCompletion:
        unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
    pub GetFrameStatistics: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut DCOMPOSITION_FRAME_STATISTICS,
    ) -> windows_core::HRESULT,
    pub CreateVisual: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateSurfaceFactory: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateSurface: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        UINT,
        UINT,
        DXGI_FORMAT,
        DXGI_ALPHA_MODE,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateVirtualSurface: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        UINT,
        UINT,
        DXGI_FORMAT,
        DXGI_ALPHA_MODE,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateTranslateTransform: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateScaleTransform: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateRotateTransform: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateSkewTransform: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateMatrixTransform: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateTransformGroup: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *const *mut core::ffi::c_void,
        UINT,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateTranslateTransform3D: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateScaleTransform3D: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateRotateTransform3D: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateMatrixTransform3D: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateTransform3DGroup: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *const *mut core::ffi::c_void,
        UINT,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateEffectGroup: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateRectangleClip: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateAnimation: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_interface!(
    IDCompositionEffect,
    IDCompositionEffect_Vtbl,
    0xec81b08f_bfcb_4e8d_b193_a915587999e8
);
windows_core::imp::interface_hierarchy!(IDCompositionEffect, windows_core::IUnknown);
#[repr(C)]
pub struct IDCompositionEffect_Vtbl {
    pub base__: windows_core::IUnknown_Vtbl,
}
windows_core::imp::define_interface!(
    IDCompositionEffectGroup,
    IDCompositionEffectGroup_Vtbl,
    0xa7929a74_e6b2_4bd6_8b95_4040119ca34d
);
impl core::ops::Deref for IDCompositionEffectGroup {
    type Target = IDCompositionEffect;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
windows_core::imp::interface_hierarchy!(
    IDCompositionEffectGroup,
    windows_core::IUnknown,
    IDCompositionEffect
);
#[repr(C)]
pub struct IDCompositionEffectGroup_Vtbl {
    pub base__: IDCompositionEffect_Vtbl,
    SetOpacity: usize,
    SetOpacity2: usize,
    SetTransform3D: usize,
}
windows_core::imp::define_interface!(
    IDCompositionMatrixTransform,
    IDCompositionMatrixTransform_Vtbl,
    0x16cdff07_c503_419c_83f2_0965c7af1fa6
);
impl core::ops::Deref for IDCompositionMatrixTransform {
    type Target = IDCompositionTransform;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
windows_core::imp::interface_hierarchy!(
    IDCompositionMatrixTransform,
    windows_core::IUnknown,
    IDCompositionEffect,
    IDCompositionTransform3D,
    IDCompositionTransform
);
#[repr(C)]
pub struct IDCompositionMatrixTransform_Vtbl {
    pub base__: IDCompositionTransform_Vtbl,
    SetMatrix: usize,
    SetMatrixElement: usize,
    SetMatrixElement2: usize,
}
windows_core::imp::define_interface!(
    IDCompositionMatrixTransform3D,
    IDCompositionMatrixTransform3D_Vtbl,
    0x4b3363f0_643b_41b7_b6e0_ccf22d34467c
);
impl core::ops::Deref for IDCompositionMatrixTransform3D {
    type Target = IDCompositionTransform3D;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
windows_core::imp::interface_hierarchy!(
    IDCompositionMatrixTransform3D,
    windows_core::IUnknown,
    IDCompositionEffect,
    IDCompositionTransform3D
);
impl IDCompositionMatrixTransform3D {
    pub unsafe fn SetMatrix(
        &self,
        matrix: *const windows_numerics::Matrix4x4,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).SetMatrix)(
                windows_core::Interface::as_raw(self),
                matrix,
            )
        }
    }
    pub unsafe fn SetMatrixElement<P2>(
        &self,
        row: i32,
        column: i32,
        animation: P2,
    ) -> windows_core::HRESULT
    where
        P2: windows_core::Param<IDCompositionAnimation>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).SetMatrixElement)(
                windows_core::Interface::as_raw(self),
                row,
                column,
                animation.param().abi(),
            )
        }
    }
    pub unsafe fn SetMatrixElement2(
        &self,
        row: i32,
        column: i32,
        value: f32,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).SetMatrixElement2)(
                windows_core::Interface::as_raw(self),
                row,
                column,
                value,
            )
        }
    }
}
#[repr(C)]
pub struct IDCompositionMatrixTransform3D_Vtbl {
    pub base__: IDCompositionTransform3D_Vtbl,
    pub SetMatrix: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *const windows_numerics::Matrix4x4,
    ) -> windows_core::HRESULT,
    pub SetMatrixElement: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        i32,
        i32,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetMatrixElement2:
        unsafe extern "system" fn(*mut core::ffi::c_void, i32, i32, f32) -> windows_core::HRESULT,
}
windows_core::imp::define_interface!(
    IDCompositionRectangleClip,
    IDCompositionRectangleClip_Vtbl,
    0x9842ad7d_d9cf_4908_aed7_48b51da5e7c2
);
impl core::ops::Deref for IDCompositionRectangleClip {
    type Target = IDCompositionClip;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
windows_core::imp::interface_hierarchy!(
    IDCompositionRectangleClip,
    windows_core::IUnknown,
    IDCompositionClip
);
impl IDCompositionRectangleClip {
    pub unsafe fn SetLeft<P0>(&self, animation: P0) -> windows_core::HRESULT
    where
        P0: windows_core::Param<IDCompositionAnimation>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).SetLeft)(
                windows_core::Interface::as_raw(self),
                animation.param().abi(),
            )
        }
    }
    pub unsafe fn SetLeft2(&self, left: f32) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).SetLeft2)(
                windows_core::Interface::as_raw(self),
                left,
            )
        }
    }
    pub unsafe fn SetTop<P0>(&self, animation: P0) -> windows_core::HRESULT
    where
        P0: windows_core::Param<IDCompositionAnimation>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).SetTop)(
                windows_core::Interface::as_raw(self),
                animation.param().abi(),
            )
        }
    }
    pub unsafe fn SetTop2(&self, top: f32) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).SetTop2)(
                windows_core::Interface::as_raw(self),
                top,
            )
        }
    }
    pub unsafe fn SetRight<P0>(&self, animation: P0) -> windows_core::HRESULT
    where
        P0: windows_core::Param<IDCompositionAnimation>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).SetRight)(
                windows_core::Interface::as_raw(self),
                animation.param().abi(),
            )
        }
    }
    pub unsafe fn SetRight2(&self, right: f32) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).SetRight2)(
                windows_core::Interface::as_raw(self),
                right,
            )
        }
    }
    pub unsafe fn SetBottom<P0>(&self, animation: P0) -> windows_core::HRESULT
    where
        P0: windows_core::Param<IDCompositionAnimation>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).SetBottom)(
                windows_core::Interface::as_raw(self),
                animation.param().abi(),
            )
        }
    }
    pub unsafe fn SetBottom2(&self, bottom: f32) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).SetBottom2)(
                windows_core::Interface::as_raw(self),
                bottom,
            )
        }
    }
    pub unsafe fn SetTopLeftRadiusX<P0>(&self, animation: P0) -> windows_core::HRESULT
    where
        P0: windows_core::Param<IDCompositionAnimation>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).SetTopLeftRadiusX)(
                windows_core::Interface::as_raw(self),
                animation.param().abi(),
            )
        }
    }
    pub unsafe fn SetTopLeftRadiusX2(&self, radius: f32) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).SetTopLeftRadiusX2)(
                windows_core::Interface::as_raw(self),
                radius,
            )
        }
    }
    pub unsafe fn SetTopLeftRadiusY<P0>(&self, animation: P0) -> windows_core::HRESULT
    where
        P0: windows_core::Param<IDCompositionAnimation>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).SetTopLeftRadiusY)(
                windows_core::Interface::as_raw(self),
                animation.param().abi(),
            )
        }
    }
    pub unsafe fn SetTopLeftRadiusY2(&self, radius: f32) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).SetTopLeftRadiusY2)(
                windows_core::Interface::as_raw(self),
                radius,
            )
        }
    }
    pub unsafe fn SetTopRightRadiusX<P0>(&self, animation: P0) -> windows_core::HRESULT
    where
        P0: windows_core::Param<IDCompositionAnimation>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).SetTopRightRadiusX)(
                windows_core::Interface::as_raw(self),
                animation.param().abi(),
            )
        }
    }
    pub unsafe fn SetTopRightRadiusX2(&self, radius: f32) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).SetTopRightRadiusX2)(
                windows_core::Interface::as_raw(self),
                radius,
            )
        }
    }
    pub unsafe fn SetTopRightRadiusY<P0>(&self, animation: P0) -> windows_core::HRESULT
    where
        P0: windows_core::Param<IDCompositionAnimation>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).SetTopRightRadiusY)(
                windows_core::Interface::as_raw(self),
                animation.param().abi(),
            )
        }
    }
    pub unsafe fn SetTopRightRadiusY2(&self, radius: f32) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).SetTopRightRadiusY2)(
                windows_core::Interface::as_raw(self),
                radius,
            )
        }
    }
    pub unsafe fn SetBottomLeftRadiusX<P0>(&self, animation: P0) -> windows_core::HRESULT
    where
        P0: windows_core::Param<IDCompositionAnimation>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).SetBottomLeftRadiusX)(
                windows_core::Interface::as_raw(self),
                animation.param().abi(),
            )
        }
    }
    pub unsafe fn SetBottomLeftRadiusX2(&self, radius: f32) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).SetBottomLeftRadiusX2)(
                windows_core::Interface::as_raw(self),
                radius,
            )
        }
    }
    pub unsafe fn SetBottomLeftRadiusY<P0>(&self, animation: P0) -> windows_core::HRESULT
    where
        P0: windows_core::Param<IDCompositionAnimation>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).SetBottomLeftRadiusY)(
                windows_core::Interface::as_raw(self),
                animation.param().abi(),
            )
        }
    }
    pub unsafe fn SetBottomLeftRadiusY2(&self, radius: f32) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).SetBottomLeftRadiusY2)(
                windows_core::Interface::as_raw(self),
                radius,
            )
        }
    }
    pub unsafe fn SetBottomRightRadiusX<P0>(&self, animation: P0) -> windows_core::HRESULT
    where
        P0: windows_core::Param<IDCompositionAnimation>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).SetBottomRightRadiusX)(
                windows_core::Interface::as_raw(self),
                animation.param().abi(),
            )
        }
    }
    pub unsafe fn SetBottomRightRadiusX2(&self, radius: f32) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).SetBottomRightRadiusX2)(
                windows_core::Interface::as_raw(self),
                radius,
            )
        }
    }
    pub unsafe fn SetBottomRightRadiusY<P0>(&self, animation: P0) -> windows_core::HRESULT
    where
        P0: windows_core::Param<IDCompositionAnimation>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).SetBottomRightRadiusY)(
                windows_core::Interface::as_raw(self),
                animation.param().abi(),
            )
        }
    }
    pub unsafe fn SetBottomRightRadiusY2(&self, radius: f32) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).SetBottomRightRadiusY2)(
                windows_core::Interface::as_raw(self),
                radius,
            )
        }
    }
}
#[repr(C)]
pub struct IDCompositionRectangleClip_Vtbl {
    pub base__: IDCompositionClip_Vtbl,
    pub SetLeft: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetLeft2: unsafe extern "system" fn(*mut core::ffi::c_void, f32) -> windows_core::HRESULT,
    pub SetTop: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetTop2: unsafe extern "system" fn(*mut core::ffi::c_void, f32) -> windows_core::HRESULT,
    pub SetRight: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetRight2: unsafe extern "system" fn(*mut core::ffi::c_void, f32) -> windows_core::HRESULT,
    pub SetBottom: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetBottom2: unsafe extern "system" fn(*mut core::ffi::c_void, f32) -> windows_core::HRESULT,
    pub SetTopLeftRadiusX: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetTopLeftRadiusX2:
        unsafe extern "system" fn(*mut core::ffi::c_void, f32) -> windows_core::HRESULT,
    pub SetTopLeftRadiusY: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetTopLeftRadiusY2:
        unsafe extern "system" fn(*mut core::ffi::c_void, f32) -> windows_core::HRESULT,
    pub SetTopRightRadiusX: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetTopRightRadiusX2:
        unsafe extern "system" fn(*mut core::ffi::c_void, f32) -> windows_core::HRESULT,
    pub SetTopRightRadiusY: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetTopRightRadiusY2:
        unsafe extern "system" fn(*mut core::ffi::c_void, f32) -> windows_core::HRESULT,
    pub SetBottomLeftRadiusX: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetBottomLeftRadiusX2:
        unsafe extern "system" fn(*mut core::ffi::c_void, f32) -> windows_core::HRESULT,
    pub SetBottomLeftRadiusY: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetBottomLeftRadiusY2:
        unsafe extern "system" fn(*mut core::ffi::c_void, f32) -> windows_core::HRESULT,
    pub SetBottomRightRadiusX: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetBottomRightRadiusX2:
        unsafe extern "system" fn(*mut core::ffi::c_void, f32) -> windows_core::HRESULT,
    pub SetBottomRightRadiusY: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetBottomRightRadiusY2:
        unsafe extern "system" fn(*mut core::ffi::c_void, f32) -> windows_core::HRESULT,
}
windows_core::imp::define_interface!(
    IDCompositionRotateTransform,
    IDCompositionRotateTransform_Vtbl,
    0x641ed83c_ae96_46c5_90dc_32774cc5c6d5
);
impl core::ops::Deref for IDCompositionRotateTransform {
    type Target = IDCompositionTransform;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
windows_core::imp::interface_hierarchy!(
    IDCompositionRotateTransform,
    windows_core::IUnknown,
    IDCompositionEffect,
    IDCompositionTransform3D,
    IDCompositionTransform
);
#[repr(C)]
pub struct IDCompositionRotateTransform_Vtbl {
    pub base__: IDCompositionTransform_Vtbl,
    SetAngle: usize,
    SetAngle2: usize,
    SetCenterX: usize,
    SetCenterX2: usize,
    SetCenterY: usize,
    SetCenterY2: usize,
}
windows_core::imp::define_interface!(
    IDCompositionRotateTransform3D,
    IDCompositionRotateTransform3D_Vtbl,
    0xd8f5b23f_d429_4a91_b55a_d2f45fd75b18
);
impl core::ops::Deref for IDCompositionRotateTransform3D {
    type Target = IDCompositionTransform3D;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
windows_core::imp::interface_hierarchy!(
    IDCompositionRotateTransform3D,
    windows_core::IUnknown,
    IDCompositionEffect,
    IDCompositionTransform3D
);
#[repr(C)]
pub struct IDCompositionRotateTransform3D_Vtbl {
    pub base__: IDCompositionTransform3D_Vtbl,
    SetAngle: usize,
    SetAngle2: usize,
    SetAxisX: usize,
    SetAxisX2: usize,
    SetAxisY: usize,
    SetAxisY2: usize,
    SetAxisZ: usize,
    SetAxisZ2: usize,
    SetCenterX: usize,
    SetCenterX2: usize,
    SetCenterY: usize,
    SetCenterY2: usize,
    SetCenterZ: usize,
    SetCenterZ2: usize,
}
windows_core::imp::define_interface!(
    IDCompositionScaleTransform,
    IDCompositionScaleTransform_Vtbl,
    0x71fde914_40ef_45ef_bd51_68b037c339f9
);
impl core::ops::Deref for IDCompositionScaleTransform {
    type Target = IDCompositionTransform;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
windows_core::imp::interface_hierarchy!(
    IDCompositionScaleTransform,
    windows_core::IUnknown,
    IDCompositionEffect,
    IDCompositionTransform3D,
    IDCompositionTransform
);
#[repr(C)]
pub struct IDCompositionScaleTransform_Vtbl {
    pub base__: IDCompositionTransform_Vtbl,
    SetScaleX: usize,
    SetScaleX2: usize,
    SetScaleY: usize,
    SetScaleY2: usize,
    SetCenterX: usize,
    SetCenterX2: usize,
    SetCenterY: usize,
    SetCenterY2: usize,
}
windows_core::imp::define_interface!(
    IDCompositionScaleTransform3D,
    IDCompositionScaleTransform3D_Vtbl,
    0x2a9e9ead_364b_4b15_a7c4_a1997f78b389
);
impl core::ops::Deref for IDCompositionScaleTransform3D {
    type Target = IDCompositionTransform3D;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
windows_core::imp::interface_hierarchy!(
    IDCompositionScaleTransform3D,
    windows_core::IUnknown,
    IDCompositionEffect,
    IDCompositionTransform3D
);
#[repr(C)]
pub struct IDCompositionScaleTransform3D_Vtbl {
    pub base__: IDCompositionTransform3D_Vtbl,
    SetScaleX: usize,
    SetScaleX2: usize,
    SetScaleY: usize,
    SetScaleY2: usize,
    SetScaleZ: usize,
    SetScaleZ2: usize,
    SetCenterX: usize,
    SetCenterX2: usize,
    SetCenterY: usize,
    SetCenterY2: usize,
    SetCenterZ: usize,
    SetCenterZ2: usize,
}
windows_core::imp::define_interface!(
    IDCompositionSkewTransform,
    IDCompositionSkewTransform_Vtbl,
    0xe57aa735_dcdb_4c72_9c61_0591f58889ee
);
impl core::ops::Deref for IDCompositionSkewTransform {
    type Target = IDCompositionTransform;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
windows_core::imp::interface_hierarchy!(
    IDCompositionSkewTransform,
    windows_core::IUnknown,
    IDCompositionEffect,
    IDCompositionTransform3D,
    IDCompositionTransform
);
#[repr(C)]
pub struct IDCompositionSkewTransform_Vtbl {
    pub base__: IDCompositionTransform_Vtbl,
    SetAngleX: usize,
    SetAngleX2: usize,
    SetAngleY: usize,
    SetAngleY2: usize,
    SetCenterX: usize,
    SetCenterX2: usize,
    SetCenterY: usize,
    SetCenterY2: usize,
}
windows_core::imp::define_interface!(
    IDCompositionSurface,
    IDCompositionSurface_Vtbl,
    0xbb8a4953_2c99_4f5a_96f5_4819027fa3ac
);
windows_core::imp::interface_hierarchy!(IDCompositionSurface, windows_core::IUnknown);
#[repr(C)]
pub struct IDCompositionSurface_Vtbl {
    pub base__: windows_core::IUnknown_Vtbl,
    BeginDraw: usize,
    EndDraw: usize,
    SuspendDraw: usize,
    ResumeDraw: usize,
    Scroll: usize,
}
windows_core::imp::define_interface!(
    IDCompositionSurfaceFactory,
    IDCompositionSurfaceFactory_Vtbl,
    0xe334bc12_3937_4e02_85eb_fcf4eb30d2c8
);
windows_core::imp::interface_hierarchy!(IDCompositionSurfaceFactory, windows_core::IUnknown);
#[repr(C)]
pub struct IDCompositionSurfaceFactory_Vtbl {
    pub base__: windows_core::IUnknown_Vtbl,
    CreateSurface: usize,
    CreateVirtualSurface: usize,
}
windows_core::imp::define_interface!(
    IDCompositionTarget,
    IDCompositionTarget_Vtbl,
    0xeacdd04c_117e_4e17_88f4_d1b12b0e3d89
);
windows_core::imp::interface_hierarchy!(IDCompositionTarget, windows_core::IUnknown);
impl IDCompositionTarget {
    pub unsafe fn SetRoot<P0>(&self, visual: P0) -> windows_core::HRESULT
    where
        P0: windows_core::Param<IDCompositionVisual>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).SetRoot)(
                windows_core::Interface::as_raw(self),
                visual.param().abi(),
            )
        }
    }
}
#[repr(C)]
pub struct IDCompositionTarget_Vtbl {
    pub base__: windows_core::IUnknown_Vtbl,
    pub SetRoot: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_interface!(
    IDCompositionTransform,
    IDCompositionTransform_Vtbl,
    0xfd55faa7_37e0_4c20_95d2_9be45bc33f55
);
impl core::ops::Deref for IDCompositionTransform {
    type Target = IDCompositionTransform3D;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
windows_core::imp::interface_hierarchy!(
    IDCompositionTransform,
    windows_core::IUnknown,
    IDCompositionEffect,
    IDCompositionTransform3D
);
#[repr(C)]
pub struct IDCompositionTransform_Vtbl {
    pub base__: IDCompositionTransform3D_Vtbl,
}
windows_core::imp::define_interface!(
    IDCompositionTransform3D,
    IDCompositionTransform3D_Vtbl,
    0x71185722_246b_41f2_aad1_0443f7f4bfc2
);
impl core::ops::Deref for IDCompositionTransform3D {
    type Target = IDCompositionEffect;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
windows_core::imp::interface_hierarchy!(
    IDCompositionTransform3D,
    windows_core::IUnknown,
    IDCompositionEffect
);
#[repr(C)]
pub struct IDCompositionTransform3D_Vtbl {
    pub base__: IDCompositionEffect_Vtbl,
}
windows_core::imp::define_interface!(
    IDCompositionTranslateTransform,
    IDCompositionTranslateTransform_Vtbl,
    0x06791122_c6f0_417d_8323_269e987f5954
);
impl core::ops::Deref for IDCompositionTranslateTransform {
    type Target = IDCompositionTransform;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
windows_core::imp::interface_hierarchy!(
    IDCompositionTranslateTransform,
    windows_core::IUnknown,
    IDCompositionEffect,
    IDCompositionTransform3D,
    IDCompositionTransform
);
#[repr(C)]
pub struct IDCompositionTranslateTransform_Vtbl {
    pub base__: IDCompositionTransform_Vtbl,
    SetOffsetX: usize,
    SetOffsetX2: usize,
    SetOffsetY: usize,
    SetOffsetY2: usize,
}
windows_core::imp::define_interface!(
    IDCompositionTranslateTransform3D,
    IDCompositionTranslateTransform3D_Vtbl,
    0x91636d4b_9ba1_4532_aaf7_e3344994d788
);
impl core::ops::Deref for IDCompositionTranslateTransform3D {
    type Target = IDCompositionTransform3D;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
windows_core::imp::interface_hierarchy!(
    IDCompositionTranslateTransform3D,
    windows_core::IUnknown,
    IDCompositionEffect,
    IDCompositionTransform3D
);
#[repr(C)]
pub struct IDCompositionTranslateTransform3D_Vtbl {
    pub base__: IDCompositionTransform3D_Vtbl,
    SetOffsetX: usize,
    SetOffsetX2: usize,
    SetOffsetY: usize,
    SetOffsetY2: usize,
    SetOffsetZ: usize,
    SetOffsetZ2: usize,
}
windows_core::imp::define_interface!(
    IDCompositionVirtualSurface,
    IDCompositionVirtualSurface_Vtbl,
    0xae471c51_5f53_4a24_8d3e_d0c39c30b3f0
);
impl core::ops::Deref for IDCompositionVirtualSurface {
    type Target = IDCompositionSurface;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
windows_core::imp::interface_hierarchy!(
    IDCompositionVirtualSurface,
    windows_core::IUnknown,
    IDCompositionSurface
);
#[repr(C)]
pub struct IDCompositionVirtualSurface_Vtbl {
    pub base__: IDCompositionSurface_Vtbl,
    Resize: usize,
    Trim: usize,
}
windows_core::imp::define_interface!(
    IDCompositionVisual,
    IDCompositionVisual_Vtbl,
    0x4d93059d_097b_4651_9a60_f0f25116e2f3
);
windows_core::imp::interface_hierarchy!(IDCompositionVisual, windows_core::IUnknown);
impl IDCompositionVisual {
    pub unsafe fn SetOffsetX<P0>(&self, animation: P0) -> windows_core::HRESULT
    where
        P0: windows_core::Param<IDCompositionAnimation>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).SetOffsetX)(
                windows_core::Interface::as_raw(self),
                animation.param().abi(),
            )
        }
    }
    pub unsafe fn SetOffsetX2(&self, offsetx: f32) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).SetOffsetX2)(
                windows_core::Interface::as_raw(self),
                offsetx,
            )
        }
    }
    pub unsafe fn SetOffsetY<P0>(&self, animation: P0) -> windows_core::HRESULT
    where
        P0: windows_core::Param<IDCompositionAnimation>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).SetOffsetY)(
                windows_core::Interface::as_raw(self),
                animation.param().abi(),
            )
        }
    }
    pub unsafe fn SetOffsetY2(&self, offsety: f32) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).SetOffsetY2)(
                windows_core::Interface::as_raw(self),
                offsety,
            )
        }
    }
    pub unsafe fn SetTransform<P0>(&self, transform: P0) -> windows_core::HRESULT
    where
        P0: windows_core::Param<IDCompositionTransform>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).SetTransform)(
                windows_core::Interface::as_raw(self),
                transform.param().abi(),
            )
        }
    }
    pub unsafe fn SetTransform2(
        &self,
        matrix: *const windows_numerics::Matrix3x2,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).SetTransform2)(
                windows_core::Interface::as_raw(self),
                matrix,
            )
        }
    }
    pub unsafe fn SetTransformParent<P0>(&self, visual: P0) -> windows_core::HRESULT
    where
        P0: windows_core::Param<Self>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).SetTransformParent)(
                windows_core::Interface::as_raw(self),
                visual.param().abi(),
            )
        }
    }
    pub unsafe fn SetEffect<P0>(&self, effect: P0) -> windows_core::HRESULT
    where
        P0: windows_core::Param<IDCompositionEffect>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).SetEffect)(
                windows_core::Interface::as_raw(self),
                effect.param().abi(),
            )
        }
    }
    pub unsafe fn SetBitmapInterpolationMode(
        &self,
        interpolationmode: DCOMPOSITION_BITMAP_INTERPOLATION_MODE,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).SetBitmapInterpolationMode)(
                windows_core::Interface::as_raw(self),
                interpolationmode,
            )
        }
    }
    pub unsafe fn SetBorderMode(
        &self,
        bordermode: DCOMPOSITION_BORDER_MODE,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).SetBorderMode)(
                windows_core::Interface::as_raw(self),
                bordermode,
            )
        }
    }
    pub unsafe fn SetClip<P0>(&self, clip: P0) -> windows_core::HRESULT
    where
        P0: windows_core::Param<IDCompositionClip>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).SetClip)(
                windows_core::Interface::as_raw(self),
                clip.param().abi(),
            )
        }
    }
    pub unsafe fn SetClip2(&self, rect: *const D2D_RECT_F) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).SetClip2)(
                windows_core::Interface::as_raw(self),
                rect,
            )
        }
    }
    pub unsafe fn SetContent<P0>(&self, content: P0) -> windows_core::HRESULT
    where
        P0: windows_core::Param<windows_core::IUnknown>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).SetContent)(
                windows_core::Interface::as_raw(self),
                content.param().abi(),
            )
        }
    }
    pub unsafe fn AddVisual<P0, P2>(
        &self,
        visual: P0,
        insertabove: bool,
        referencevisual: P2,
    ) -> windows_core::HRESULT
    where
        P0: windows_core::Param<Self>,
        P2: windows_core::Param<Self>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).AddVisual)(
                windows_core::Interface::as_raw(self),
                visual.param().abi(),
                insertabove.into(),
                referencevisual.param().abi(),
            )
        }
    }
    pub unsafe fn RemoveVisual<P0>(&self, visual: P0) -> windows_core::HRESULT
    where
        P0: windows_core::Param<Self>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).RemoveVisual)(
                windows_core::Interface::as_raw(self),
                visual.param().abi(),
            )
        }
    }
    pub unsafe fn RemoveAllVisuals(&self) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).RemoveAllVisuals)(
                windows_core::Interface::as_raw(self),
            )
        }
    }
    pub unsafe fn SetCompositeMode(
        &self,
        compositemode: DCOMPOSITION_COMPOSITE_MODE,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).SetCompositeMode)(
                windows_core::Interface::as_raw(self),
                compositemode,
            )
        }
    }
}
#[repr(C)]
pub struct IDCompositionVisual_Vtbl {
    pub base__: windows_core::IUnknown_Vtbl,
    pub SetOffsetX: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetOffsetX2:
        unsafe extern "system" fn(*mut core::ffi::c_void, f32) -> windows_core::HRESULT,
    pub SetOffsetY: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetOffsetY2:
        unsafe extern "system" fn(*mut core::ffi::c_void, f32) -> windows_core::HRESULT,
    pub SetTransform: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetTransform2: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *const windows_numerics::Matrix3x2,
    ) -> windows_core::HRESULT,
    pub SetTransformParent: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetEffect: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetBitmapInterpolationMode: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        DCOMPOSITION_BITMAP_INTERPOLATION_MODE,
    ) -> windows_core::HRESULT,
    pub SetBorderMode: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        DCOMPOSITION_BORDER_MODE,
    ) -> windows_core::HRESULT,
    pub SetClip: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetClip2: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *const D2D_RECT_F,
    ) -> windows_core::HRESULT,
    pub SetContent: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub AddVisual: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        windows_core::BOOL,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub RemoveVisual: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub RemoveAllVisuals:
        unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
    pub SetCompositeMode: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        DCOMPOSITION_COMPOSITE_MODE,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_interface!(
    IDCompositionVisual2,
    IDCompositionVisual2_Vtbl,
    0xe8de1639_4331_4b26_bc5f_6a321d347a85
);
impl core::ops::Deref for IDCompositionVisual2 {
    type Target = IDCompositionVisual;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
windows_core::imp::interface_hierarchy!(
    IDCompositionVisual2,
    windows_core::IUnknown,
    IDCompositionVisual
);
impl IDCompositionVisual2 {
    pub unsafe fn SetOpacityMode(&self, mode: DCOMPOSITION_OPACITY_MODE) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).SetOpacityMode)(
                windows_core::Interface::as_raw(self),
                mode,
            )
        }
    }
    pub unsafe fn SetBackFaceVisibility(
        &self,
        visibility: DCOMPOSITION_BACKFACE_VISIBILITY,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).SetBackFaceVisibility)(
                windows_core::Interface::as_raw(self),
                visibility,
            )
        }
    }
}
#[repr(C)]
pub struct IDCompositionVisual2_Vtbl {
    pub base__: IDCompositionVisual_Vtbl,
    pub SetOpacityMode: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        DCOMPOSITION_OPACITY_MODE,
    ) -> windows_core::HRESULT,
    pub SetBackFaceVisibility: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        DCOMPOSITION_BACKFACE_VISIBILITY,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_interface!(
    IEnumShellItems,
    IEnumShellItems_Vtbl,
    0x70629033_e363_4a28_a567_0db78006e6d7
);
windows_core::imp::interface_hierarchy!(IEnumShellItems, windows_core::IUnknown);
impl IEnumShellItems {
    pub unsafe fn Next(
        &self,
        celt: ULONG,
        rgelt: *mut Option<IShellItem>,
        pceltfetched: Option<*mut ULONG>,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).Next)(
                windows_core::Interface::as_raw(self),
                celt,
                rgelt as _,
                pceltfetched.unwrap_or(core::mem::zeroed()) as _,
            )
        }
    }
    pub unsafe fn Skip(&self, celt: ULONG) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).Skip)(
                windows_core::Interface::as_raw(self),
                celt,
            )
        }
    }
    pub unsafe fn Reset(&self) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).Reset)(windows_core::Interface::as_raw(self))
        }
    }
    pub unsafe fn Clone(&self) -> windows_core::Result<Self> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Clone)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[repr(C)]
pub struct IEnumShellItems_Vtbl {
    pub base__: windows_core::IUnknown_Vtbl,
    pub Next: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        ULONG,
        *mut *mut core::ffi::c_void,
        *mut ULONG,
    ) -> windows_core::HRESULT,
    pub Skip: unsafe extern "system" fn(*mut core::ffi::c_void, ULONG) -> windows_core::HRESULT,
    pub Reset: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
    pub Clone: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
pub type IID = windows_core::GUID;
pub type INT = i32;
pub type INTERNET_PORT = u16;
pub type INT_PTR = isize;
windows_core::imp::define_interface!(
    IShellItem,
    IShellItem_Vtbl,
    0x43826d1e_e718_42ee_bc55_a1e261c37bfe
);
windows_core::imp::interface_hierarchy!(IShellItem, windows_core::IUnknown);
impl IShellItem {
    pub unsafe fn BindToHandler<P0, T>(
        &self,
        pbc: P0,
        bhid: *const windows_core::GUID,
    ) -> windows_core::Result<T>
    where
        P0: windows_core::Param<IBindCtx>,
        T: windows_core::Interface,
    {
        let mut result__ = core::ptr::null_mut();
        unsafe {
            (windows_core::Interface::vtable(self).BindToHandler)(
                windows_core::Interface::as_raw(self),
                pbc.param().abi(),
                bhid,
                &T::IID,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn GetParent(&self) -> windows_core::Result<Self> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetParent)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn GetDisplayName(
        &self,
        sigdnname: SIGDN,
        ppszname: *mut windows_core::PWSTR,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).GetDisplayName)(
                windows_core::Interface::as_raw(self),
                sigdnname,
                ppszname as _,
            )
        }
    }
    pub unsafe fn GetAttributes(
        &self,
        sfgaomask: SFGAOF,
        psfgaoattribs: *mut SFGAOF,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).GetAttributes)(
                windows_core::Interface::as_raw(self),
                sfgaomask,
                psfgaoattribs as _,
            )
        }
    }
    pub unsafe fn Compare<P0>(
        &self,
        psi: P0,
        hint: SICHINTF,
        piorder: *mut i32,
    ) -> windows_core::HRESULT
    where
        P0: windows_core::Param<Self>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).Compare)(
                windows_core::Interface::as_raw(self),
                psi.param().abi(),
                hint,
                piorder as _,
            )
        }
    }
}
#[repr(C)]
pub struct IShellItem_Vtbl {
    pub base__: windows_core::IUnknown_Vtbl,
    pub BindToHandler: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *const windows_core::GUID,
        *const IID,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetParent: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetDisplayName: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        SIGDN,
        *mut windows_core::PWSTR,
    ) -> windows_core::HRESULT,
    pub GetAttributes: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        SFGAOF,
        *mut SFGAOF,
    ) -> windows_core::HRESULT,
    pub Compare: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        SICHINTF,
        *mut i32,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_interface!(
    IShellItemImageFactory,
    IShellItemImageFactory_Vtbl,
    0xbcc18b79_ba16_442f_80c4_8a59c30c463b
);
windows_core::imp::interface_hierarchy!(IShellItemImageFactory, windows_core::IUnknown);
impl IShellItemImageFactory {
    pub unsafe fn GetImage(
        &self,
        size: SIZE,
        flags: SIIGBF,
        phbm: *mut HBITMAP,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).GetImage)(
                windows_core::Interface::as_raw(self),
                size,
                flags,
                phbm as _,
            )
        }
    }
}
#[repr(C)]
pub struct IShellItemImageFactory_Vtbl {
    pub base__: windows_core::IUnknown_Vtbl,
    pub GetImage: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        SIZE,
        SIIGBF,
        *mut HBITMAP,
    ) -> windows_core::HRESULT,
}
#[repr(C, packed(1))]
#[derive(Clone, Copy, Default)]
pub struct ITEMIDLIST {
    pub mkid: SHITEMID,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub union LARGE_INTEGER {
    pub Anonymous: LARGE_INTEGER_0,
    pub u: LARGE_INTEGER_1,
    pub QuadPart: LONGLONG,
}
impl Default for LARGE_INTEGER {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct LARGE_INTEGER_0 {
    pub LowPart: DWORD,
    pub HighPart: LONG,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct LARGE_INTEGER_1 {
    pub LowPart: DWORD,
    pub HighPart: LONG,
}
pub type LONG = i32;
pub type LONGLONG = i64;
pub type LONG_PTR = isize;
pub type LPARAM = isize;
pub type LPBITMAPINFO = *mut BITMAPINFO;
pub type LPCITEMIDLIST = *const ITEMIDLIST;
pub type LPCRECT = *const RECT;
pub type LPCVOID = *const core::ffi::c_void;
pub type LPDWORD = *mut u32;
pub type LPITEMIDLIST = *mut ITEMIDLIST;
pub type LPMONITORINFO = *mut MONITORINFO;
pub type LPMSG = *mut MSG;
pub type LPPOINT = *mut POINT;
pub type LPRECT = *mut RECT;
pub type LPSECURITY_ATTRIBUTES = *mut SECURITY_ATTRIBUTES;
pub type LPSHQUERYRBINFO = *mut SHQUERYRBINFO;
pub type LPVOID = *mut core::ffi::c_void;
pub type LRESULT = isize;
pub type LSTATUS = i32;
pub const MF_CHECKED: i32 = 8;
pub const MF_GRAYED: i32 = 1;
pub const MF_SEPARATOR: i32 = 2048;
pub const MF_STRING: i32 = 0;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct MINMAXINFO {
    pub ptReserved: POINT,
    pub ptMaxSize: POINT,
    pub ptMaxPosition: POINT,
    pub ptMinTrackSize: POINT,
    pub ptMaxTrackSize: POINT,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct MONITORINFO {
    pub cbSize: DWORD,
    pub rcMonitor: RECT,
    pub rcWork: RECT,
    pub dwFlags: DWORD,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MSG {
    pub hwnd: HWND,
    pub message: UINT,
    pub wParam: WPARAM,
    pub lParam: LPARAM,
    pub time: DWORD,
    pub pt: POINT,
}
impl Default for MSG {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct MSLLHOOKSTRUCT {
    pub pt: POINT,
    pub mouseData: DWORD,
    pub flags: DWORD,
    pub time: DWORD,
    pub dwExtraInfo: ULONG_PTR,
}
pub const NIF_ICON: i32 = 2;
pub const NIF_INFO: i32 = 16;
pub const NIF_MESSAGE: i32 = 1;
pub const NIF_TIP: i32 = 4;
pub const NIM_ADD: i32 = 0;
pub const NIM_DELETE: i32 = 2;
pub const NIM_MODIFY: i32 = 1;
#[repr(C, packed(1))]
#[cfg(target_arch = "x86")]
#[derive(Clone, Copy)]
pub struct NOTIFYICONDATAW {
    pub cbSize: DWORD,
    pub hWnd: HWND,
    pub uID: UINT,
    pub uFlags: UINT,
    pub uCallbackMessage: UINT,
    pub hIcon: HICON,
    pub szTip: [WCHAR; 128],
    pub dwState: DWORD,
    pub dwStateMask: DWORD,
    pub szInfo: [WCHAR; 256],
    pub Anonymous: NOTIFYICONDATAW_0,
    pub szInfoTitle: [WCHAR; 64],
    pub dwInfoFlags: DWORD,
    pub guidItem: windows_core::GUID,
    pub hBalloonIcon: HICON,
}
#[cfg(target_arch = "x86")]
impl Default for NOTIFYICONDATAW {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C, packed(1))]
#[cfg(target_arch = "x86")]
#[derive(Clone, Copy)]
pub union NOTIFYICONDATAW_0 {
    pub uTimeout: UINT,
    pub uVersion: UINT,
}
#[cfg(target_arch = "x86")]
impl Default for NOTIFYICONDATAW_0 {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[cfg(any(
    target_arch = "aarch64",
    target_arch = "arm64ec",
    target_arch = "x86_64"
))]
#[derive(Clone, Copy)]
pub struct NOTIFYICONDATAW {
    pub cbSize: DWORD,
    pub hWnd: HWND,
    pub uID: UINT,
    pub uFlags: UINT,
    pub uCallbackMessage: UINT,
    pub hIcon: HICON,
    pub szTip: [WCHAR; 128],
    pub dwState: DWORD,
    pub dwStateMask: DWORD,
    pub szInfo: [WCHAR; 256],
    pub Anonymous: NOTIFYICONDATAW_0,
    pub szInfoTitle: [WCHAR; 64],
    pub dwInfoFlags: DWORD,
    pub guidItem: windows_core::GUID,
    pub hBalloonIcon: HICON,
}
#[cfg(any(
    target_arch = "aarch64",
    target_arch = "arm64ec",
    target_arch = "x86_64"
))]
impl Default for NOTIFYICONDATAW {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[cfg(any(
    target_arch = "aarch64",
    target_arch = "arm64ec",
    target_arch = "x86_64"
))]
#[derive(Clone, Copy)]
pub union NOTIFYICONDATAW_0 {
    pub uTimeout: UINT,
    pub uVersion: UINT,
}
#[cfg(any(
    target_arch = "aarch64",
    target_arch = "arm64ec",
    target_arch = "x86_64"
))]
impl Default for NOTIFYICONDATAW_0 {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
pub type PDWORD = *mut u32;
pub type PDWORD_PTR = *mut ULONG_PTR;
pub type PFILETIME = *mut FILETIME;
pub type PGUITHREADINFO = *mut GUITHREADINFO;
pub type PHANDLE = *mut *mut core::ffi::c_void;
pub type PHKEY = *mut *mut HKEY__;
pub type PICONINFO = *mut ICONINFO;
pub const PM_NOREMOVE: i32 = 0;
pub type PNOTIFYICONDATAW = *mut NOTIFYICONDATAW;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct POINT {
    pub x: LONG,
    pub y: LONG,
}
pub type PSID = *mut core::ffi::c_void;
pub type PUCHAR = *mut u8;
pub type PUINT = *mut u32;
pub type PVOID = *mut core::ffi::c_void;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct RECT {
    pub left: LONG,
    pub top: LONG,
    pub right: LONG,
    pub bottom: LONG,
}
pub type REGSAM = u32;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct RGBQUAD {
    pub rgbBlue: BYTE,
    pub rgbGreen: BYTE,
    pub rgbRed: BYTE,
    pub rgbReserved: BYTE,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SECURITY_ATTRIBUTES {
    pub nLength: DWORD,
    pub lpSecurityDescriptor: LPVOID,
    pub bInheritHandle: windows_core::BOOL,
}
impl Default for SECURITY_ATTRIBUTES {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
pub type SFGAOF = u32;
#[repr(C, packed(1))]
#[derive(Clone, Copy)]
pub struct SHChangeNotifyEntry {
    pub pidl: LPCITEMIDLIST,
    pub fRecursive: windows_core::BOOL,
}
impl Default for SHChangeNotifyEntry {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C, packed(1))]
#[derive(Clone, Copy)]
pub struct SHITEMID {
    pub cb: USHORT,
    pub abID: [BYTE; 1],
}
impl Default for SHITEMID {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C, packed(1))]
#[cfg(target_arch = "x86")]
#[derive(Clone, Copy, Default)]
pub struct SHQUERYRBINFO {
    pub cbSize: DWORD,
    pub i64Size: i64,
    pub i64NumItems: i64,
}
#[repr(C)]
#[cfg(any(
    target_arch = "aarch64",
    target_arch = "arm64ec",
    target_arch = "x86_64"
))]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct SHQUERYRBINFO {
    pub cbSize: DWORD,
    pub i64Size: i64,
    pub i64NumItems: i64,
}
pub type SICHINTF = u32;
pub type SIGDN = i32;
pub const SIGDN_NORMALDISPLAY: SIGDN = 0;
pub const SIGDN_PARENTRELATIVEPARSING: SIGDN = -2147385343;
pub type SIIGBF = i32;
pub const SIIGBF_ICONONLY: _SIIGBF = 4;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct SIZE {
    pub cx: LONG,
    pub cy: LONG,
}
pub const SMTO_ABORTIFHUNG: i32 = 2;
pub const SM_CXDOUBLECLK: i32 = 36;
pub const SM_CXPADDEDBORDER: i32 = 92;
pub const SM_CXVIRTUALSCREEN: i32 = 78;
pub const SM_CYDOUBLECLK: i32 = 37;
pub const SM_CYSIZEFRAME: i32 = 33;
pub const SM_CYVIRTUALSCREEN: i32 = 79;
pub const SM_XVIRTUALSCREEN: i32 = 76;
pub const SM_YVIRTUALSCREEN: i32 = 77;
pub const SWP_FRAMECHANGED: i32 = 32;
pub const SWP_NOACTIVATE: i32 = 16;
pub const SWP_NOMOVE: i32 = 2;
pub const SWP_NOSIZE: i32 = 1;
pub const SWP_NOZORDER: i32 = 4;
pub const SWP_SHOWWINDOW: i32 = 64;
pub const SW_HIDE: i32 = 0;
pub const SW_MAXIMIZE: i32 = 3;
pub const SW_MINIMIZE: i32 = 6;
pub const SW_RESTORE: i32 = 9;
pub const SW_SHOWNORMAL: i32 = 1;
pub const THREAD_PRIORITY_HIGHEST: i32 = 2;
pub type TIMERPROC =
    Option<unsafe extern "system" fn(param0: HWND, param1: UINT, param2: UINT_PTR, param3: DWORD)>;
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TOKEN_APPCONTAINER_INFORMATION {
    pub TokenAppContainer: PSID,
}
impl Default for TOKEN_APPCONTAINER_INFORMATION {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
pub type TOKEN_INFORMATION_CLASS = i32;
pub const TPM_BOTTOMALIGN: i32 = 32;
pub const TPM_RETURNCMD: i32 = 256;
pub const TPM_RIGHTBUTTON: i32 = 2;
pub const TokenAppContainerSid: TOKEN_INFORMATION_CLASS = 31;
pub type UINT = u32;
pub type UINT_PTR = usize;
pub type ULONG = u32;
pub type ULONG_PTR = usize;
pub type USHORT = u16;
pub type WCHAR = u16;
pub const WH_MOUSE_LL: i32 = 14;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct WINDOWPLACEMENT {
    pub length: UINT,
    pub flags: UINT,
    pub showCmd: UINT,
    pub ptMinPosition: POINT,
    pub ptMaxPosition: POINT,
    pub rcNormalPosition: RECT,
}
pub type WINEVENTPROC = Option<
    unsafe extern "system" fn(
        hwineventhook: HWINEVENTHOOK,
        event: DWORD,
        hwnd: HWND,
        idobject: LONG,
        idchild: LONG,
        ideventthread: DWORD,
        dwmseventtime: DWORD,
    ),
>;
pub const WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY: i32 = 4;
pub const WINHTTP_FLAG_SECURE: i32 = 8388608;
pub const WINHTTP_QUERY_FLAG_NUMBER: i32 = 536870912;
pub const WINHTTP_QUERY_STATUS_CODE: i32 = 19;
pub const WM_LBUTTONDOWN: i32 = 513;
pub const WM_LBUTTONUP: i32 = 514;
pub const WM_MOUSEMOVE: i32 = 512;
pub const WM_NCHITTEST: i32 = 132;
pub const WM_NCLBUTTONDBLCLK: i32 = 163;
pub const WM_QUIT: i32 = 18;
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct WNDCLASSW {
    pub style: UINT,
    pub lpfnWndProc: WNDPROC,
    pub cbClsExtra: i32,
    pub cbWndExtra: i32,
    pub hInstance: HINSTANCE,
    pub hIcon: HICON,
    pub hCursor: HCURSOR,
    pub hbrBackground: HBRUSH,
    pub lpszMenuName: windows_core::PCWSTR,
    pub lpszClassName: windows_core::PCWSTR,
}
impl Default for WNDCLASSW {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
pub type WNDENUMPROC =
    Option<unsafe extern "system" fn(param0: HWND, param1: LPARAM) -> windows_core::BOOL>;
pub type WNDPROC = Option<
    unsafe extern "system" fn(
        param0: HWND,
        param1: UINT,
        param2: WPARAM,
        param3: LPARAM,
    ) -> LRESULT,
>;
pub type WORD = u16;
pub type WPARAM = usize;
pub const WS_EX_LAYERED: i32 = 524288;
pub const WS_EX_NOACTIVATE: i32 = 134217728;
pub const WS_EX_NOREDIRECTIONBITMAP: i32 = 2097152;
pub const WS_EX_TOOLWINDOW: i32 = 128;
pub const WS_EX_TOPMOST: i32 = 8;
pub const WS_EX_TRANSPARENT: i32 = 32;
pub const WS_OVERLAPPEDWINDOW: i32 = 13565952;
pub const WS_POPUP: u32 = 2147483648;
pub type _SIIGBF = i32;
