windows_core::link!("kernel32.dll" "system" fn CloseHandle(hobject : HANDLE) -> windows_core::BOOL);
windows_core::link!("kernel32.dll" "system" fn ConnectNamedPipe(hnamedpipe : HANDLE, lpoverlapped : LPOVERLAPPED) -> windows_core::BOOL);
windows_core::link!("kernel32.dll" "system" fn CreateEventW(lpeventattributes : LPSECURITY_ATTRIBUTES, bmanualreset : windows_core::BOOL, binitialstate : windows_core::BOOL, lpname : windows_core::PCWSTR) -> HANDLE);
windows_core::link!("kernel32.dll" "system" fn CreateFileW(lpfilename : windows_core::PCWSTR, dwdesiredaccess : DWORD, dwsharemode : DWORD, lpsecurityattributes : LPSECURITY_ATTRIBUTES, dwcreationdisposition : DWORD, dwflagsandattributes : DWORD, htemplatefile : HANDLE) -> HANDLE);
windows_core::link!("kernel32.dll" "system" fn CreateNamedPipeW(lpname : windows_core::PCWSTR, dwopenmode : DWORD, dwpipemode : DWORD, nmaxinstances : DWORD, noutbuffersize : DWORD, ninbuffersize : DWORD, ndefaulttimeout : DWORD, lpsecurityattributes : LPSECURITY_ATTRIBUTES) -> HANDLE);
windows_core::link!("kernel32.dll" "system" fn GetLastError() -> DWORD);
windows_core::link!("kernel32.dll" "system" fn GetOverlappedResult(hfile : HANDLE, lpoverlapped : LPOVERLAPPED, lpnumberofbytestransferred : LPDWORD, bwait : windows_core::BOOL) -> windows_core::BOOL);
windows_core::link!("kernel32.dll" "system" fn ReadFile(hfile : HANDLE, lpbuffer : LPVOID, nnumberofbytestoread : DWORD, lpnumberofbytesread : LPDWORD, lpoverlapped : LPOVERLAPPED) -> windows_core::BOOL);
windows_core::link!("kernel32.dll" "system" fn WriteFile(hfile : HANDLE, lpbuffer : LPCVOID, nnumberofbytestowrite : DWORD, lpnumberofbyteswritten : LPDWORD, lpoverlapped : LPOVERLAPPED) -> windows_core::BOOL);
pub type DWORD = u32;
pub const ERROR_IO_PENDING: i32 = 997;
pub const ERROR_PIPE_BUSY: i32 = 231;
pub const ERROR_PIPE_CONNECTED: i32 = 535;
pub type HANDLE = *mut core::ffi::c_void;
pub type LPCVOID = *const core::ffi::c_void;
pub type LPDWORD = *mut u32;
pub type LPOVERLAPPED = *mut OVERLAPPED;
pub type LPSECURITY_ATTRIBUTES = *mut SECURITY_ATTRIBUTES;
pub type LPVOID = *mut core::ffi::c_void;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OVERLAPPED {
    pub Internal: ULONG_PTR,
    pub InternalHigh: ULONG_PTR,
    pub Anonymous: OVERLAPPED_0,
    pub hEvent: HANDLE,
}
impl Default for OVERLAPPED {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub union OVERLAPPED_0 {
    pub Anonymous: OVERLAPPED_0_0,
    pub Pointer: PVOID,
}
impl Default for OVERLAPPED_0 {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct OVERLAPPED_0_0 {
    pub Offset: DWORD,
    pub OffsetHigh: DWORD,
}
pub type PVOID = *mut core::ffi::c_void;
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
pub type ULONG_PTR = usize;
