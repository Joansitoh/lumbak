//! For the build scripts: what goes inside the program is packed with Windows' own LZMS, and `lumbak_compose::unpack` gives it back.
use std::ffi::c_void;

#[link(name = "cabinet", kind = "raw-dylib")]
unsafe extern "system" {
    fn CreateCompressor(algorithm: u32, routines: *const c_void, handle: *mut *mut c_void) -> i32;
    fn Compress(handle: *mut c_void, data: *const u8, long: usize, out: *mut u8, room: usize, wrote: *mut usize) -> i32;
    fn CloseCompressor(handle: *mut c_void) -> i32;
}

const LZMS: u32 = 5;

pub fn pack(data: &[u8]) -> Vec<u8> {
    // (What can't be packed takes a little more than it did.)
    let (mut handle, mut out, mut wrote) = (std::ptr::null_mut(), vec![0; data.len() + 65_536], 0);
    let done = unsafe {
        CreateCompressor(LZMS, std::ptr::null(), &mut handle) != 0
            && Compress(handle, data.as_ptr(), data.len(), out.as_mut_ptr(), out.len(), &mut wrote) != 0
            && CloseCompressor(handle) != 0
    };
    assert!(done, "Windows packs it");
    out.truncate(wrote);
    out
}
