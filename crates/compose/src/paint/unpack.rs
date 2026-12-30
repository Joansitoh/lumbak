//! What the build packed inside the program (`pack.rs`), as it was.
use windows::Win32::Storage::Compression::{COMPRESS_ALGORITHM_LZMS, CloseDecompressor, CreateDecompressor, DECOMPRESSOR_HANDLE, Decompress};
use windows::core::Result;

pub fn unpack(packed: &[u8]) -> Result<Vec<u8>> {
    let (mut handle, mut long) = (DECOMPRESSOR_HANDLE::default(), 0);
    unsafe {
        CreateDecompressor(COMPRESS_ALGORITHM_LZMS, None, &mut handle)?;
        // (With no room for it, it fails and says how much it takes.)
        _ = Decompress(handle, Some(packed.as_ptr().cast()), packed.len(), None, 0, Some(&mut long));
        let mut out = vec![0u8; long];
        let done = Decompress(handle, Some(packed.as_ptr().cast()), packed.len(), Some(out.as_mut_ptr().cast()), long, Some(&mut long));
        _ = CloseDecompressor(handle);
        done.map(|()| out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_font_comes_out_as_it_went_in() -> Result<()> {
        assert!(unpack(include_bytes!(concat!(env!("OUT_DIR"), "/inter.lzms")))? == include_bytes!("../../../../assets/inter/Inter.ttf"));
        assert!(unpack(b"not packed").is_err());
        Ok(())
    }
}
