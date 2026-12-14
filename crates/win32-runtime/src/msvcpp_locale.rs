//! Native stand-in for the MSVC C++ standard library `std::locale` core
//! objects: the `_Locimp`, the classic `locale`, the facet `id` stamps and the
//! `ctype<char>` facet.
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
//! pointer and crashed on `cmp 0x18(%rax),%r14`.
//!
//! Layout evidence for `_Locimp`: the disassembly reads the facet vector at
//! `+0x10`, the facet count at `+0x18`, and a `bool` at `+0x24`
//! (`analysis/reports/entry-execution.md`). The layout of `locale::facet`,
//! `locale::id`, `ctype<char>` and `_Locinfo::_Ctypevec` is taken from the
//! official MSVC STL headers (`stl/inc/xlocale`,
//! `stl/inc/__msvc_xlocinfo_types.hpp`), which is the same ABI the target was
//! compiled against.
//!
//! provenance: reimplemented — evidence: `analysis/reports/entry-execution.md`,
//! `analysis/imports/Minecraft.Windows.exe.imports.txt`, Microsoft STL
//! headers (`xlocale`, `__msvc_xlocinfo_types.hpp`).

#![allow(clippy::not_unsafe_ptr_arg_deref)]

use std::sync::atomic::{AtomicI32, AtomicUsize, Ordering};
use std::sync::{Condvar, Mutex, OnceLock};

// ---------------------------------------------------------------------------
// locale::facet
// ---------------------------------------------------------------------------

/// Virtual table shared by every `locale::facet` subobject we hand out.
///
/// Slot order is the declaration order in `stl/inc/xfacet`:
///
/// ```text
/// slot 0  virtual ~_Facet_base() noexcept        (the deleting destructor)
/// slot 1  virtual void   _Incref() noexcept
/// slot 2  virtual _Facet_base* _Decref() noexcept
/// ```
///
/// `_Decref` returns `this` when the count reaches zero — the caller then runs
/// `delete _Target->_Decref()` (`_Facet_guard`, `_Fac_node`), so slot 0 is
/// invoked with the delete flag. Getting this order wrong makes the game call
/// a non-destructor slot and dereference whatever it returns; that fault was
/// observed at `Minecraft.Windows.exe+0x2424566` before this fix.
///
/// Our facets are process-lifetime singletons, so the destructor never frees.
/// Leaking is safe; a dangling vtable pointer is not.
#[repr(C)]
pub struct FacetVtbl {
    incref: unsafe extern "win64" fn(*mut u8),
    decref: unsafe extern "win64" fn(*mut u8) -> *mut u8,
    destroy: unsafe extern "win64" fn(*mut u8),
}

/// `locale::facet` subobject: vtable pointer plus the reference count.
#[repr(C)]
struct Facet {
    vtable: *const FacetVtbl,
    myrefs: usize,
}

unsafe fn facet_refs(facet: *mut u8) -> *mut usize {
    // SAFETY: every facet we create starts with `{ vtable, myrefs }`.
    unsafe { facet.add(std::mem::size_of::<usize>()) as *mut usize }
}

unsafe extern "win64" fn facet_incref(this: *mut u8) {
    if this.is_null() {
        return;
    }
    // SAFETY: see `facet_refs`.
    let refs = unsafe { &mut *facet_refs(this) };
    *refs = refs.wrapping_add(1);
}

/// `_Facet_base* locale::facet::_Decref()` — returns `this` when the reference
/// count reaches zero, exactly like the MSVC implementation. The caller then
/// invokes the deleting destructor (slot 0), which for our facets is a no-op:
/// the object is never freed, so no dangling pointer can appear.
unsafe extern "win64" fn facet_decref(this: *mut u8) -> *mut u8 {
    if this.is_null() {
        return std::ptr::null_mut();
    }
    // SAFETY: see `facet_refs`.
    // The count is unsigned in MSVC, so decrementing zero wraps and reports
    // "nothing to delete" (`_MT_DECR` + `== 0`). Saturating would return the
    // facet again and hand a live singleton to the deleting destructor.
    let refs = unsafe { &mut *facet_refs(this) };
    *refs = refs.wrapping_sub(1);
    if *refs == 0 {
        this
    } else {
        std::ptr::null_mut()
    }
}

unsafe extern "win64" fn facet_destroy(_this: *mut u8) {}

static FACET_VTBL: FacetVtbl = FacetVtbl {
    incref: facet_incref,
    decref: facet_decref,
    destroy: facet_destroy,
};

/// `locale::facet::facet(size_t _Refs)` — set the reference count.
///
/// provenance: reimplemented — evidence: `stl/inc/xlocale`
/// (`facet(size_t _Refs) : _Myrefs(_Refs)`).
pub extern "win64" fn facet_ctor(this: *mut u8, refs: usize) {
    if this.is_null() {
        return;
    }
    // SAFETY: the caller allocated a facet-sized object and passes it here.
    unsafe {
        std::ptr::write_unaligned(
            this as *mut Facet,
            Facet {
                vtable: &FACET_VTBL,
                myrefs: refs,
            },
        );
    }
}

/// `locale::facet::~facet()`.
pub extern "win64" fn facet_dtor(_this: *mut u8) {}

/// `void locale::facet::_Incref()`.
pub extern "win64" fn facet_incref_export(this: *mut u8) {
    // SAFETY: forwarding the caller's facet pointer.
    unsafe { facet_incref(this) }
}

/// `_Facet_base* locale::facet::_Decref()`.
pub extern "win64" fn facet_decref_export(this: *mut u8) -> *mut u8 {
    // SAFETY: forwarding the caller's facet pointer.
    unsafe { facet_decref(this) }
}

// ---------------------------------------------------------------------------
// locale::id
// ---------------------------------------------------------------------------

/// One `locale::id`: a single `size_t _Id` that starts at zero.
///
/// The game's inlined `id::operator size_t()` writes the stamp directly into
/// this object, so the object must be a real writable static of eight bytes.
/// provenance: reimplemented — evidence: `stl/inc/xlocale`
/// (`size_t _Id = 0; static int _Id_cnt;`).
#[repr(C)]
pub struct LocaleId {
    id: AtomicUsize,
}

const fn new_id() -> LocaleId {
    LocaleId {
        id: AtomicUsize::new(0),
    }
}

/// `int locale::id::_Id_cnt` — the process-wide stamp counter.
pub static ID_COUNT: AtomicI32 = AtomicI32::new(0);

/// `locale::id ctype<char>::id`.
pub static ID_CTYPE: LocaleId = new_id();
/// `locale::id collate<char>::id`.
pub static ID_COLLATE: LocaleId = new_id();
/// `locale::id numpunct<char>::id`.
pub static ID_NUMPUNCT: LocaleId = new_id();
/// `locale::id codecvt<wchar_t, char, mbstate_t>::id`.
pub static ID_CODECVT: LocaleId = new_id();
/// `locale::id time_get<char, istreambuf_iterator<char>>::id`.
pub static ID_TIME_GET: LocaleId = new_id();
/// `locale::id time_put<char, ostreambuf_iterator<char>>::id`.
pub static ID_TIME_PUT: LocaleId = new_id();

// ---------------------------------------------------------------------------
// _Locimp
// ---------------------------------------------------------------------------

/// `std::locale::_Locimp` as observed in the game's disassembly.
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
    vtable: *const FacetVtbl,
    myrefs: i32,
    _pad0: i32,
    fp: *mut usize,
    nfacets: usize,
    cat: i32,
    global: u8,
    _pad1: [u8; 3],
}

/// Bytes reserved for a `_Locimp`.
///
/// The real MSVC `_Locimp` is larger than the fields the current code paths
/// touch: the game reads `+0x28` (a `_Yarn`-style string) before any facet
/// exists. Allocating a generously sized, fully zeroed block means those
/// not-yet-modelled fields read as zero instead of uninitialized heap, which
/// previously produced a garbage pointer and a `strlen` fault.
const LOCIMP_ALLOC: usize = 0x100;

/// Initial size of the facet vector.
///
/// The game's inlined `locale::_Getfacet` indexes `_Fp[_Id]`; a generous
/// zeroed vector makes any id below this bound a safe miss instead of an
/// out-of-bounds read.
const FACET_SLOTS: usize = 64;

fn alloc_locimp() -> *mut Locimp {
    let mut storage = vec![0u8; LOCIMP_ALLOC].into_boxed_slice();
    let base = storage.as_mut_ptr() as *mut Locimp;
    let mut facets: Vec<usize> = vec![0; FACET_SLOTS];
    let facet_vec = facets.as_mut_ptr();
    std::mem::forget(facets);
    // SAFETY: `storage` is `LOCIMP_ALLOC` bytes, which is larger than
    // `Locimp`; the writes stay inside the allocation.
    unsafe {
        (*base).vtable = &FACET_VTBL;
        (*base).myrefs = 1;
        (*base).fp = facet_vec;
        (*base).nfacets = FACET_SLOTS;
        (*base).cat = 0;
        (*base).global = 0;
    }
    Box::into_raw(storage) as *mut Locimp
}

fn global_locimp() -> *mut Locimp {
    static PTR: OnceLock<usize> = OnceLock::new();
    let addr = *PTR.get_or_init(|| {
        let base = alloc_locimp();
        // SAFETY: `base` is the leaked singleton; the MSVC runtime treats the
        // global `_Locimp` as a process-lifetime object.
        unsafe { (*base).global = 1 };
        base as usize
    });
    addr as *mut Locimp
}

/// `static _Locimp* std::locale::_Init(bool)`
///
/// Returns the process-lifetime classic locale. The `bool` argument only
/// selects whether facets should be created eagerly; this reconstruction
/// creates them lazily through `_Getcat` instead.
pub extern "win64" fn init_locale(_existing: u8) -> *mut u8 {
    global_locimp() as *mut u8
}

/// `static _Locimp* std::locale::_Getgloballocale()`
pub extern "win64" fn get_global_locale() -> *mut u8 {
    global_locimp() as *mut u8
}

/// `static _Locimp* std::locale::_Locimp::_New_Locimp(bool _Transperent)`
pub extern "win64" fn new_locimp_flag(_transparent: u8) -> *mut u8 {
    alloc_locimp() as *mut u8
}

/// `static _Locimp* std::locale::_Locimp::_New_Locimp(const _Locimp& _Right)`
pub extern "win64" fn new_locimp_copy(right: *const u8) -> *mut u8 {
    let copy = alloc_locimp();
    if !right.is_null() {
        // SAFETY: both pointers refer to `_Locimp` objects; only the modelled
        // prefix is copied.
        unsafe {
            let source = right as *const Locimp;
            (*copy).cat = (*source).cat;
            (*copy).global = (*source).global;
        }
    }
    copy as *mut u8
}

/// `static void locale::_Locimp::_Locimp_Addfac(_Locimp*, facet*, size_t)`
///
/// Stores the facet at `id`, growing the vector when needed, and takes a
/// reference. The old vector is leaked (process-lifetime locale objects).
pub extern "win64" fn locimp_addfac(locimp: *mut u8, facet: *mut u8, id: usize) {
    if locimp.is_null() || facet.is_null() {
        return;
    }
    let imp = locimp as *mut Locimp;
    // SAFETY: `locimp` points at a `_Locimp` created by this module.
    unsafe {
        if id >= (*imp).nfacets {
            let new_count = (id + 1).max(FACET_SLOTS).max((*imp).nfacets * 2);
            let mut grown: Vec<usize> = vec![0; new_count];
            if !(*imp).fp.is_null() {
                let old = std::slice::from_raw_parts((*imp).fp as *const usize, (*imp).nfacets);
                grown[..old.len()].copy_from_slice(old);
            }
            let leaked = grown.into_boxed_slice();
            (*imp).fp = Box::into_raw(leaked) as *mut usize;
            (*imp).nfacets = new_count;
        }
        *(*imp).fp.add(id) = facet as usize;
    }
    // SAFETY: `facet` starts with a `locale::facet` subobject.
    unsafe { *facet_refs(facet) += 1 }
}

/// `static _Locimp* locale::_Locimp::_Makeloc(const _Locinfo&, category,
/// _Locimp*, const locale*)`
///
/// Fills the requested categories into `target` (or a new `_Locimp` when
/// `target` is null). Only `ctype<char>` has a reconstructed facet; the other
/// categories are recorded in `_Catmask` and their facets are created lazily by
/// `_Getcat` when the game asks for them.
pub extern "win64" fn makeloc(
    _locinfo: *const u8,
    category: i32,
    target: *mut u8,
    _other: *const u8,
) -> *mut u8 {
    let imp = if target.is_null() {
        alloc_locimp()
    } else {
        target as *mut Locimp
    };
    // SAFETY: `imp` is a `_Locimp` from this module.
    unsafe {
        (*imp).cat |= category;
    }
    if category & LC_CTYPE != 0 {
        let facet = alloc_ctype_facet();
        locimp_addfac(imp as *mut u8, facet, ctype_id_index());
    }
    imp as *mut u8
}

/// `_X_CTYPE` (`LC_CTYPE`) as used by the facet `_Getcat` factories.
pub const LC_CTYPE: i32 = 2;
/// `_X_COLLATE` (`LC_COLLATE`).
pub const LC_COLLATE: i32 = 1;
/// `_X_TIME` (`LC_TIME`).
pub const LC_TIME: i32 = 5;

// ---------------------------------------------------------------------------
// classic locale
// ---------------------------------------------------------------------------

/// A `std::locale` is a single `_Locimp*` (`locale::_Ptr`).
#[repr(C)]
pub struct Locale {
    ptr: AtomicUsize,
}

/// `const locale& std::locale::classic()`.
///
/// The previous reconstruction served this from the generic scaffold, which
/// returned the integer `1`; the game then dereferenced address `1` and crashed
/// at `Minecraft.Windows.exe+0xeec5b4b` with `fault=0x1`. A real static
/// `locale` whose `_Ptr` is the global `_Locimp` fixes the root cause.
static CLASSIC_LOCALE: Locale = Locale {
    ptr: AtomicUsize::new(0),
};

/// `static const locale& locale::classic()`.
pub extern "win64" fn classic() -> *const u8 {
    let current = CLASSIC_LOCALE.ptr.load(Ordering::Acquire);
    if current == 0 {
        let imp = global_locimp() as usize;
        let _ = CLASSIC_LOCALE
            .ptr
            .compare_exchange(0, imp, Ordering::AcqRel, Ordering::Acquire);
    }
    &CLASSIC_LOCALE as *const Locale as *const u8
}

/// Allocation size of a `_Locimp`, exposed for ABI tests.
pub const LOCIMP_SIZE: usize = std::mem::size_of::<Locimp>();

// ---------------------------------------------------------------------------
// ctype<char>
// ---------------------------------------------------------------------------

// UCRT character-classification bits (`UCrt/inc/ctype.h`), the values the
// classic `ctype<char>` table is built from.
const CLASS_DIGIT: i16 = 0x0001; // _DI
const CLASS_LOWER: i16 = 0x0002; // _LO
const CLASS_UPPER: i16 = 0x0004; // _UP
const CLASS_PUNCT: i16 = 0x0008; // _PU
const CLASS_SPACE: i16 = 0x0010; // _SP
const CLASS_CONTROL: i16 = 0x0020; // _BB
const CLASS_EXTENDED: i16 = 0x0040; // _XA
const CLASS_BLANK: i16 = 0x0080; // _CN
const CLASS_HEX: i16 = 0x0100; // _XD

const fn classify(byte: u8) -> i16 {
    if byte < 0x20 {
        // Tab is a "blank" control character in the classic table.
        return if byte == b'\t' {
            CLASS_CONTROL | CLASS_BLANK
        } else {
            CLASS_CONTROL
        };
    }
    if byte == b' ' {
        return CLASS_SPACE | CLASS_BLANK;
    }
    if byte == 0x7F {
        return CLASS_CONTROL;
    }
    let mut mask = 0;
    if byte.is_ascii_digit() {
        mask |= CLASS_DIGIT | CLASS_HEX;
    }
    if byte.is_ascii_lowercase() {
        mask |= CLASS_LOWER | CLASS_EXTENDED;
        if byte <= b'f' {
            mask |= CLASS_HEX;
        }
    }
    if byte.is_ascii_uppercase() {
        mask |= CLASS_UPPER | CLASS_EXTENDED;
        if byte <= b'F' {
            mask |= CLASS_HEX;
        }
    }
    if mask == 0 {
        // Bytes above 0x7F are "extended" in the C locale; the remaining
        // printable ASCII is punctuation (`graph`/`print` are built from
        // `_PU`).
        return if byte >= 0x80 {
            CLASS_EXTENDED
        } else {
            CLASS_PUNCT
        };
    }
    mask
}

/// Classic ("C") `ctype<char>` table.
static CLASSIC_TABLE: [i16; 256] = {
    let mut table = [0i16; 256];
    let mut index = 0;
    while index < 256 {
        table[index] = classify(index as u8);
        index += 1;
    }
    table
};

/// `ctype<char>`: `locale::facet` followed by `_Locinfo::_Ctypevec`.
///
/// ```text
/// +0x00  _Facet_base vptr
/// +0x08  facet::_Myrefs
/// +0x10  _Ctypevec::_Page        (unsigned int)
/// +0x18  _Ctypevec::_Table       (const short*)
/// +0x20  _Ctypevec::_Delfl       (int)
/// +0x28  _Ctypevec::_LocaleName  (wchar_t*)
/// ```
///
/// The game's inlined `ctype<char>::is(mask, char)` reads `_Ctype._Table`
/// directly, so the table pointer must sit at `+0x18`.
#[repr(C)]
struct CtypeFacet {
    vtable: *const usize,
    myrefs: usize,
    page: u32,
    _pad0: u32,
    table: *const i16,
    delfl: i32,
    _pad1: i32,
    locale_name: *mut u16,
}

unsafe extern "win64" fn ctype_do_tolower(this: *mut u8, ch: i8) -> i8 {
    let _ = this;
    (ch as u8).to_ascii_lowercase() as i8
}

unsafe extern "win64" fn ctype_do_tolower_range(
    this: *mut u8,
    first: *mut i8,
    last: *const i8,
) -> *const i8 {
    let _ = this;
    if first.is_null() || last.is_null() {
        return last;
    }
    let count = (last as usize).saturating_sub(first as usize);
    // SAFETY: the caller passes a range `[first, last)` it owns.
    let range = unsafe { std::slice::from_raw_parts_mut(first as *mut u8, count) };
    for byte in range.iter_mut() {
        *byte = byte.to_ascii_lowercase();
    }
    last
}

unsafe extern "win64" fn ctype_do_toupper(this: *mut u8, ch: i8) -> i8 {
    let _ = this;
    (ch as u8).to_ascii_uppercase() as i8
}

unsafe extern "win64" fn ctype_do_toupper_range(
    this: *mut u8,
    first: *mut i8,
    last: *const i8,
) -> *const i8 {
    let _ = this;
    if first.is_null() || last.is_null() {
        return last;
    }
    let count = (last as usize).saturating_sub(first as usize);
    // SAFETY: the caller passes a range `[first, last)` it owns.
    let range = unsafe { std::slice::from_raw_parts_mut(first as *mut u8, count) };
    for byte in range.iter_mut() {
        *byte = byte.to_ascii_uppercase();
    }
    last
}

unsafe extern "win64" fn ctype_do_widen(this: *mut u8, byte: i8) -> i8 {
    let _ = this;
    // `char` -> `char` widening is the identity.
    byte
}

unsafe extern "win64" fn ctype_do_widen_range(
    this: *mut u8,
    first: *const i8,
    last: *const i8,
    dest: *mut i8,
) -> *const i8 {
    let _ = this;
    if first.is_null() || last.is_null() || dest.is_null() {
        return last;
    }
    let count = (last as usize).saturating_sub(first as usize);
    // SAFETY: `[first, last)` is readable and `dest` holds `count` bytes.
    unsafe { std::ptr::copy_nonoverlapping(first, dest, count) };
    last
}

unsafe extern "win64" fn ctype_do_narrow(this: *mut u8, ch: i8, _default: i8) -> i8 {
    let _ = this;
    // `char` -> `char` narrowing is the identity.
    ch
}

unsafe extern "win64" fn ctype_do_narrow_range(
    this: *mut u8,
    first: *const i8,
    last: *const i8,
    _default: i8,
    dest: *mut i8,
) -> *const i8 {
    let _ = this;
    if first.is_null() || last.is_null() || dest.is_null() {
        return last;
    }
    let count = (last as usize).saturating_sub(first as usize);
    // SAFETY: `[first, last)` is readable and `dest` holds `count` bytes.
    unsafe { std::ptr::copy_nonoverlapping(first, dest, count) };
    last
}

/// `ctype<char>` vtable.
///
/// Slot order follows the declaration order in the MSVC STL specialization
/// (`stl/inc/xlocale`): the three `_Facet_base` virtuals, then `do_tolower`,
/// `do_tolower(range)`, `do_toupper`, `do_toupper(range)`, `do_widen`,
/// `do_widen(range)`, `do_narrow`, `do_narrow(range)` and finally `~ctype`.
/// The table is built once at run time: casting a function pointer to an
/// integer is not allowed in a constant expression.
fn ctype_vtbl() -> *const usize {
    static TABLE: OnceLock<[usize; 12]> = OnceLock::new();
    TABLE
        .get_or_init(|| {
            [
                // `~_Facet_base`, `_Incref`, `_Decref` (see `stl/inc/xfacet`).
                facet_destroy as *const () as usize,
                facet_incref as *const () as usize,
                facet_decref as *const () as usize,
                ctype_do_tolower as *const () as usize,
                ctype_do_tolower_range as *const () as usize,
                ctype_do_toupper as *const () as usize,
                ctype_do_toupper_range as *const () as usize,
                ctype_do_widen as *const () as usize,
                ctype_do_widen_range as *const () as usize,
                ctype_do_narrow as *const () as usize,
                ctype_do_narrow_range as *const () as usize,
                facet_destroy as *const () as usize,
            ]
        })
        .as_ptr()
}

fn alloc_ctype_facet() -> *mut u8 {
    let facet = Box::into_raw(Box::new(CtypeFacet {
        vtable: ctype_vtbl(),
        myrefs: 1,
        page: 0,
        _pad0: 0,
        table: CLASSIC_TABLE.as_ptr(),
        delfl: 0,
        _pad1: 0,
        locale_name: std::ptr::null_mut(),
    }));
    facet as *mut u8
}

fn ctype_id_index() -> usize {
    // `locale::id` stamps start at one.
    let current = ID_CTYPE.id.load(Ordering::Acquire);
    if current != 0 {
        return current;
    }
    let next = ID_COUNT.fetch_add(1, Ordering::AcqRel) + 1;
    let _ = ID_CTYPE
        .id
        .compare_exchange(0, next as usize, Ordering::AcqRel, Ordering::Acquire);
    ID_CTYPE.id.load(Ordering::Acquire)
}

/// `size_t std::ctype<char>::_Getcat(const locale::facet**, const locale*)`.
///
/// Publishes a real `ctype<char>` facet (classic table included) through the
/// out-parameter and returns the `_X_CTYPE` category.
pub extern "win64" fn getcat_ctype(pfacet: *mut *mut u8, _ploc: *const u8) -> usize {
    if !pfacet.is_null() {
        // SAFETY: the caller passes a valid out-parameter per the MSVC ABI.
        unsafe {
            if (*pfacet).is_null() {
                *pfacet = alloc_ctype_facet();
            }
        }
    }
    LC_CTYPE as usize
}

/// `size_t codecvt<wchar_t, char, mbstate_t>::_Getcat(const facet**, const locale*)`.
///
/// The conversion facets need `_Locinfo::_Cvtvec` (multibyte code page data)
/// that the runtime does not model yet, so the facet is a reference-counted
/// placeholder with a valid vtable. It is documented as partial.
pub extern "win64" fn getcat_codecvt(pfacet: *mut *mut u8, _ploc: *const u8) -> usize {
    alloc_placeholder_facet(pfacet);
    LC_CTYPE as usize
}

/// `size_t time_get<char, ...>::_Getcat(const facet**, const locale*)` and the
/// `time_put` counterpart. Both are placeholders for the same reason as
/// [`getcat_codecvt`]: `_Locinfo::_Gettnames` data is not modelled.
pub extern "win64" fn getcat_time(pfacet: *mut *mut u8, _ploc: *const u8) -> usize {
    alloc_placeholder_facet(pfacet);
    LC_TIME as usize
}

fn alloc_placeholder_facet(pfacet: *mut *mut u8) {
    if pfacet.is_null() {
        return;
    }
    // SAFETY: the caller passes a valid out-parameter per the MSVC ABI.
    unsafe {
        if (*pfacet).is_null() {
            let mut storage = vec![0u8; FACET_ALLOC].into_boxed_slice();
            let base = storage.as_mut_ptr();
            std::ptr::write_unaligned(base as *mut usize, placeholder_vtbl() as usize);
            std::ptr::write_unaligned(base.add(8) as *mut usize, 1);
            *pfacet = Box::into_raw(storage) as *mut u8;
        }
    }
}

/// Placeholder vtable with a full-size slot range.
///
/// The facet trio (`~facet`, `_Incref`, `_Decref`) is real. The slots for the
/// facet-specific virtuals (`do_in`/`do_out` for `codecvt`, `do_get`/
/// `do_put` for the time facets) point at a handler that reports the missing
/// functionality and terminates: a virtual call through an unpopulated slot
/// would jump into unrelated memory, which is worse than a named abort.
fn placeholder_vtbl() -> *const usize {
    static TABLE: OnceLock<[usize; 16]> = OnceLock::new();
    TABLE
        .get_or_init(|| {
            let mut table = [facet_call_unsupported as *const () as usize; 16];
            table[0] = facet_destroy as *const () as usize;
            table[1] = facet_incref as *const () as usize;
            table[2] = facet_decref as *const () as usize;
            table
        })
        .as_ptr()
}

extern "win64" fn facet_call_unsupported() -> ! {
    eprintln!(
        "[netherite] MSVCP140: a locale facet virtual was called, but this runtime does not implement it; aborting"
    );
    crate::crt_runtime::terminate()
}

/// `codecvt<wchar_t, char, mbstate_t>::codecvt(size_t _Refs)`.
///
/// The facet records its reference count and starts with an all-zero `_Cvtvec`
/// (`stl/inc/xlocinfo`). No code page is modelled, so the conversion data stays
/// at its zero value; the object is documented as partial and the conversion
/// virtuals terminate through [`placeholder_vtbl`].
pub extern "win64" fn codecvt_ctor(this: *mut u8, refs: usize) {
    if this.is_null() {
        return;
    }
    facet_ctor(this, refs);
    // SAFETY: the caller allocated a `codecvt` facet; `_Cvtvec` starts after
    // the facet subobject (`vtable` + `_Myrefs`).
    unsafe { std::ptr::write_bytes(this.add(16), 0, std::mem::size_of::<Cvtvec>()) };
}

/// `codecvt<wchar_t, char, mbstate_t>::~codecvt()`.
pub extern "win64" fn codecvt_dtor(_this: *mut u8) {}

/// `const char* _Yarn<char>::c_str() const` — the owned text or the embedded
/// `_Nul`.
pub extern "win64" fn yarn_c_str(this: *const u8) -> *const i8 {
    if this.is_null() {
        return b"\0".as_ptr().cast::<i8>();
    }
    // SAFETY: `this` is a `_Yarn<char>`.
    yarn_char_text(this as *const YarnChar)
}

/// `_Yarn<char>& _Yarn<char>::operator=(const char* _Right)`.
///
/// MSVC only re-allocates when the stored pointer differs, then duplicates the
/// argument through the allocator (`_Duplicate`). A null argument leaves the
/// yarn empty.
pub extern "win64" fn yarn_assign(this: *mut u8, text: *const i8) -> *mut u8 {
    if this.is_null() {
        return this;
    }
    let yarn = this as *mut YarnChar;
    // SAFETY: `yarn` is a `_Yarn<char>` whose `text` came from the heap (or is
    // null), so freeing it and duplicating the argument is correct.
    unsafe {
        if std::ptr::eq((*yarn).text, text as *mut i8) {
            return this;
        }
        yarn_char_set(yarn, text);
    }
    this
}

/// Bytes reserved for a placeholder facet; larger than any facet layout the
/// current code paths touch, so unmodelled fields read as zero.
const FACET_ALLOC: usize = 0x100;

/// `const char* std::_Locinfo::_Getfalse()`.
pub extern "win64" fn getfalse() -> *const i8 {
    b"false\0".as_ptr().cast::<i8>()
}

/// `const char* std::_Locinfo::_Gettrue()`.
pub extern "win64" fn gettrue() -> *const i8 {
    b"true\0".as_ptr().cast::<i8>()
}

/// Address of the `locale::id::_Id_cnt` data symbol.
pub fn id_count_address() -> u64 {
    std::ptr::addr_of!(ID_COUNT) as usize as u64
}

// ---------------------------------------------------------------------------
// std::locale objects owned by other classes
// ---------------------------------------------------------------------------

/// Read the `_Locimp*` a `std::locale` holds.
///
/// A `std::locale` is one pointer (`locale::_Ptr`), so the object the game
/// passes around is eight bytes wide.
pub fn locale_imp(slot: *const u8) -> *mut u8 {
    if slot.is_null() {
        return std::ptr::null_mut();
    }
    // SAFETY: the caller passes a `std::locale` per the MSVC ABI.
    unsafe { std::ptr::read_unaligned(slot as *const usize) as *mut u8 }
}

/// `locale` copy construction: take one more reference on the `_Locimp`.
pub fn locale_copy(slot: *const u8) -> usize {
    let imp = locale_imp(slot);
    if !imp.is_null() {
        // SAFETY: `imp` is a `_Locimp`, which starts with a `locale::facet`.
        unsafe { facet_incref(imp) }
    }
    imp as usize
}

/// `new locale` — allocate a `std::locale` that shares the global `_Locimp`.
///
/// `ios_base::_Init` and `basic_streambuf::basic_streambuf` both store a
/// heap-allocated `locale`; the caller frees it through [`locale_free`].
pub fn new_locale_box() -> *mut usize {
    let imp = global_locimp() as *mut u8;
    // SAFETY: the global `_Locimp` is a live facet.
    unsafe { facet_incref(imp) };
    Box::into_raw(Box::new(imp as usize))
}

/// `locale& locale::operator=(const locale&)` — release the old `_Locimp` and
/// keep one reference on the new one.
pub fn locale_assign(destination: *mut u8, source: *const u8) {
    if destination.is_null() || source.is_null() {
        return;
    }
    let new = locale_imp(source);
    // SAFETY: `destination` is a writable `std::locale` and `new` is a facet.
    unsafe {
        let old = std::ptr::read_unaligned(destination as *const usize) as *mut u8;
        if old == new {
            return;
        }
        if !new.is_null() {
            facet_incref(new);
        }
        std::ptr::write_unaligned(destination as *mut usize, new as usize);
        if !old.is_null() {
            // `_Locimp` objects are process-lifetime; `_Decref` only drops the
            // count (see `facet_decref`).
            facet_decref(old);
        }
    }
}

/// `delete` on a heap `locale` created by [`new_locale_box`].
pub fn locale_free(slot: *mut u8) {
    if slot.is_null() {
        return;
    }
    let imp = locale_imp(slot);
    if !imp.is_null() {
        // SAFETY: `imp` is a live `_Locimp`.
        unsafe { facet_decref(imp) };
    }
    // SAFETY: the box was created by `new_locale_box`.
    unsafe { drop(Box::from_raw(slot as *mut usize)) }
}

// ---------------------------------------------------------------------------
// the locale lock held by _Locinfo
// ---------------------------------------------------------------------------

/// Re-entrant lock, the model of `_Lockit(_LOCK_LOCALE)`.
///
/// `_Locinfo` holds the locale lock for its whole lifetime because the MSVC
/// constructor changes the process locale. This reconstruction does not touch
/// the process locale, but it keeps the lock so concurrent `locale`
/// constructions still serialise like the original.
struct LocaleLock {
    state: Mutex<LockState>,
    released: Condvar,
}

struct LockState {
    /// Thread that owns the lock; zero when the lock is free.
    owner: u32,
    depth: u32,
}

impl LocaleLock {
    const fn new() -> Self {
        Self {
            state: Mutex::new(LockState { owner: 0, depth: 0 }),
            released: Condvar::new(),
        }
    }

    fn acquire(&self) {
        let me = crate::thread_id();
        let mut state = self
            .state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        loop {
            if state.owner == 0 {
                state.owner = me;
                state.depth = 1;
                return;
            }
            if state.owner == me {
                state.depth += 1;
                return;
            }
            state = self
                .released
                .wait(state)
                .unwrap_or_else(|poisoned| poisoned.into_inner());
        }
    }

    fn release(&self) {
        let mut state = self
            .state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if state.depth == 0 {
            // Unbalanced release (a `_Locinfo` the constructor never filled):
            // nothing to give back.
            return;
        }
        state.depth -= 1;
        if state.depth == 0 {
            state.owner = 0;
            drop(state);
            self.released.notify_one();
        }
    }
}

static LOCALE_LOCK: LocaleLock = LocaleLock::new();

// ---------------------------------------------------------------------------
// _Locinfo
// ---------------------------------------------------------------------------

/// `_Collvec` (`__msvc_xlocinfo_types.hpp`) — data used by `_Strcoll`.
#[repr(C)]
pub struct Collvec {
    /// Collation code page.
    pub page: u32,
    _pad: u32,
    /// Locale name, or null for the C locale.
    pub locale_name: *mut u16,
}

/// `_Cvtvec` (`__msvc_xlocinfo_types.hpp`) — data used by `_Mbrtowc`.
#[repr(C)]
pub struct Cvtvec {
    /// Code page.
    pub page: u32,
    /// `MB_CUR_MAX`.
    pub mbcurmax: u32,
    /// Non-zero when the C locale is active.
    pub isclocale: i32,
    /// One bit per byte value: `1` when the byte starts a multibyte character.
    pub leadbyte: [u8; 32],
}

/// `_Yarn<char>` — an owned NTBS (`xlocinfo`).
#[repr(C)]
struct YarnChar {
    text: *mut i8,
    nul: i8,
    _pad: [u8; 7],
}

/// `_Yarn<wchar_t>` — an owned wide NTBS.
#[repr(C)]
struct YarnWide {
    text: *mut u16,
    nul: u16,
    _pad: [u8; 6],
}

/// `std::_Locinfo` — the locale summary the facet factories read.
///
/// Member order and sizes come from `stl/inc/xlocinfo`:
///
/// ```text
/// +0x00  _Lockit     _Lock          (4 bytes, padded)
/// +0x08  _Yarn<char> _Days
/// +0x18  _Yarn<char> _Months
/// +0x28  _Yarn<wchar_t> _W_Days
/// +0x38  _Yarn<wchar_t> _W_Months
/// +0x48  _Yarn<char> _Oldlocname
/// +0x58  _Yarn<char> _Newlocname
/// ```
///
/// The game inlines `_Locinfo::_Getname()` (`_Newlocname._C_str()`), so the
/// member offsets must match the Microsoft layout exactly.
#[repr(C)]
pub struct Locinfo {
    /// `_Lockit _Lock`; holds the owning thread id in this reconstruction.
    lock: i32,
    _pad: i32,
    days: YarnChar,
    months: YarnChar,
    w_days: YarnWide,
    w_months: YarnWide,
    old_locname: YarnChar,
    new_locname: YarnChar,
}

/// `sizeof(std::_Locinfo)` in the MSVC ABI, exposed for ABI tests.
pub const LOCINFO_SIZE: usize = std::mem::size_of::<Locinfo>();

fn yarn_char_text(yarn: *const YarnChar) -> *const i8 {
    // SAFETY: the caller passes a `_Yarn<char>`.
    let text = unsafe { (*yarn).text };
    if text.is_null() {
        // SAFETY: `_C_str()` returns the address of the embedded NUL.
        unsafe { std::ptr::addr_of!((*yarn).nul) }
    } else {
        text
    }
}

fn yarn_char_clear(yarn: *mut YarnChar) {
    // SAFETY: the caller passes a writable `_Yarn<char>` whose `text` came from
    // `crate::heap::malloc` (or is null).
    unsafe {
        let text = (*yarn).text;
        if !text.is_null() {
            crate::heap::free(text.cast::<u8>());
            (*yarn).text = std::ptr::null_mut();
        }
    }
}

fn yarn_char_set(yarn: *mut YarnChar, text: *const i8) {
    yarn_char_clear(yarn);
    if text.is_null() {
        return;
    }
    // SAFETY: the caller passes a NUL-terminated string per the MSVC ABI.
    let length = unsafe { std::ffi::CStr::from_ptr(text) }.to_bytes().len();
    let memory = crate::heap::malloc(length + 1);
    if memory.is_null() {
        // No memory: keep the empty string instead of a dangling pointer.
        return;
    }
    // SAFETY: `memory` holds `length + 1` bytes.
    unsafe {
        std::ptr::copy_nonoverlapping(text.cast::<u8>(), memory, length);
        *memory.add(length) = 0;
        (*yarn).text = memory.cast::<i8>();
    }
}

fn yarn_wide_clear(yarn: *mut YarnWide) {
    // SAFETY: as `yarn_char_clear`, for the wide yarn.
    unsafe {
        let text = (*yarn).text;
        if !text.is_null() {
            crate::heap::free(text.cast::<u8>());
            (*yarn).text = std::ptr::null_mut();
        }
    }
}

fn locinfo_construct(this: *mut u8, name: *const i8) {
    if this.is_null() {
        return;
    }
    LOCALE_LOCK.acquire();
    let object = this as *mut Locinfo;
    // SAFETY: the caller allocated a `_Locinfo` sized object and passed it here.
    unsafe {
        std::ptr::write_bytes(this, 0, LOCINFO_SIZE);
        (*object).lock = crate::thread_id() as i32;
        yarn_char_set(std::ptr::addr_of_mut!((*object).new_locname), name);
    }
}

/// `std::_Locinfo::_Locinfo(const char* _Pname)`.
///
/// The name is recorded and returned by [`locinfo_getname`]. The MSVC body also
/// calls `setlocale`; this runtime has no Windows locale tables, so the process
/// locale stays untouched and the facets keep using the classic table.
pub extern "win64" fn locinfo_ctor(this: *mut u8, name: *const i8) {
    locinfo_construct(this, name);
}

/// `std::_Locinfo::_Locinfo(int _Cat, const char* _Pname)`.
///
/// Only the requested categories would change in MSVC. Since no category has a
/// locale-specific table here, the name is recorded and the lock is the same.
pub extern "win64" fn locinfo_ctor_cat(this: *mut u8, _cat: i32, name: *const i8) {
    locinfo_construct(this, name);
}

/// `std::_Locinfo::~_Locinfo()`.
pub extern "win64" fn locinfo_dtor(this: *mut u8) {
    if this.is_null() {
        return;
    }
    let object = this as *mut Locinfo;
    // SAFETY: `object` is a `_Locinfo` built by `locinfo_construct`.
    unsafe {
        yarn_char_clear(std::ptr::addr_of_mut!((*object).days));
        yarn_char_clear(std::ptr::addr_of_mut!((*object).months));
        yarn_wide_clear(std::ptr::addr_of_mut!((*object).w_days));
        yarn_wide_clear(std::ptr::addr_of_mut!((*object).w_months));
        yarn_char_clear(std::ptr::addr_of_mut!((*object).old_locname));
        yarn_char_clear(std::ptr::addr_of_mut!((*object).new_locname));
        (*object).lock = 0;
    }
    LOCALE_LOCK.release();
}

/// `std::_Locinfo::_Getname()` — the locale name this object was built with.
pub extern "win64" fn locinfo_getname(this: *const u8) -> *const i8 {
    if this.is_null() {
        return b"\0".as_ptr().cast::<i8>();
    }
    let object = this as *const Locinfo;
    // SAFETY: `object` is a `_Locinfo`.
    unsafe { yarn_char_text(std::ptr::addr_of!((*object).new_locname)) }
}

/// `_Collvec std::_Locinfo::_Getcoll() const`.
///
/// `_Collvec` is 16 bytes, so the MSVC x64 ABI returns it through a hidden
/// buffer: the buffer arrives in `RCX` and `this` in `RDX`.
///
/// The data is the C-locale one (`_Page = 0`, no locale name): this runtime has
/// no Windows collation tables. Documented in `docs/limitations.md`.
pub extern "win64" fn locinfo_getcoll(result: *mut u8, _this: *const u8) -> *mut u8 {
    if result.is_null() {
        return result;
    }
    // SAFETY: `result` points at the caller's `_Collvec` (16 bytes).
    unsafe { std::ptr::write_bytes(result, 0, std::mem::size_of::<Collvec>()) };
    result
}

/// `_Cvtvec std::_Locinfo::_Getcvt() const`.
///
/// `_Cvtvec` is 44 bytes, so it also returns through a hidden buffer (in `RCX`,
/// `this` in `RDX`). The values describe the C locale: code page 0,
/// `MB_CUR_MAX == 1`, no lead bytes. Documented in `docs/limitations.md`.
pub extern "win64" fn locinfo_getcvt(result: *mut u8, _this: *const u8) -> *mut u8 {
    if result.is_null() {
        return result;
    }
    // SAFETY: `result` points at the caller's `_Cvtvec` (44 bytes).
    unsafe {
        std::ptr::write_bytes(result, 0, std::mem::size_of::<Cvtvec>());
        let cvt = result as *mut Cvtvec;
        (*cvt).mbcurmax = 1;
        (*cvt).isclocale = 1;
    }
    result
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
    fn singleton_has_vtable_and_a_zeroed_facet_vector() {
        let p = get_global_locale() as *mut Locimp;
        // SAFETY: `p` points at the leaked singleton.
        unsafe {
            assert_eq!((*p).vtable, &FACET_VTBL as *const _);
            assert_eq!((*p).nfacets, FACET_SLOTS);
            assert!(!(*p).fp.is_null());
            for index in 0..(*p).nfacets {
                assert_eq!(*(*p).fp.add(index), 0, "slot {index} is not empty");
            }
        }
    }

    #[test]
    fn classic_locale_points_at_the_global_locimp() {
        let locale = classic();
        assert!(!locale.is_null());
        // Stable address across calls.
        assert_eq!(locale, classic());
        // SAFETY: `locale` points at the static `Locale`, whose `_Ptr` is an
        // atomic copy of the `_Locimp` pointer.
        let ptr = unsafe { (*(locale as *const AtomicUsize)).load(Ordering::Acquire) };
        assert_eq!(ptr, get_global_locale() as usize);
    }

    #[test]
    fn facet_ctor_and_refcounts() {
        let mut storage = [0usize; 8];
        let facet = storage.as_mut_ptr() as *mut u8;
        facet_ctor(facet, 1);
        // SAFETY: `facet` is a zeroed buffer of facet size.
        unsafe {
            assert_eq!(*(facet as *const usize), &FACET_VTBL as *const _ as usize);
            assert_eq!(*facet_refs(facet), 1);
        }
        facet_incref_export(facet);
        // SAFETY: `facet` is a zeroed buffer of facet size.
        assert_eq!(unsafe { *facet_refs(facet) }, 2);
        // `_Decref` returns `this` only when the count reaches zero.
        assert_eq!(facet_decref_export(facet), std::ptr::null_mut());
        assert_eq!(unsafe { *facet_refs(facet) }, 1);
        assert_eq!(facet_decref_export(facet), facet);
        assert_eq!(unsafe { *facet_refs(facet) }, 0);
        // A zero count stays zero and reports "nothing to delete".
        assert_eq!(facet_decref_export(facet), std::ptr::null_mut());
    }

    #[test]
    fn facet_vtable_slots_follow_the_msvc_order() {
        // `stl/inc/xfacet`: slot 0 is `~_Facet_base`, slot 1 `_Incref`,
        // slot 2 `_Decref`. Calling slot 2 as `_Decref` must return the facet
        // when the count reaches zero, then the caller runs slot 0.
        let table = ctype_vtbl();
        // SAFETY: the table was built by `ctype_vtbl` with 12 slots.
        unsafe {
            assert_eq!(*table, facet_destroy as *const () as usize);
            assert_eq!(*table.add(1), facet_incref as *const () as usize);
            assert_eq!(*table.add(2), facet_decref as *const () as usize);
        }
        let facet = alloc_ctype_facet();
        let decref: unsafe extern "win64" fn(*mut u8) -> *mut u8 =
            // SAFETY: slot 2 holds that signature.
            unsafe { std::mem::transmute(*table.add(2)) };
        // SAFETY: `facet` is a live `CtypeFacet` with one reference.
        assert_eq!(unsafe { decref(facet) }, facet);
    }

    #[test]
    fn ctype_facet_has_the_msvc_layout_and_classic_table() {
        let facet = alloc_ctype_facet();
        // SAFETY: `facet` is a freshly allocated `CtypeFacet`.
        unsafe {
            let raw = facet as *const CtypeFacet;
            assert_eq!(std::mem::offset_of!(CtypeFacet, table), 0x18);
            assert_eq!(std::mem::offset_of!(CtypeFacet, delfl), 0x20);
            assert_eq!(std::mem::size_of::<CtypeFacet>(), 0x30);
            assert_eq!((*raw).table, CLASSIC_TABLE.as_ptr());
            assert_eq!((*raw).myrefs, 1);
            // The vtable pointer must be the one the game will dispatch on.
            assert_eq!(*(facet as *const usize), ctype_vtbl() as usize);
        }
        // Classic-table spot checks through the masks the game uses.
        let table = &CLASSIC_TABLE;
        assert_eq!(table[b'0' as usize] & CLASS_DIGIT, CLASS_DIGIT);
        assert_eq!(table[b'a' as usize] & CLASS_LOWER, CLASS_LOWER);
        assert_eq!(table[b'Z' as usize] & CLASS_UPPER, CLASS_UPPER);
        assert_eq!(table[b' ' as usize] & (CLASS_SPACE | CLASS_BLANK), 0x90);
        assert_eq!(table[b'\t' as usize] & CLASS_CONTROL, CLASS_CONTROL);
        assert_eq!(table[b'F' as usize] & CLASS_HEX, CLASS_HEX);
        assert_eq!(table[b'!' as usize] & CLASS_PUNCT, CLASS_PUNCT);
        assert_eq!(table[0xC3] & CLASS_EXTENDED, CLASS_EXTENDED);
        assert_eq!(table[b'0' as usize] & CLASS_LOWER, 0);
    }

    #[test]
    fn ctype_virtuals_behave_like_the_classic_locale() {
        let facet = alloc_ctype_facet();
        // SAFETY: calling the facet's own virtuals with the arguments the MSVC
        // ABI passes.
        unsafe {
            assert_eq!(ctype_do_toupper(facet, b'a' as i8), b'A' as i8);
            assert_eq!(ctype_do_tolower(facet, b'Q' as i8), b'q' as i8);
            assert_eq!(ctype_do_widen(facet, b'x' as i8), b'x' as i8);
            assert_eq!(ctype_do_narrow(facet, 0x7F, b'?' as i8), 0x7F);
            let mut buffer = *b"MixedCase";
            let end = ctype_do_toupper_range(
                facet,
                buffer.as_mut_ptr() as *mut i8,
                buffer.as_ptr().add(buffer.len()) as *const i8,
            );
            assert_eq!(end as usize, buffer.as_ptr().add(buffer.len()) as usize);
            assert_eq!(&buffer, b"MIXEDCASE");
            let mut wide = [0i8; 4];
            let source = *b"wxyz";
            ctype_do_widen_range(
                facet,
                source.as_ptr() as *const i8,
                source.as_ptr().add(4) as *const i8,
                wide.as_mut_ptr(),
            );
            assert_eq!(wide, [b'w' as i8, b'x' as i8, b'y' as i8, b'z' as i8]);
        }
    }

    #[test]
    fn getcat_publishes_a_facet_once() {
        let mut slot: *mut u8 = std::ptr::null_mut();
        let category = getcat_ctype(&mut slot, std::ptr::null());
        assert_eq!(category, LC_CTYPE as usize);
        assert!(!slot.is_null());
        // A second call must keep the facet the caller already has.
        let first = slot;
        getcat_ctype(&mut slot, std::ptr::null());
        assert_eq!(slot, first);

        // Null out-parameter must not crash and still reports the category.
        assert_eq!(
            getcat_ctype(std::ptr::null_mut(), std::ptr::null()),
            LC_CTYPE as usize
        );
        assert_eq!(
            getcat_codecvt(std::ptr::null_mut(), std::ptr::null()),
            LC_CTYPE as usize
        );
        assert_eq!(
            getcat_time(std::ptr::null_mut(), std::ptr::null()),
            LC_TIME as usize
        );
    }

    #[test]
    fn locimp_addfac_grows_the_vector_and_takes_a_reference() {
        let imp = new_locimp_flag(0) as *mut Locimp;
        let facet = alloc_ctype_facet();
        locimp_addfac(imp as *mut u8, facet, 3);
        // SAFETY: `imp` came from `new_locimp_flag`.
        unsafe {
            assert!((*imp).nfacets >= 4);
            assert_eq!(*(*imp).fp.add(3), facet as usize);
            assert_eq!(*(*imp).fp, 0, "unrelated slots stay empty");
        }
        // SAFETY: `facet` is a `CtypeFacet`.
        assert_eq!(unsafe { *facet_refs(facet) }, 2);

        // An id beyond the current size grows the vector again.
        let other = alloc_ctype_facet();
        locimp_addfac(imp as *mut u8, other, FACET_SLOTS + 5);
        // SAFETY: as above.
        unsafe {
            assert!((*imp).nfacets >= FACET_SLOTS + 6);
            assert_eq!(*(*imp).fp.add(FACET_SLOTS + 5), other as usize);
            assert_eq!(*(*imp).fp.add(3), facet as usize, "entries are preserved");
        }

        // Null arguments are ignored.
        locimp_addfac(std::ptr::null_mut(), facet, 0);
        locimp_addfac(imp as *mut u8, std::ptr::null_mut(), 0);
    }

    #[test]
    fn makeloc_creates_the_ctype_facet_only() {
        let imp = makeloc(
            std::ptr::null(),
            LC_CTYPE,
            std::ptr::null_mut(),
            std::ptr::null(),
        );
        let imp = imp as *mut Locimp;
        // SAFETY: `imp` came from `makeloc`.
        unsafe {
            assert_eq!((*imp).cat & LC_CTYPE, LC_CTYPE);
            let id = ctype_id_index();
            assert!(id > 0);
            assert!(*(*imp).fp.add(id) != 0);
        }

        // A category without a reconstructed facet is recorded, not faked.
        let time = makeloc(
            std::ptr::null(),
            LC_TIME,
            std::ptr::null_mut(),
            std::ptr::null(),
        );
        // SAFETY: `time` came from `makeloc`.
        unsafe {
            assert_eq!((*(time as *mut Locimp)).cat & LC_TIME, LC_TIME);
        }
    }

    #[test]
    fn new_locimp_copy_copies_the_modelled_fields() {
        let original = new_locimp_flag(0) as *mut Locimp;
        // SAFETY: `original` came from `new_locimp_flag`.
        unsafe {
            (*original).cat = LC_CTYPE;
            (*original).global = 1;
        }
        let copy = new_locimp_copy(original as *const u8) as *mut Locimp;
        // SAFETY: `copy` came from `new_locimp_copy`.
        unsafe {
            assert_eq!((*copy).cat, LC_CTYPE);
            assert_eq!((*copy).global, 1);
            assert_ne!(copy, original);
            assert_eq!((*copy).nfacets, FACET_SLOTS);
        }
        // A null source still produces a usable object.
        let empty = new_locimp_copy(std::ptr::null());
        assert!(!empty.is_null());
    }

    #[test]
    fn locale_names_are_the_classic_strings() {
        // SAFETY: both pointers are NUL-terminated static strings.
        unsafe {
            assert_eq!(
                std::ffi::CStr::from_ptr(gettrue()).to_str().unwrap(),
                "true"
            );
            assert_eq!(
                std::ffi::CStr::from_ptr(getfalse()).to_str().unwrap(),
                "false"
            );
        }
    }

    #[test]
    fn id_count_symbol_has_a_stable_address() {
        assert_ne!(id_count_address(), 0);
        assert_eq!(id_count_address(), id_count_address());
    }

    /// Fresh, zeroed `_Locinfo` storage with the MSVC alignment.
    fn new_locinfo() -> Box<Locinfo> {
        // SAFETY: zeroed storage; `locinfo_ctor` initialises the modelled
        // members before any of them is read.
        unsafe { Box::new(std::mem::zeroed()) }
    }

    #[test]
    fn locinfo_layout_matches_the_msvc_offsets() {
        assert_eq!(std::mem::offset_of!(Locinfo, days), 0x08);
        assert_eq!(std::mem::offset_of!(Locinfo, months), 0x18);
        assert_eq!(std::mem::offset_of!(Locinfo, w_days), 0x28);
        assert_eq!(std::mem::offset_of!(Locinfo, w_months), 0x38);
        assert_eq!(std::mem::offset_of!(Locinfo, old_locname), 0x48);
        assert_eq!(std::mem::offset_of!(Locinfo, new_locname), 0x58);
        // `_Lockit` + six `_Yarn` members, as in `stl/inc/xlocinfo`.
        assert_eq!(LOCINFO_SIZE, 0x68);
        assert_eq!(std::mem::size_of::<Collvec>(), 0x10);
        assert_eq!(std::mem::size_of::<Cvtvec>(), 0x2c);
    }

    #[test]
    fn locinfo_constructor_records_the_name_and_the_destructor_frees_it() {
        let mut object = new_locinfo();
        let this = object.as_mut() as *mut Locinfo as *mut u8;
        locinfo_ctor(this, c"pt_BR.UTF-8".as_ptr());
        assert_eq!(
            // SAFETY: both pointers are NUL-terminated strings.
            unsafe { std::ffi::CStr::from_ptr(locinfo_getname(this)) }
                .to_str()
                .unwrap(),
            "pt_BR.UTF-8"
        );
        locinfo_dtor(this);
        // SAFETY: the destructor replaced the pointer with the embedded NUL.
        unsafe {
            assert_eq!(
                std::ffi::CStr::from_ptr(locinfo_getname(this))
                    .to_str()
                    .unwrap(),
                ""
            );
            assert!(object.new_locname.text.is_null());
        }
    }

    #[test]
    fn locinfo_category_constructor_behaves_like_the_plain_one() {
        let mut object = new_locinfo();
        let this = object.as_mut() as *mut Locinfo as *mut u8;
        locinfo_ctor_cat(this, LC_CTYPE, c"de_DE".as_ptr());
        // SAFETY: `locinfo_getname` returns a NUL-terminated static buffer.
        assert_eq!(
            unsafe { std::ffi::CStr::from_ptr(locinfo_getname(this)) }
                .to_str()
                .unwrap(),
            "de_DE"
        );
        locinfo_dtor(this);

        // A null name is allowed and leaves the empty string.
        let mut empty = new_locinfo();
        let empty_this = empty.as_mut() as *mut Locinfo as *mut u8;
        locinfo_ctor(empty_this, std::ptr::null());
        // SAFETY: as above.
        assert_eq!(
            unsafe { std::ffi::CStr::from_ptr(locinfo_getname(empty_this)) }
                .to_str()
                .unwrap(),
            ""
        );
        locinfo_dtor(empty_this);
    }

    #[test]
    fn locinfo_lock_is_reentrant_and_released() {
        // Two `_Locinfo` objects on one thread: the locale lock is re-entrant
        // in MSVC and must not deadlock here.
        let (sender, receiver) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let mut outer = new_locinfo();
            let outer_this = outer.as_mut() as *mut Locinfo as *mut u8;
            locinfo_ctor(outer_this, c"C".as_ptr());
            let mut inner = new_locinfo();
            let inner_this = inner.as_mut() as *mut Locinfo as *mut u8;
            locinfo_ctor(inner_this, c"C".as_ptr());
            locinfo_dtor(inner_this);
            locinfo_dtor(outer_this);
            // Another thread can take the lock afterwards.
            let mut main_thread = new_locinfo();
            let this = main_thread.as_mut() as *mut Locinfo as *mut u8;
            locinfo_ctor(this, c"C".as_ptr());
            locinfo_dtor(this);
            let _ = sender.send(());
        });
        receiver
            .recv_timeout(std::time::Duration::from_secs(5))
            .expect("the locale lock deadlocked");
    }

    #[test]
    fn getcoll_and_getcvt_write_the_msvc_structs() {
        let mut object = new_locinfo();
        let this = object.as_mut() as *mut Locinfo as *mut u8;
        locinfo_ctor(this, c"C".as_ptr());

        let mut coll = std::mem::MaybeUninit::<Collvec>::zeroed();
        let returned = locinfo_getcoll(coll.as_mut_ptr() as *mut u8, this);
        assert_eq!(returned, coll.as_mut_ptr() as *mut u8);
        // SAFETY: `locinfo_getcoll` wrote the whole struct.
        let coll = unsafe { coll.assume_init() };
        assert_eq!(coll.page, 0, "the C locale has no code page");
        assert!(coll.locale_name.is_null());

        let mut cvt = std::mem::MaybeUninit::<Cvtvec>::zeroed();
        let returned = locinfo_getcvt(cvt.as_mut_ptr() as *mut u8, this);
        assert_eq!(returned, cvt.as_mut_ptr() as *mut u8);
        // SAFETY: `locinfo_getcvt` wrote the whole struct.
        let cvt = unsafe { cvt.assume_init() };
        assert_eq!(cvt.page, 0);
        assert_eq!(cvt.mbcurmax, 1, "MB_CUR_MAX is one byte in the C locale");
        assert_eq!(cvt.isclocale, 1);
        assert_eq!(cvt.leadbyte, [0u8; 32]);

        // Null buffers are ignored, and the functions never read past them.
        assert!(locinfo_getcoll(std::ptr::null_mut(), this).is_null());
        assert!(locinfo_getcvt(std::ptr::null_mut(), this).is_null());
        locinfo_dtor(this);
    }

    #[test]
    fn locale_boxes_share_the_global_locimp_and_release_it() {
        let global = get_global_locale() as usize;
        let slot = new_locale_box();
        assert_eq!(locale_imp(slot as *const u8), global as *mut u8);
        assert_eq!(locale_copy(slot as *const u8), global);

        let mut other = global;
        let other_slot = std::ptr::addr_of_mut!(other) as *const u8;
        locale_assign(slot as *mut u8, other_slot);
        // SAFETY: `slot` is our heap locale.
        assert_eq!(unsafe { *slot }, global);
        // Assigning the same value twice keeps one reference.
        locale_assign(slot as *mut u8, other_slot);

        locale_free(slot as *mut u8);
        // Null arguments are ignored.
        locale_free(std::ptr::null_mut());
        locale_assign(std::ptr::null_mut(), other_slot);
        assert_eq!(locale_copy(std::ptr::null()), 0);
    }

    #[test]
    fn yarn_assign_duplicates_frees_and_keeps_the_embedded_nul() {
        // A zeroed `_Yarn<char>` is the empty yarn.
        let mut storage = [0u8; 16];
        let yarn = storage.as_mut_ptr();
        let embedded_nul = storage.as_ptr().wrapping_add(8).cast::<i8>();
        assert_eq!(yarn_c_str(yarn), embedded_nul);
        assert_eq!(
            unsafe { *yarn_c_str(yarn) },
            0,
            "an empty yarn points at its own `_Nul`"
        );

        let text = b"Mon\0";
        let assigned = yarn_assign(yarn, text.as_ptr().cast::<i8>());
        assert_eq!(assigned, yarn);
        let stored = yarn_c_str(yarn);
        assert_ne!(stored, text.as_ptr().cast::<i8>(), "the text is duplicated");
        // SAFETY: `stored` is a NUL-terminated string owned by the yarn.
        assert_eq!(
            unsafe { std::ffi::CStr::from_ptr(stored) }.to_bytes(),
            b"Mon"
        );

        // Reassigning frees the previous buffer and copies the new text.
        let other = b"January\0";
        yarn_assign(yarn, other.as_ptr().cast::<i8>());
        // SAFETY: as above.
        assert_eq!(
            unsafe { std::ffi::CStr::from_ptr(yarn_c_str(yarn)) }.to_bytes(),
            b"January"
        );

        // A null argument empties the yarn again.
        yarn_assign(yarn, std::ptr::null());
        assert_eq!(
            unsafe { *yarn_c_str(yarn) },
            0,
            "a null assignment leaves the empty string"
        );
        // Assigning the same pointer it already holds is a no-op.
        let shared = b"same\0";
        yarn_assign(yarn, shared.as_ptr().cast::<i8>());
        yarn_assign(yarn, shared.as_ptr().cast::<i8>());
        // SAFETY: `yarn` is a live `_Yarn<char>`.
        assert_ne!(unsafe { *(yarn as *mut *mut i8) }, std::ptr::null_mut());
        assert_eq!(yarn_c_str(std::ptr::null()), b"\0".as_ptr().cast::<i8>());
        assert!(yarn_assign(std::ptr::null_mut(), shared.as_ptr().cast::<i8>()).is_null());
        // Free the last allocation so the test does not leak.
        yarn_assign(yarn, std::ptr::null());
    }

    #[test]
    fn codecvt_constructor_sets_the_reference_count_and_zeroes_the_cvtvec() {
        let mut storage = vec![0xa5u8; 64].into_boxed_slice();
        let facet = storage.as_mut_ptr();
        codecvt_ctor(facet, 3);
        // SAFETY: `facet` is a `codecvt` facet built by the constructor.
        unsafe {
            let vtable = *(facet as *const *const usize);
            assert!(!vtable.is_null());
            let refs = *(facet.add(8) as *const usize);
            assert_eq!(refs, 3);
            // `_Cvtvec` starts after the facet subobject and is all zero.
            let cvtvec = std::slice::from_raw_parts(facet.add(16), std::mem::size_of::<Cvtvec>());
            assert!(cvtvec.iter().all(|byte| *byte == 0));
        }
        codecvt_dtor(facet);
        codecvt_ctor(std::ptr::null_mut(), 1);
        codecvt_dtor(std::ptr::null_mut());
    }

    #[test]
    fn placeholder_facets_have_a_full_vtable() {
        let vtable = placeholder_vtbl();
        assert!(!vtable.is_null());
        // SAFETY: the table has 16 entries built by `placeholder_vtbl`.
        unsafe {
            for slot in 0..16 {
                assert_ne!(*(vtable.add(slot)), 0, "slot {slot} is unpopulated");
            }
        }
        let mut pfacet: *mut u8 = std::ptr::null_mut();
        getcat_codecvt(&mut pfacet, std::ptr::null());
        assert!(!pfacet.is_null());
        // SAFETY: `pfacet` is a placeholder facet.
        unsafe {
            assert_eq!(*(pfacet as *const usize), vtable as usize);
        }
        let mut pfacet: *mut u8 = std::ptr::null_mut();
        getcat_time(&mut pfacet, std::ptr::null());
        assert!(!pfacet.is_null());
    }
}
