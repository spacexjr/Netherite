//! Minimal native stand-in for the MSVC C++ standard library `std::locale`
//! core objects.
//!
//! `Minecraft.Windows.exe` imports the MSVC STL from the system
//! `MSVCP140.dll`, which is **not** shipped with the game (see
//! `analysis/imports/Minecraft.Windows.exe.imports.txt` and
//! `docs/limitations.md`). The original archive therefore cannot be executed
//! natively, and the locale/iostream entry points must be reconstructed.
//!
//! The first thing the game's own startup code does is call
//! `std::locale::_Init` and then dereference the returned `_Locimp*`
//! (`Minecraft.Windows.exe` image offset `0x1ffbc0`, fault observed at
//! `0x200c35`). A stub that returned the integer `1` produced an invalid
//! pointer and crashed on `cmp 0x18(%rax),%r14`. This module provides a
//! correctly shaped, zero-facet `_Locimp` singleton so those pointers are
//! always valid. Facets are added incrementally as the code paths are
//! reconstructed; none are fabricated here.
//!
//! Layout evidence: the disassembly reads the facet vector at `+0x10`, the
//! facet count at `+0x18`, and a `bool` at `+0x24` from the `_Locimp*`
//! (`analysis/reports/entry-execution.md`).
//!
//! provenance: reimplemented — evidence: `analysis/reports/entry-execution.md`
//! and `analysis/imports/Minecraft.Windows.exe.imports.txt`.

#![allow(clippy::not_unsafe_ptr_arg_deref)]

use std::sync::OnceLock;

/// Virtual table shared by the `_Facet_base` subobjects we hand out.
///
/// `std::_Facet_base` declares three virtuals in declaration order:
/// `_Incref`, `_Decref`, `~_Facet_base`. The exact bodies are only reached if
/// the reconstructed facets are used; for the empty singleton they are no-ops.
#[repr(C)]
pub struct FacetBaseVtbl {
    incref: unsafe extern "win64" fn(*mut u8),
    decref: unsafe extern "win64" fn(*mut u8) -> *mut u8,
    destroy: unsafe extern "win64" fn(*mut u8),
}

unsafe extern "win64" fn facet_incref(_this: *mut u8) {}

unsafe extern "win64" fn facet_decref(_this: *mut u8) -> *mut u8 {
    std::ptr::null_mut()
}

unsafe extern "win64" fn facet_destroy(_this: *mut u8) {}

static FACET_VTBL: FacetBaseVtbl = FacetBaseVtbl {
    incref: facet_incref,
    decref: facet_decref,
    destroy: facet_destroy,
};

/// `std::_Locimp` as observed in the game's disassembly.
///
/// ```text
/// +0x00  _Facet_base vptr      (first word of every MSVC polymorphic class)
/// +0x08  facet::_Myrefs (long)
/// +0x10  facet** _Fp           (facet vector)
/// +0x18  size_t _Nfacets
/// +0x20  int    _Cat
/// +0x24  bool   _Global
/// ```
#[repr(C)]
struct Locimp {
    vtable: *const FacetBaseVtbl,
    myrefs: i32,
    _pad0: i32,
    fp: *mut *mut u8,
    nfacets: usize,
    cat: i32,
    global: u8,
    _pad1: [u8; 3],
}

/// Classic-locale facet vector with no entries. Kept alive for the lifetime
/// of the process; `fp` points at its (empty) storage.
static mut EMPTY_FACETS: [*mut u8; 1] = [std::ptr::null_mut(); 1];

/// Bytes reserved for the singleton `_Locimp`.
///
/// The real MSVC `_Locimp` is larger than the fields the current code paths
/// touch: the game reads `+0x28` (a `_Yarn`-style string pointer) before any
/// facet exists. Allocating a generously sized, fully zeroed block means those
/// not-yet-modelled fields read as zero instead of uninitialized heap, which
/// previously produced a garbage pointer and a `strlen` fault.
const LOCIMP_ALLOC: usize = 0x100;

fn global_locimp() -> *mut Locimp {
    static PTR: OnceLock<usize> = OnceLock::new();
    let addr = *PTR.get_or_init(|| {
        // SAFETY: `Box::into_raw` leaks the allocation deliberately: the MSVC
        // runtime treats the global `_Locimp` as a process-lifetime singleton.
        let mut storage = vec![0u8; LOCIMP_ALLOC].into_boxed_slice();
        let base = storage.as_mut_ptr() as *mut Locimp;
        // SAFETY: `storage` is at least `LOCIMP_ALLOC` bytes, which is larger
        // than `Locimp`; the writes stay inside the allocation.
        unsafe {
            (*base).vtable = &FACET_VTBL;
            (*base).myrefs = 1;
            (*base).fp = std::ptr::addr_of_mut!(EMPTY_FACETS) as *mut *mut u8;
            (*base).nfacets = 0;
            (*base).cat = 0;
            (*base).global = 1;
        }
        let raw = Box::into_raw(storage) as *mut u8;
        raw as usize
    });
    addr as *mut Locimp
}

/// `static _Locimp* std::locale::_Init(bool)`
///
/// Returns the process-lifetime classic locale. The `bool` argument only
/// selects whether facets should be created eagerly; this reconstruction
/// creates none yet, so both values return the same singleton.
pub extern "win64" fn init_locale(_existing: u8) -> *mut u8 {
    global_locimp() as *mut u8
}

/// `static _Locimp* std::locale::_Getgloballocale()`
pub extern "win64" fn get_global_locale() -> *mut u8 {
    global_locimp() as *mut u8
}

/// Allocation size of a `_Locimp`, exposed for ABI tests.
pub const LOCIMP_SIZE: usize = std::mem::size_of::<Locimp>();

/// Generic virtual table for placeholder facets created by [`getcat_generic`].
///
/// The real facet classes (`ctype`, `codecvt`, `time_get`, `time_put`) declare
/// their own virtuals after the three `_Facet_base` ones. Calls to those
/// virtuals are not exercised yet on the observed path; returning a zero-filled
/// table keeps the vtable pointer valid and every slot callable instead of
/// dereferencing null.
const GENERIC_VTBL_LEN: usize = 16;

unsafe extern "win64" fn generic_vmethod() -> usize {
    0
}

fn generic_vtbl() -> *const usize {
    use std::sync::LazyLock;
    static TABLE: LazyLock<[usize; GENERIC_VTBL_LEN]> = LazyLock::new(|| {
        let mut table = [generic_vmethod as *const () as usize; GENERIC_VTBL_LEN];
        // First three slots are `_Incref`, `_Decref`, `~_Facet_base`.
        table[0] = facet_incref as *const () as usize;
        table[1] = facet_decref as *const () as usize;
        table[2] = facet_destroy as *const () as usize;
        table
    });
    TABLE.as_ptr()
}

/// Bytes reserved for a placeholder facet; larger than any facet layout the
/// current code paths touch, so unmodelled fields read as zero.
const FACET_ALLOC: usize = 0x100;

fn alloc_facet() -> *mut u8 {
    let mut storage = vec![0u8; FACET_ALLOC].into_boxed_slice();
    let base = storage.as_mut_ptr();
    // SAFETY: `storage` is `FACET_ALLOC` bytes; the vtable pointer fits.
    unsafe {
        std::ptr::write_unaligned(base as *mut usize, generic_vtbl() as usize);
    }
    Box::into_raw(storage) as *mut u8
}

/// Shared body for `std::locale` facet `_Getcat` factories.
///
/// `static size_t _Getcat(const facet** _Ppf, const locale* _Ploc)` writes the
/// freshly created facet through `_Ppf` and returns its id. The observed caller
/// (`Minecraft.Windows.exe` image offset `0x1ffdd0`) checks the return against
/// `SIZE_MAX` and then dereferences the value written to `_Ppf`; a stub that
/// only returned a value left `_Ppf` null and crashed.
///
/// provenance: reimplemented — evidence: `analysis/reports/entry-execution.md`.
pub extern "win64" fn getcat_generic(pfacet: *mut *mut u8, _ploc: *mut u8) -> usize {
    if !pfacet.is_null() {
        // SAFETY: the caller passes a valid out-parameter per the MSVC ABI.
        unsafe {
            *pfacet = alloc_facet();
        }
    }
    1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locimp_layout_matches_disassembly_offsets() {
        // The disassembly reads the facet vector, count and global bool at
        // these offsets; a layout regression here would reintroduce the crash.
        assert_eq!(std::mem::offset_of!(Locimp, fp), 0x10);
        assert_eq!(std::mem::offset_of!(Locimp, nfacets), 0x18);
        assert_eq!(std::mem::offset_of!(Locimp, global), 0x24);
        assert_eq!(LOCIMP_SIZE, 0x28);
    }

    #[test]
    fn init_returns_the_same_singleton() {
        assert_eq!(init_locale(0), get_global_locale());
        assert!(!init_locale(1).is_null());
    }

    #[test]
    fn singleton_has_vtable_and_no_facets() {
        let p = get_global_locale() as *mut Locimp;
        // SAFETY: `p` points at the leaked singleton.
        unsafe {
            assert_eq!((*p).vtable, &FACET_VTBL as *const _);
            assert_eq!((*p).nfacets, 0);
        }
    }
}
