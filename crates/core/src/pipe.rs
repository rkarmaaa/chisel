//! A duplex named pipe carrying one JSON message per line.
//!
//! Overlapped I/O lets one thread wait for input while another writes.

use crate::bindings::*;
use std::io;
use windows_core::HSTRING;

const PIPE_ACCESS_DUPLEX: u32 = 3;
const FILE_FLAG_OVERLAPPED: u32 = 0x4000_0000;
const FILE_FLAG_FIRST_PIPE_INSTANCE: u32 = 0x0008_0000;
const PIPE_REJECT_REMOTE_CLIENTS: u32 = 8;
const GENERIC_READ_WRITE: u32 = 0xC000_0000;
const OPEN_EXISTING: u32 = 3;
const MAX_MESSAGE: usize = 16 << 20;

pub struct Pipe(HANDLE);

// SAFETY: a pipe handle can be used from any thread; every call has its own OVERLAPPED.
unsafe impl Send for Pipe {}
unsafe impl Sync for Pipe {}

impl Drop for Pipe {
    fn drop(&mut self) {
        unsafe { _ = CloseHandle(self.0) };
    }
}

struct Event(HANDLE);

impl Drop for Event {
    fn drop(&mut self) {
        unsafe { _ = CloseHandle(self.0) };
    }
}

fn path(name: &str) -> HSTRING {
    HSTRING::from(format!(r"\\.\pipe\{name}"))
}

fn is_invalid(h: HANDLE) -> bool {
    h.is_null() || h as isize == -1
}

impl Pipe {
    /// Waits for one client. Fails if another process already owns the name.
    pub fn accept(name: &str) -> io::Result<Self> {
        let h = unsafe {
            CreateNamedPipeW(
                windows_core::PCWSTR(path(name).as_ptr()),
                PIPE_ACCESS_DUPLEX | FILE_FLAG_OVERLAPPED | FILE_FLAG_FIRST_PIPE_INSTANCE,
                PIPE_REJECT_REMOTE_CLIENTS,
                1,
                64 << 10,
                64 << 10,
                0,
                std::ptr::null_mut(),
            )
        };
        if is_invalid(h) {
            return Err(io::Error::last_os_error());
        }
        let pipe = Self(h);
        match pipe.overlapped(|o| unsafe { ConnectNamedPipe(h, o) }.as_bool()) {
            Err(e) if e.raw_os_error() == Some(ERROR_PIPE_CONNECTED) => Ok(pipe),
            Err(e) => Err(e),
            Ok(_) => Ok(pipe),
        }
    }

    pub fn connect(name: &str) -> io::Result<Self> {
        let h = unsafe {
            CreateFileW(
                windows_core::PCWSTR(path(name).as_ptr()),
                GENERIC_READ_WRITE,
                0,
                std::ptr::null_mut(),
                OPEN_EXISTING,
                FILE_FLAG_OVERLAPPED,
                std::ptr::null_mut(),
            )
        };
        if is_invalid(h) { Err(io::Error::last_os_error()) } else { Ok(Self(h)) }
    }

    fn overlapped(&self, start: impl FnOnce(LPOVERLAPPED) -> bool) -> io::Result<usize> {
        unsafe {
            let event = Event(CreateEventW(std::ptr::null_mut(), true.into(), false.into(), windows_core::PCWSTR::null()));
            if event.0.is_null() {
                return Err(io::Error::last_os_error());
            }
            let mut o = OVERLAPPED { hEvent: event.0, ..Default::default() };
            if !start(&mut o) {
                let e = GetLastError();
                if e != ERROR_IO_PENDING as u32 {
                    return Err(io::Error::from_raw_os_error(e as i32));
                }
            }
            let mut n = 0;
            if GetOverlappedResult(self.0, &mut o, &mut n, true.into()).as_bool() {
                Ok(n as usize)
            } else {
                Err(io::Error::last_os_error())
            }
        }
    }

    fn read(&self, buf: &mut [u8]) -> io::Result<usize> {
        self.overlapped(|o| {
            unsafe { ReadFile(self.0, buf.as_mut_ptr().cast(), buf.len() as u32, std::ptr::null_mut(), o) }.as_bool()
        })
    }

    pub fn send(&self, line: &str) -> io::Result<()> {
        let mut data = Vec::with_capacity(line.len() + 1);
        data.extend_from_slice(line.as_bytes());
        data.push(b'\n');
        let mut rest = &data[..];
        while !rest.is_empty() {
            let n = self.overlapped(|o| {
                unsafe { WriteFile(self.0, rest.as_ptr().cast(), rest.len() as u32, std::ptr::null_mut(), o) }.as_bool()
            })?;
            rest = &rest[n..];
        }
        Ok(())
    }

    /// Calls `on_line` for every message until the other side goes away.
    pub fn read_lines(&self, mut on_line: impl FnMut(&str)) -> io::Result<()> {
        let mut pending = Vec::new();
        let mut buf = vec![0u8; 16 << 10];
        loop {
            let n = self.read(&mut buf)?;
            if n == 0 {
                return Ok(());
            }
            pending.extend_from_slice(&buf[..n]);
            while let Some(end) = pending.iter().position(|b| *b == b'\n') {
                if let Ok(line) = std::str::from_utf8(&pending[..end]) {
                    on_line(line);
                }
                pending.drain(..=end);
            }
            if pending.len() > MAX_MESSAGE {
                return Err(io::ErrorKind::InvalidData.into());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    #[test]
    fn both_sides_can_talk_at_once() {
        let name = format!("chisel-test-{}", std::process::id());
        let server_name = name.clone();
        std::thread::spawn(move || {
            let p = Pipe::accept(&server_name).unwrap();
            _ = p.read_lines(|l| p.send(&format!("re:{l}")).unwrap());
        });
        let client = loop {
            match Pipe::connect(&name) {
                Ok(p) => break Arc::new(p),
                Err(_) => std::thread::sleep(std::time::Duration::from_millis(5)),
            }
        };
        // The reader is already waiting while the main thread writes.
        let reader = client.clone();
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            _ = reader.read_lines(|l| _ = tx.send(l.to_string()));
        });
        let big = "x".repeat(200_000);
        client.send("ciao è").unwrap();
        client.send(&big).unwrap();
        assert_eq!(rx.recv().unwrap(), "re:ciao è");
        assert_eq!(rx.recv().unwrap().len(), big.len() + 3);
    }
}
