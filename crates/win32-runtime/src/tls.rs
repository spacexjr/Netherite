//! Static TLS for the loaded PE module.
//!
//! The PE has an `IMAGE_TLS_DIRECTORY`: an initial data template, optional
//! zero-fill, a `_tls_index` variable and a callback array. When Win64 code
//! reads `gs:[0x58]` (TEB.ThreadLocalStoragePointer) it expects an array of
//! per-module TLS blocks indexed by `_tls_index`.
//!
//! This module builds the block for the single loaded image (index 0), copies
//! the template, installs the pointer in the TEB, writes the index variable and
//! runs the TLS callbacks with `DLL_PROCESS_ATTACH`, in that order, the way the
//! Windows loader does before the entry point.
//!
//! The block and slot array are leaked on purpose: the image keeps using them
//! for the process lifetime.
//!
//! provenance: reconstructed — evidence: `IMAGE_TLS_DIRECTORY` from the target
//! (`StartRaw 0x153739000`, `EndRaw 0x15373bd50`, zero fill 0,
//! `AddressOfIndex 0x1528767c8`, two callbacks).

use std::ffi::c_void;
use std::io;
use std::sync::atomic::{AtomicU64, Ordering};

static TLS_SLOTS_PTR: AtomicU64 = AtomicU64::new(0);

/// `DLL_PROCESS_ATTACH`.
pub const DLL_PROCESS_ATTACH: u32 = 1;

/// Absolute address of the process-wide TLS slots array (index 0).
///
/// Worker threads need to point their `TEB.ThreadLocalStoragePointer` at
/// this array so `gs:[0x58]` resolves to the same TLS block as the main
/// thread. Returns 0 until `install` has run.
pub fn slots_ptr() -> u64 {
    TLS_SLOTS_PTR.load(Ordering::Acquire)
}

/// `PIMAGE_TLS_CALLBACK`.
type TlsCallback = unsafe extern "win64" fn(*mut c_void, u32, *mut c_void);

/// Build the TLS block: template bytes followed by `zero_fill` zeroed bytes.
fn build_block(initial: &[u8], zero_fill: usize) -> io::Result<Vec<u8>> {
    let total = initial
        .len()
        .checked_add(zero_fill)
        .ok_or_else(|| io::Error::other("TLS block size overflow"))?;
    let mut block = vec![0u8; total];
    block[..initial.len()].copy_from_slice(initial);
    Ok(block)
}

/// Install the TLS block and run the process-attach callbacks.
///
/// `index_address` is the absolute address of `_tls_index` (already relocated),
/// when the directory provides one.
pub fn install(
    image_base: u64,
    initial: &[u8],
    zero_fill: usize,
    index_address: Option<u64>,
    callbacks: &[u64],
) -> io::Result<()> {
    let block: &'static mut [u8] = Box::leak(build_block(initial, zero_fill)?.into_boxed_slice());

    // One module is loaded, so its TLS index is 0.
    let slots: &'static mut [*mut u8] = Box::leak(vec![block.as_mut_ptr()].into_boxed_slice());
    TLS_SLOTS_PTR.store(slots.as_mut_ptr() as u64, Ordering::Release);
    if !crate::teb::set_thread_local_storage_pointer(slots.as_mut_ptr() as u64) {
        return Err(io::Error::other("TEB is not installed"));
    }
    if let Some(address) = index_address {
        // SAFETY: the TLS directory points at the image's writable
        // `_tls_index` (a DWORD); writing the assigned index is the loader's
        // job and that is exactly what this does.
        unsafe { (address as *mut u32).write_unaligned(0) };
    }

    for &callback in callbacks {
        // SAFETY: callbacks are RVAs resolved by the loader to functions of
        // this image, called with the documented TLS signature.
        let callback: TlsCallback = unsafe { std::mem::transmute(callback) };
        unsafe {
            callback(
                image_base as *mut c_void,
                DLL_PROCESS_ATTACH,
                std::ptr::null_mut(),
            );
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn block_copies_template_and_zero_fills() {
        let block = build_block(&[1, 2, 3, 4], 4).expect("block");
        assert_eq!(block, vec![1, 2, 3, 4, 0, 0, 0, 0]);
    }

    #[test]
    fn block_rejects_overflow() {
        assert!(build_block(&[1], usize::MAX).is_err());
    }

    #[test]
    fn install_without_teb_fails_explicitly() {
        // The TEB is installed only by `teb::install`, which this test does not
        // call: installation must fail instead of pretending success.
        if crate::teb::teb_address() == 0 {
            let error = install(0x1_4000_0000, &[0; 4], 0, None, &[]).unwrap_err();
            assert_eq!(error.kind(), io::ErrorKind::Other);
        }
    }
}
