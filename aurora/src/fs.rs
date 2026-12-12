//! Files on the SD card ("sdmc:/..." or "/...") and in the app's romfs ("romfs:/...").

use crate::{Result, String, Vec, c_call, c_text, format, sys};
use core::ffi::{c_long, c_void};

/// Whether the SD card can be used.
pub fn available() -> bool {
    unsafe { sys::fs_available() }
}

/// The whole file.
pub fn read(path: &str) -> Result<Vec<u8>> {
    let p = c_text(path);
    let mut n = 0usize;
    let data = c_call(|| format!("cannot read {path}"), || {
        let d = unsafe { sys::fs_read_file(p.as_ptr().cast(), &mut n) };
        (!d.is_null()).then_some(d)
    })?;
    let v = unsafe { core::slice::from_raw_parts(data as *const u8, n) }.to_vec();
    unsafe { sys::free(data) };
    Ok(v)
}

/// The whole file as text (anything that isn't UTF-8 becomes U+FFFD).
pub fn read_to_string(path: &str) -> Result<String> {
    read(path).map(|v| String::from_utf8(v).unwrap_or_else(|e| String::from_utf8_lossy(e.as_bytes()).into_owned()))
}

/// Writes `data` as the whole file, replacing it.
pub fn write(path: &str, data: impl AsRef<[u8]>) -> Result<()> {
    let (p, d) = (c_text(path), data.as_ref());
    c_call(|| format!("cannot write {path}"), || unsafe { sys::fs_write_file(p.as_ptr().cast(), d.as_ptr().cast(), d.len()) }.then_some(()))
}

pub fn exists(path: &str) -> bool {
    let p = c_text(path);
    unsafe { sys::fs_exists(p.as_ptr().cast()) }
}

pub fn is_dir(path: &str) -> bool {
    let p = c_text(path);
    unsafe { sys::fs_is_dir(p.as_ptr().cast()) }
}

/// Makes a folder, and any missing folders above it.
pub fn create_dir(path: &str) -> Result<()> {
    let p = c_text(path);
    c_call(|| format!("cannot make {path}"), || unsafe { sys::fs_mkdir(p.as_ptr().cast()) }.then_some(()))
}

pub fn remove_file(path: &str) -> Result<()> {
    let p = c_text(path);
    c_call(|| format!("cannot remove {path}"), || (unsafe { sys::remove(p.as_ptr().cast()) } == 0).then_some(()))
}

/// Removes an empty folder.
pub fn remove_dir(path: &str) -> Result<()> {
    let p = c_text(path);
    c_call(|| format!("cannot remove {path}"), || (unsafe { sys::rmdir(p.as_ptr().cast()) } == 0).then_some(()))
}

pub fn rename(from: &str, to: &str) -> Result<()> {
    let (f, t) = (c_text(from), c_text(to));
    c_call(|| format!("cannot rename {from}"), || (unsafe { sys::rename(f.as_ptr().cast(), t.as_ptr().cast()) } == 0).then_some(()))
}

/// One thing in a folder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DirEntry {
    pub name: String,
    /// Bytes; 0 for a folder.
    pub size: u32,
    pub is_dir: bool,
}

/// The things in a folder, without "." and "..".
pub fn read_dir(path: &str) -> Result<ReadDir> {
    let p = c_text(path);
    c_call(|| format!("cannot open {path}"), || {
        let d = unsafe { sys::fs_dir_open(p.as_ptr().cast()) };
        (!d.is_null()).then(|| ReadDir(d))
    })
}

pub struct ReadDir(*mut sys::FsDir);

impl Iterator for ReadDir {
    type Item = DirEntry;
    fn next(&mut self) -> Option<DirEntry> {
        let mut e = sys::FsEntry { name: [0; sys::FS_NAME_MAX], size: 0, is_dir: false };
        if !unsafe { sys::fs_dir_read(self.0, &mut e) } {
            return None;
        }
        let n = e.name.iter().position(|&b| b == 0).unwrap_or(e.name.len());
        Some(DirEntry { name: String::from_utf8_lossy(&e.name[..n]).into_owned(), size: e.size, is_dir: e.is_dir })
    }
}

impl Drop for ReadDir {
    fn drop(&mut self) {
        unsafe { sys::fs_dir_close(self.0) }
    }
}

/// Where to move to in a file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SeekFrom {
    Start(u32),
    End(i32),
    Current(i32),
}

/// An open file, for reading or writing a piece at a time. Closed when dropped.
pub struct File(*mut sys::FILE);

impl File {
    fn open_mode(path: &str, mode: &core::ffi::CStr) -> Result<File> {
        let p = c_text(path);
        c_call(|| format!("cannot open {path}"), || {
            let f = unsafe { sys::fopen(p.as_ptr().cast(), mode.as_ptr()) };
            (!f.is_null()).then_some(File(f))
        })
    }
    /// For reading.
    pub fn open(path: &str) -> Result<File> {
        Self::open_mode(path, c"rb")
    }
    /// For writing, emptied first; made if it isn't there.
    pub fn create(path: &str) -> Result<File> {
        Self::open_mode(path, c"wb")
    }
    /// For writing at the end; made if it isn't there.
    pub fn append(path: &str) -> Result<File> {
        Self::open_mode(path, c"ab")
    }
    /// Reads up to `buf.len()` bytes; 0 at the end.
    pub fn read(&mut self, buf: &mut [u8]) -> Result<usize> {
        c_call(|| "cannot read the file".into(), || {
            let n = unsafe { sys::fread(buf.as_mut_ptr().cast(), 1, buf.len(), self.0) };
            (n > 0 || unsafe { sys::ferror(self.0) } == 0).then_some(n)
        })
    }
    /// Reads from here to the end.
    pub fn read_to_end(&mut self, out: &mut Vec<u8>) -> Result<usize> {
        let start = out.len();
        let mut buf = [0u8; 4096];
        loop {
            match self.read(&mut buf)? {
                0 => return Ok(out.len() - start),
                n => out.extend_from_slice(&buf[..n]),
            }
        }
    }
    pub fn write_all(&mut self, data: &[u8]) -> Result<()> {
        c_call(|| "cannot write the file".into(), || {
            (unsafe { sys::fwrite(data.as_ptr() as *const c_void, 1, data.len(), self.0) } == data.len()).then_some(())
        })
    }
    /// Moves; returns the new position from the start.
    pub fn seek(&mut self, to: SeekFrom) -> Result<u32> {
        let (off, whence) = match to {
            SeekFrom::Start(n) => (n as c_long, sys::SEEK_SET),
            SeekFrom::End(n) => (n as c_long, sys::SEEK_END),
            SeekFrom::Current(n) => (n as c_long, sys::SEEK_CUR),
        };
        c_call(|| "cannot seek in the file".into(), || {
            (unsafe { sys::fseek(self.0, off, whence) } == 0).then(|| unsafe { sys::ftell(self.0) } as u32)
        })
    }
    /// Writes out what is buffered.
    pub fn flush(&mut self) -> Result<()> {
        c_call(|| "cannot write the file".into(), || (unsafe { sys::fflush(self.0) } == 0).then_some(()))
    }
}

impl core::fmt::Write for File {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        self.write_all(s.as_bytes()).map_err(|_| core::fmt::Error)
    }
}

impl Drop for File {
    fn drop(&mut self) {
        unsafe { sys::fclose(self.0) };
    }
}
