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
use std::sync::{Mutex, OnceLock};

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
/// `_Decref` never returns `this`: all facets are process-lifetime, so the
/// game's `delete _Target->_Decref()` (`_Facet_guard`, `_Fac_node`) becomes
/// `delete nullptr` (a no-op). Returning `this` caused the game to call
/// slot 0 on a potentially freed/zeroed object, crashing at
/// `Minecraft.Windows.exe+0x2424566` (`mov (%rcx),%r8` with null vtable).
///
/// Our facets are process-lifetime singletons, so the destructor never frees.
/// Leaking is safe; a dangling vtable pointer is not.
#[repr(C)]
pub struct FacetVtbl {
    destroy: unsafe extern "win64" fn(*mut u8),
    incref: unsafe extern "win64" fn(*mut u8),
    decref: unsafe extern "win64" fn(*mut u8) -> *mut u8,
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

/// `_Facet_base* locale::facet::_Decref()` — never returns `this`.
/// All facets are process-lifetime; returning `this` caused the game to call
/// `delete this` on a potentially freed/zeroed object, crashing at
/// `Minecraft.Windows.exe+0x2424566`. The caller's `delete nullptr` is a no-op.
unsafe extern "win64" fn facet_decref(this: *mut u8) -> *mut u8 {
    if this.is_null() {
        return std::ptr::null_mut();
    }
    // SAFETY: see `facet_refs`.
    // The count is unsigned in MSVC, so decrementing zero wraps and reports
    // "nothing to delete" (`_MT_DECR` + `== 0`). Saturating would return the
    // facet again and hand a live singleton to the deleting destructor.
    // FACETS ARE PROCESS-LIFETIME: never return `this` from `_Decref`.
    // Returning `this` causes the game to call `delete this` (vtable slot 0),
    // which frees the facet. If the facet is shared (classic locale) or
    // already freed, this is a use-after-free: the vtable pointer is null
    // and the game crashes at `image+0x2424566` (`delete _Target->_Decref()`).
    // Leaking facets is safe; a dangling vtable pointer is not.
    let refs = unsafe { &mut *facet_refs(this) };
    *refs = refs.wrapping_sub(1);
    std::ptr::null_mut()
}

unsafe extern "win64" fn facet_destroy(this: *mut u8) {
    owned_facet_destroy(this);
}

static FACET_VTBL: FacetVtbl = FacetVtbl {
    destroy: facet_destroy,
    incref: facet_incref,
    decref: facet_decref,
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

fn id_index(id: &LocaleId) -> usize {
    let current = id.id.load(Ordering::Acquire);
    if current != 0 {
        return current;
    }
    let next = ID_COUNT.fetch_add(1, Ordering::AcqRel) + 1;
    let _ = id
        .id
        .compare_exchange(0, next as usize, Ordering::AcqRel, Ordering::Acquire);
    id.id.load(Ordering::Acquire)
}

// ---------------------------------------------------------------------------
// Locale data model
// ---------------------------------------------------------------------------

/// Resolved locale data used by the reconstructed facets and iostream code.
///
/// Evidence for the C locale values: `stl/inc/xlocinfo` and the classic
/// `numpunct<char>`/`time_get`/`time_put` implementations. Named locales get
/// the decimal point, thousands separator, grouping and day/month names from
/// the CLDR/Windows NLS tables for English (en-US), German (de-DE), French
/// (fr-FR), Spanish (es-ES) and Portuguese (pt-BR); a name with a UTF-8 or
/// 65001 code page switches the conversion facet to code page 65001. Names
/// outside this set fall back to the classic C data, which is documented in
/// `docs/limitations.md`.
#[derive(Clone)]
pub struct LocaleData {
    /// Locale name as it appeared in `_Locinfo` (e.g. `C`, `en-US`,
    /// `pt_BR.UTF-8`).
    pub name: String,
    /// Windows code page (`0` for the C locale).
    pub code_page: u32,
    /// `MB_CUR_MAX`.
    pub mb_cur_max: u32,
    /// Non-zero for the C locale.
    pub is_clocale: i32,
    /// One bit per leading byte value.
    pub leadbyte: [u8; 32],
    /// `numpunct::decimal_point`.
    pub decimal_point: u8,
    /// `numpunct::thousands_sep`.
    pub thousands_sep: u8,
    /// `numpunct::grouping` (raw bytes, without the terminating NUL).
    pub grouping: Vec<u8>,
    /// `numpunct::truename`.
    pub truename: Vec<u8>,
    /// `numpunct::falsename`.
    pub falsename: Vec<u8>,
    /// Abbreviated weekday names, Sunday first.
    pub short_days: [&'static [u8]; 7],
    /// Full weekday names, Sunday first.
    pub long_days: [&'static [u8]; 7],
    /// Abbreviated month names, January first.
    pub short_months: [&'static [u8]; 12],
    /// Full month names, January first.
    pub long_months: [&'static [u8]; 12],
    /// `%p` morning/afternoon names.
    pub am: &'static [u8],
    pub pm: &'static [u8],
    /// `time_get::date_order()` characters (`'m'`, `'d'`, `'y'`).
    pub date_order: [u8; 3],
}

const EN_SHORT_DAYS: [&[u8]; 7] = [b"Sun", b"Mon", b"Tue", b"Wed", b"Thu", b"Fri", b"Sat"];
const EN_LONG_DAYS: [&[u8]; 7] = [
    b"Sunday",
    b"Monday",
    b"Tuesday",
    b"Wednesday",
    b"Thursday",
    b"Friday",
    b"Saturday",
];
const EN_SHORT_MONTHS: [&[u8]; 12] = [
    b"Jan", b"Feb", b"Mar", b"Apr", b"May", b"Jun", b"Jul", b"Aug", b"Sep", b"Oct", b"Nov", b"Dec",
];
const EN_LONG_MONTHS: [&[u8]; 12] = [
    b"January",
    b"February",
    b"March",
    b"April",
    b"May",
    b"June",
    b"July",
    b"August",
    b"September",
    b"October",
    b"November",
    b"December",
];
const DE_SHORT_DAYS: [&[u8]; 7] = [b"So", b"Mo", b"Di", b"Mi", b"Do", b"Fr", b"Sa"];
const DE_LONG_DAYS: [&[u8]; 7] = [
    b"Sonntag",
    b"Montag",
    b"Dienstag",
    b"Mittwoch",
    b"Donnerstag",
    b"Freitag",
    b"Samstag",
];
const DE_SHORT_MONTHS: [&[u8]; 12] = [
    b"Jan", b"Feb", b"M\xe4r", b"Apr", b"Mai", b"Jun", b"Jul", b"Aug", b"Sep", b"Okt", b"Nov",
    b"Dez",
];
const DE_LONG_MONTHS: [&[u8]; 12] = [
    b"Januar",
    b"Februar",
    b"M\xe4rz",
    b"April",
    b"Mai",
    b"Juni",
    b"Juli",
    b"August",
    b"September",
    b"Oktober",
    b"November",
    b"Dezember",
];
const FR_SHORT_DAYS: [&[u8]; 7] = [
    b"dim.", b"lun.", b"mar.", b"mer.", b"jeu.", b"ven.", b"sam.",
];
const FR_LONG_DAYS: [&[u8]; 7] = [
    b"dimanche",
    b"lundi",
    b"mardi",
    b"mercredi",
    b"jeudi",
    b"vendredi",
    b"samedi",
];
const FR_SHORT_MONTHS: [&[u8]; 12] = [
    b"janv.",
    b"f\xe9vr.",
    b"mars",
    b"avr.",
    b"mai",
    b"juin",
    b"juil.",
    b"ao\xfbt",
    b"sept.",
    b"oct.",
    b"nov.",
    b"d\xe9c.",
];
const FR_LONG_MONTHS: [&[u8]; 12] = [
    b"janvier",
    b"f\xe9vrier",
    b"mars",
    b"avril",
    b"mai",
    b"juin",
    b"juillet",
    b"ao\xfbt",
    b"septembre",
    b"octobre",
    b"novembre",
    b"d\xe9cembre",
];
const ES_SHORT_DAYS: [&[u8]; 7] = [b"dom", b"lun", b"mar", b"mi\xe9", b"jue", b"vie", b"s\xe1b"];
const ES_LONG_DAYS: [&[u8]; 7] = [
    b"domingo",
    b"lunes",
    b"martes",
    b"mi\xe9rcoles",
    b"jueves",
    b"viernes",
    b"s\xe1bado",
];
const ES_SHORT_MONTHS: [&[u8]; 12] = [
    b"ene", b"feb", b"mar", b"abr", b"may", b"jun", b"jul", b"ago", b"sep", b"oct", b"nov", b"dic",
];
const ES_LONG_MONTHS: [&[u8]; 12] = [
    b"enero",
    b"febrero",
    b"marzo",
    b"abril",
    b"mayo",
    b"junio",
    b"julio",
    b"agosto",
    b"septiembre",
    b"octubre",
    b"noviembre",
    b"diciembre",
];
const PT_SHORT_DAYS: [&[u8]; 7] = [b"dom", b"seg", b"ter", b"qua", b"qui", b"sex", b"s\xe1b"];
const PT_LONG_DAYS: [&[u8]; 7] = [
    b"domingo",
    b"segunda-feira",
    b"ter\xe7a-feira",
    b"quarta-feira",
    b"quinta-feira",
    b"sexta-feira",
    b"s\xe1bado",
];
const PT_SHORT_MONTHS: [&[u8]; 12] = [
    b"jan", b"fev", b"mar", b"abr", b"mai", b"jun", b"jul", b"ago", b"set", b"out", b"nov", b"dez",
];
const PT_LONG_MONTHS: [&[u8]; 12] = [
    b"janeiro",
    b"fevereiro",
    b"mar\xe7o",
    b"abril",
    b"maio",
    b"junho",
    b"julho",
    b"agosto",
    b"setembro",
    b"outubro",
    b"novembro",
    b"dezembro",
];

/// Classic C-locale data.
pub fn classic_locale_data() -> LocaleData {
    LocaleData {
        name: "C".to_owned(),
        code_page: 0,
        mb_cur_max: 1,
        is_clocale: 1,
        leadbyte: [0; 32],
        decimal_point: b'.',
        thousands_sep: b',',
        grouping: Vec::new(),
        truename: b"true".to_vec(),
        falsename: b"false".to_vec(),
        short_days: EN_SHORT_DAYS,
        long_days: EN_LONG_DAYS,
        short_months: EN_SHORT_MONTHS,
        long_months: EN_LONG_MONTHS,
        am: b"AM",
        pm: b"PM",
        date_order: *b"mdy",
    }
}

/// Resolve a locale name into data. See [`LocaleData`] for the supported set.
pub fn locale_data_for_name(name: &str) -> LocaleData {
    let trimmed = name.trim();
    if trimmed.is_empty()
        || trimmed.eq_ignore_ascii_case("C")
        || trimmed.eq_ignore_ascii_case("POSIX")
    {
        return classic_locale_data();
    }
    let lower = trimmed.to_ascii_lowercase();
    let utf8 = lower.contains("utf-8")
        || lower.contains("utf8")
        || lower.contains(".65001")
        || lower.contains("codepage 65001");
    let language = lower
        .split(['.', '@', '_', '-', ' '])
        .next()
        .unwrap_or("en");
    let mut data = classic_locale_data();
    data.name = trimmed.to_owned();
    data.is_clocale = 0;
    data.code_page = if utf8 { 65001 } else { 1252 };
    data.mb_cur_max = if utf8 { 4 } else { 1 };
    if utf8 {
        for byte in 0xC2u8..=0xF4 {
            data.leadbyte[(byte / 8) as usize] |= 1 << (byte % 8);
        }
    }
    data.grouping = vec![3];
    match language {
        "de" => {
            data.decimal_point = b',';
            data.thousands_sep = b'.';
            data.short_days = DE_SHORT_DAYS;
            data.long_days = DE_LONG_DAYS;
            data.short_months = DE_SHORT_MONTHS;
            data.long_months = DE_LONG_MONTHS;
            data.date_order = *b"dmy";
        }
        "fr" => {
            data.decimal_point = b',';
            data.thousands_sep = b' ';
            data.short_days = FR_SHORT_DAYS;
            data.long_days = FR_LONG_DAYS;
            data.short_months = FR_SHORT_MONTHS;
            data.long_months = FR_LONG_MONTHS;
            data.date_order = *b"dmy";
        }
        "es" => {
            data.decimal_point = b',';
            data.thousands_sep = b'.';
            data.short_days = ES_SHORT_DAYS;
            data.long_days = ES_LONG_DAYS;
            data.short_months = ES_SHORT_MONTHS;
            data.long_months = ES_LONG_MONTHS;
            data.date_order = *b"dmy";
        }
        "pt" => {
            data.decimal_point = b',';
            data.thousands_sep = b'.';
            data.short_days = PT_SHORT_DAYS;
            data.long_days = PT_LONG_DAYS;
            data.short_months = PT_SHORT_MONTHS;
            data.long_months = PT_LONG_MONTHS;
            data.date_order = *b"dmy";
        }
        _ => {
            // English and unknown Western locales use the English names and
            // the US separators; unknown languages keep English names.
            data.decimal_point = b'.';
            data.thousands_sep = b',';
            data.date_order = *b"mdy";
        }
    }
    data
}

/// Resolve a `_Locinfo` pointer's locale name (null means classic).
pub fn locale_data_of_locinfo(locinfo: *const u8) -> LocaleData {
    if locinfo.is_null() {
        return classic_locale_data();
    }
    let name = locinfo_getname(locinfo);
    if name.is_null() {
        return classic_locale_data();
    }
    // SAFETY: `_Getname()` returns a NUL-terminated string owned by the
    // `_Locinfo` (or the embedded NUL).
    let text = unsafe { std::ffi::CStr::from_ptr(name) }
        .to_string_lossy()
        .into_owned();
    locale_data_for_name(&text)
}

// ---------------------------------------------------------------------------
// Facet allocation and destruction
// ---------------------------------------------------------------------------

/// Sizes of heap-allocated facets we own, so the deleting destructor (vtable
/// slot 0) can free exactly the block it was given. Static facets are absent
/// from this table and their destructor is a no-op.
static OWNED_FACETS: Mutex<Option<std::collections::HashMap<usize, (usize, usize)>>> =
    Mutex::new(None);

fn register_owned_facet(pointer: usize, size: usize, align: usize) {
    let mut guard = OWNED_FACETS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    guard
        .get_or_insert_with(std::collections::HashMap::new)
        .insert(pointer, (size, align));
}

fn unregister_owned_facet(pointer: usize) -> Option<(usize, usize)> {
    let mut guard = OWNED_FACETS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    guard.as_mut().and_then(|map| map.remove(&pointer))
}

/// Allocate an aligned facet block and move `value` into it.
pub(crate) fn alloc_facet<T>(value: T) -> *mut T {
    let layout = std::alloc::Layout::new::<T>();
    // SAFETY: the layout has non-zero size (all facets are polymorphic).
    let raw = unsafe { std::alloc::alloc(layout) };
    if raw.is_null() {
        std::alloc::handle_alloc_error(layout);
    }
    let pointer = raw.cast::<T>();
    // SAFETY: `pointer` is aligned and uninitialised.
    unsafe { pointer.write(value) };
    register_owned_facet(pointer as usize, layout.size(), layout.align());
    pointer
}

/// Free a facet created by [`alloc_facet`] after running its destructor.
pub(crate) unsafe fn dealloc_facet<T>(pointer: *mut T) {
    if pointer.is_null() {
        return;
    }
    // SAFETY: the caller guarantees the pointer came from `alloc_facet` with
    // the matching type and is still live.
    unsafe {
        if unregister_owned_facet(pointer as usize).is_some() {
            std::ptr::drop_in_place(pointer);
            std::alloc::dealloc(
                pointer.cast::<u8>(),
                std::alloc::Layout::from_size_align_unchecked(
                    std::mem::size_of::<T>(),
                    std::mem::align_of::<T>(),
                ),
            );
        }
    }
}

/// Generic deleting destructor: frees registered facet blocks, ignores static
/// facets. Used by vtable slot 0 for facets without owned resources.
unsafe extern "win64" fn owned_facet_destroy(this: *mut u8) {
    if this.is_null() {
        return;
    }
    if let Some((size, align)) = unregister_owned_facet(this as usize) {
        // SAFETY: the block was allocated with this exact layout. Owned
        // resources are released by the type-specific destructor before this
        // function is used, or there are none.
        unsafe {
            std::alloc::dealloc(
                this,
                std::alloc::Layout::from_size_align_unchecked(size, align),
            )
        };
    }
}

fn set_facet_refcount(pointer: *mut u8, refs: usize) {
    if pointer.is_null() {
        return;
    }
    // SAFETY: as above.
    unsafe { *(pointer.add(8) as *mut usize) = refs }
}

/// Destructor for a facet with no own heap fields.
unsafe extern "win64" fn simple_facet_destroy(this: *mut u8) {
    owned_facet_destroy(this);
}

// ---------------------------------------------------------------------------
// MSVC std::string return helper (numpunct virtuals)
// ---------------------------------------------------------------------------

/// Writes a MSVC `std::string` (32 bytes, SSO threshold 15) into `result`.
///
/// Layout (MSVC x64): `+0x00` union (`_Bx._Buf[16]` or `_Bx._Ptr`),
/// `+0x10` size, `+0x18` capacity. Short strings live inline; longer ones use
/// the runtime heap. Used only by the `numpunct` virtuals whose C++ signature
/// returns `std::string` by value.
fn write_msvc_string(result: *mut u8, text: &[u8]) {
    if result.is_null() {
        return;
    }
    // SAFETY: `result` points at the caller's 32-byte return buffer.
    unsafe {
        std::ptr::write_bytes(result, 0, 32);
        if text.len() <= 15 {
            std::ptr::copy_nonoverlapping(text.as_ptr(), result, text.len());
            *result.add(text.len()) = 0;
            std::ptr::write_unaligned(result.add(0x10) as *mut usize, text.len());
            std::ptr::write_unaligned(result.add(0x18) as *mut usize, 15);
        } else {
            let memory = crate::heap::malloc(text.len() + 1);
            if memory.is_null() {
                // Allocation failure: return an empty SSO string.
                std::ptr::write_unaligned(result.add(0x10) as *mut usize, 0);
                std::ptr::write_unaligned(result.add(0x18) as *mut usize, 15);
                return;
            }
            std::ptr::copy_nonoverlapping(text.as_ptr(), memory, text.len());
            *memory.add(text.len()) = 0;
            std::ptr::write_unaligned(result as *mut *mut u8, memory);
            std::ptr::write_unaligned(result.add(0x10) as *mut usize, text.len());
            std::ptr::write_unaligned(result.add(0x18) as *mut usize, text.len());
        }
    }
}

// ---------------------------------------------------------------------------
// numpunct<char> facet
// ---------------------------------------------------------------------------

/// `numpunct<char>`: facet header followed by the resolved locale data.
#[repr(C)]
struct NumpunctFacet {
    vtable: *const usize,
    myrefs: usize,
    data: LocaleData,
}

unsafe fn numpunct_data(this: *const u8) -> Option<&'static LocaleData> {
    if this.is_null() {
        return None;
    }
    // SAFETY: the pointer comes from a `NumpunctFacet` vtable call.
    Some(unsafe { &(*(this as *const NumpunctFacet)).data })
}

unsafe extern "win64" fn numpunct_decimal_point(this: *mut u8) -> i8 {
    numpunct_data(this)
        .map(|data| data.decimal_point as i8)
        .unwrap_or(b'.' as i8)
}

unsafe extern "win64" fn numpunct_thousands_sep(this: *mut u8) -> i8 {
    numpunct_data(this)
        .map(|data| data.thousands_sep as i8)
        .unwrap_or(b',' as i8)
}

unsafe extern "win64" fn numpunct_grouping(result: *mut u8, this: *const u8) {
    let text: &[u8] = numpunct_data(this)
        .map(|data| data.grouping.as_slice())
        .unwrap_or(&[]);
    write_msvc_string(result, text);
}

unsafe extern "win64" fn numpunct_truename(result: *mut u8, this: *const u8) {
    let text: &[u8] = numpunct_data(this)
        .map(|data| data.truename.as_slice())
        .unwrap_or(b"true");
    write_msvc_string(result, text);
}

unsafe extern "win64" fn numpunct_falsename(result: *mut u8, this: *const u8) {
    let text: &[u8] = numpunct_data(this)
        .map(|data| data.falsename.as_slice())
        .unwrap_or(b"false");
    write_msvc_string(result, text);
}

unsafe extern "win64" fn numpunct_destroy(this: *mut u8) {
    // Drops the owned `LocaleData` (Vecs) and frees the block.
    // SAFETY: the pointer came from `alloc_facet<NumpunctFacet>`.
    unsafe { dealloc_facet(this as *mut NumpunctFacet) }
}

fn numpunct_vtbl() -> *const usize {
    static TABLE: OnceLock<[usize; 8]> = OnceLock::new();
    TABLE
        .get_or_init(|| {
            [
                numpunct_destroy as *const () as usize,
                facet_incref as *const () as usize,
                facet_decref as *const () as usize,
                numpunct_decimal_point as *const () as usize,
                numpunct_thousands_sep as *const () as usize,
                numpunct_grouping as *const () as usize,
                numpunct_truename as *const () as usize,
                numpunct_falsename as *const () as usize,
            ]
        })
        .as_ptr()
}

fn alloc_numpunct_facet(data: LocaleData) -> *mut u8 {
    let facet = alloc_facet(NumpunctFacet {
        vtable: numpunct_vtbl(),
        myrefs: 1,
        data,
    });
    facet as *mut u8
}

/// Returns the locale data for an `ios_base::_Ploc` slot: the numpunct facet
/// data when present, otherwise the `_Locimp` data (classic fallback).
pub fn numpunct_data_of_locale_slot(ploc: *const u8) -> LocaleData {
    if ploc.is_null() {
        return classic_locale_data();
    }
    let imp = locale_imp(ploc);
    numpunct_data_of_locimp(imp)
        .cloned()
        .unwrap_or_else(|| locimp_data(imp))
}

/// Reads the numpunct data of the facet published at `locale`'s id.
pub fn numpunct_data_of_locimp(locimp: *const u8) -> Option<&'static LocaleData> {
    let facet = locimp_facet(locimp, id_index(&ID_NUMPUNCT));
    if facet == 0 {
        return None;
    }
    // SAFETY: the locale stores a `NumpunctFacet` under the numpunct id.
    unsafe { numpunct_data(facet as *const u8) }
}

// ---------------------------------------------------------------------------
// collate<char> facet
// ---------------------------------------------------------------------------

#[repr(C)]
struct CollateFacet {
    vtable: *const usize,
    myrefs: usize,
    data: LocaleData,
}

unsafe extern "win64" fn collate_compare(
    this: *const u8,
    first1: *const i8,
    last1: *const i8,
    first2: *const i8,
    last2: *const i8,
) -> i32 {
    let _ = this;
    if first1.is_null() || first2.is_null() {
        return 0;
    }
    let len1 = if last1.is_null() {
        0
    } else {
        (last1 as usize).saturating_sub(first1 as usize)
    };
    let len2 = if last2.is_null() {
        0
    } else {
        (last2 as usize).saturating_sub(first2 as usize)
    };
    // SAFETY: the caller passes ranges `[first,last)` it owns.
    let left = unsafe { std::slice::from_raw_parts(first1 as *const u8, len1) };
    let right = unsafe { std::slice::from_raw_parts(first2 as *const u8, len2) };
    match left.cmp(right) {
        std::cmp::Ordering::Less => -1,
        std::cmp::Ordering::Equal => 0,
        std::cmp::Ordering::Greater => 1,
    }
}

unsafe extern "win64" fn collate_transform(
    result: *mut u8,
    _this: *const u8,
    first: *const i8,
    last: *const i8,
) {
    let len = if first.is_null() || last.is_null() {
        0
    } else {
        (last as usize).saturating_sub(first as usize)
    };
    // SAFETY: the caller passes a readable range.
    let bytes = if len == 0 {
        &[][..]
    } else {
        unsafe { std::slice::from_raw_parts(first as *const u8, len) }
    };
    write_msvc_string(result, bytes);
}

unsafe extern "win64" fn collate_hash(this: *const u8, first: *const i8, last: *const i8) -> u32 {
    let _ = this;
    if first.is_null() || last.is_null() {
        return 0;
    }
    let len = (last as usize).saturating_sub(first as usize);
    // SAFETY: the caller passes a readable range.
    let bytes = unsafe { std::slice::from_raw_parts(first as *const u8, len) };
    // FNV-1a, a stable hash over the transformed bytes.
    let mut hash: u32 = 0x811c9dc5;
    for &byte in bytes {
        hash ^= u32::from(byte);
        hash = hash.wrapping_mul(0x01000193);
    }
    hash
}

unsafe extern "win64" fn collate_destroy(this: *mut u8) {
    // SAFETY: the pointer came from `alloc_facet<CollateFacet>`.
    unsafe { dealloc_facet(this as *mut CollateFacet) }
}

fn collate_vtbl() -> *const usize {
    static TABLE: OnceLock<[usize; 6]> = OnceLock::new();
    TABLE
        .get_or_init(|| {
            [
                collate_destroy as *const () as usize,
                facet_incref as *const () as usize,
                facet_decref as *const () as usize,
                collate_compare as *const () as usize,
                collate_transform as *const () as usize,
                collate_hash as *const () as usize,
            ]
        })
        .as_ptr()
}

fn alloc_collate_facet(data: LocaleData) -> *mut u8 {
    alloc_facet(CollateFacet {
        vtable: collate_vtbl(),
        myrefs: 1,
        data,
    }) as *mut u8
}

/// Reads the collate facet behavior for tests.
pub fn collate_compare_of(facet: *const u8, left: &[u8], right: &[u8]) -> i32 {
    let table = unsafe { *(facet as *const *const usize) };
    // SAFETY: slot 3 is `do_compare`.
    let function: unsafe extern "win64" fn(
        *const u8,
        *const i8,
        *const i8,
        *const i8,
        *const i8,
    ) -> i32 = unsafe { std::mem::transmute(*table.add(3)) };
    // SAFETY: the slices are valid ranges.
    unsafe {
        function(
            facet,
            left.as_ptr() as *const i8,
            left.as_ptr().add(left.len()) as *const i8,
            right.as_ptr() as *const i8,
            right.as_ptr().add(right.len()) as *const i8,
        )
    }
}

// ---------------------------------------------------------------------------
// codecvt<wchar_t, char, mbstate_t> facet
// ---------------------------------------------------------------------------

// `codecvt_base::result` values (`stl/inc/xlocale`).
const CVT_OK: i32 = 0;
const CVT_PARTIAL: i32 = 1;
const CVT_ERROR: i32 = 2;
const CVT_NOCONV: i32 = 3;

/// `codecvt<wchar_t, char, mbstate_t>`: facet header followed by `_Cvtvec` at
/// `+0x10` (the exact MSVC layout; `sizeof == 0x3c`).
#[repr(C)]
struct CodecvtFacet {
    vtable: *const usize,
    myrefs: usize,
    cvt: Cvtvec,
}

fn codecvt_page(this: *const u8) -> u32 {
    if this.is_null() {
        return 0;
    }
    // SAFETY: every codecvt facet has `_Cvt` at `+0x10`.
    unsafe { *(this.add(16) as *const u32) }
}

fn cp1252_to_unicode(byte: u8) -> u16 {
    const HIGH: [u16; 32] = [
        0x20AC, 0x0081, 0x201A, 0x0192, 0x201E, 0x2026, 0x2020, 0x2021, 0x02C6, 0x2030, 0x0160,
        0x2039, 0x0152, 0x008D, 0x017D, 0x008F, 0x0090, 0x2018, 0x2019, 0x201C, 0x201D, 0x2022,
        0x2013, 0x2014, 0x02DC, 0x2122, 0x0161, 0x203A, 0x0153, 0x009D, 0x017E, 0x0178,
    ];
    if (0x80..=0x9F).contains(&byte) {
        HIGH[(byte - 0x80) as usize]
    } else {
        u16::from(byte)
    }
}

fn unicode_to_cp1252(code: u16) -> Option<u8> {
    if code < 0x80 || (0xA0..=0xFF).contains(&code) {
        return Some(code as u8);
    }
    const HIGH: [u16; 32] = [
        0x20AC, 0x0081, 0x201A, 0x0192, 0x201E, 0x2026, 0x2020, 0x2021, 0x02C6, 0x2030, 0x0160,
        0x2039, 0x0152, 0x008D, 0x017D, 0x008F, 0x0090, 0x2018, 0x2019, 0x201C, 0x201D, 0x2022,
        0x2013, 0x2014, 0x02DC, 0x2122, 0x0161, 0x203A, 0x0153, 0x009D, 0x017E, 0x0178,
    ];
    HIGH.iter()
        .position(|&value| value == code)
        .map(|index| index as u8 + 0x80)
}

/// Decodes one UTF-8 sequence from `bytes`. Returns `(code point, length)`,
/// `None` for an incomplete sequence at the end, or `Some((0, 0))` for an
/// invalid sequence.
fn decode_utf8(bytes: &[u8]) -> Option<(u32, usize)> {
    let first = *bytes.first()?;
    let (length, initial) = match first {
        0x00..=0x7F => return Some((u32::from(first), 1)),
        0xC2..=0xDF => (2, u32::from(first & 0x1F)),
        0xE0..=0xEF => (3, u32::from(first & 0x0F)),
        0xF0..=0xF4 => (4, u32::from(first & 0x07)),
        _ => return Some((0, 0)),
    };
    if bytes.len() < length {
        if bytes[1..].iter().all(|byte| (*byte & 0xC0) == 0x80) {
            return None;
        }
        return Some((0, 0));
    }
    let mut code = initial;
    for &byte in &bytes[1..length] {
        if (byte & 0xC0) != 0x80 {
            return Some((0, 0));
        }
        code = (code << 6) | u32::from(byte & 0x3F);
    }
    // Reject overlong encodings, surrogates and out-of-range values.
    let minimum = match length {
        2 => 0x80,
        3 => 0x800,
        _ => 0x10000,
    };
    if code < minimum || code > 0x10FFFF || (0xD800..=0xDFFF).contains(&code) {
        return Some((0, 0));
    }
    Some((code, length))
}

fn encode_utf8(code: u32, out: &mut [u8; 4]) -> usize {
    if code <= 0x7F {
        out[0] = code as u8;
        1
    } else if code <= 0x7FF {
        out[0] = 0xC0 | (code >> 6) as u8;
        out[1] = 0x80 | (code & 0x3F) as u8;
        2
    } else if code <= 0xFFFF {
        out[0] = 0xE0 | (code >> 12) as u8;
        out[1] = 0x80 | ((code >> 6) & 0x3F) as u8;
        out[2] = 0x80 | (code & 0x3F) as u8;
        3
    } else {
        out[0] = 0xF0 | (code >> 18) as u8;
        out[1] = 0x80 | ((code >> 12) & 0x3F) as u8;
        out[2] = 0x80 | ((code >> 6) & 0x3F) as u8;
        out[3] = 0x80 | (code & 0x3F) as u8;
        4
    }
}

/// Reads one `wchar_t` (UTF-16) from `units`; returns `(scalar, consumed)` or
/// `None` when the next code point cannot be decoded (lone surrogate).
fn next_wide(units: &[u16]) -> Option<(u32, usize)> {
    let first = *units.first()?;
    if (0xD800..=0xDBFF).contains(&first) {
        let low = *units.get(1)?;
        if (0xDC00..=0xDFFF).contains(&low) {
            let code = 0x10000 + ((u32::from(first) - 0xD800) << 10) + (u32::from(low) - 0xDC00);
            Some((code, 2))
        } else {
            None
        }
    } else if (0xDC00..=0xDFFF).contains(&first) {
        None
    } else {
        Some((u32::from(first), 1))
    }
}

unsafe extern "win64" fn codecvt_do_out(
    this: *mut u8,
    _state: *mut u8,
    first1: *const u16,
    last1: *const u16,
    next1: *mut *const u16,
    first2: *mut i8,
    last2: *mut i8,
    next2: *mut *mut i8,
) -> i32 {
    let page = codecvt_page(this);
    let mut to = first2;
    let end_to = last2 as usize;
    let mut result = CVT_OK;
    if first1.is_null() || last1.is_null() {
        if !next1.is_null() {
            unsafe { *next1 = first1 }
        }
        if !next2.is_null() {
            unsafe { *next2 = to }
        }
        return CVT_NOCONV;
    }
    let total_units = (last1 as usize).saturating_sub(first1 as usize) / 2;
    let units = unsafe { std::slice::from_raw_parts(first1, total_units) };
    let mut index = 0usize;
    while index < units.len() {
        let Some((code, consumed)) = next_wide(&units[index..]) else {
            result = CVT_ERROR;
            break;
        };
        if page == 65001 {
            let mut encoded = [0u8; 4];
            let length = encode_utf8(code, &mut encoded);
            if (to as usize) + length > end_to {
                result = CVT_PARTIAL;
                break;
            }
            for &byte in &encoded[..length] {
                unsafe { *to = byte as i8 };
                to = unsafe { to.add(1) };
            }
        } else if page == 1252 {
            if to as usize >= end_to {
                result = CVT_PARTIAL;
                break;
            }
            match unicode_to_cp1252(code as u16) {
                Some(byte) if code <= 0xFFFF => unsafe {
                    *to = byte as i8;
                    to = to.add(1);
                },
                _ => {
                    result = CVT_ERROR;
                    break;
                }
            }
        } else {
            // C locale: wchar_t values up to 0xFF map one to one.
            if to as usize >= end_to {
                result = CVT_PARTIAL;
                break;
            }
            if code > 0xFF {
                result = CVT_ERROR;
                break;
            }
            unsafe {
                *to = code as i8;
                to = to.add(1);
            }
        }
        index += consumed;
    }
    let from = unsafe { first1.add(index) };
    if !next1.is_null() {
        unsafe { *next1 = from }
    }
    if !next2.is_null() {
        unsafe { *next2 = to }
    }
    result
}

unsafe extern "win64" fn codecvt_do_in(
    this: *mut u8,
    _state: *mut u8,
    first1: *const i8,
    last1: *const i8,
    next1: *mut *const i8,
    first2: *mut u16,
    last2: *mut u16,
    next2: *mut *mut u16,
) -> i32 {
    let page = codecvt_page(this);
    if first1.is_null() || last1.is_null() {
        if !next1.is_null() {
            unsafe { *next1 = first1 }
        }
        if !next2.is_null() {
            unsafe { *next2 = first2 }
        }
        return CVT_OK;
    }
    let total = (last1 as usize).saturating_sub(first1 as usize);
    let bytes = unsafe { std::slice::from_raw_parts(first1 as *const u8, total) };
    let mut index = 0usize;
    let mut to = first2;
    let end_to = last2 as usize;
    let mut result = CVT_OK;
    while index < bytes.len() {
        if (to as usize) + 2 > end_to {
            result = CVT_PARTIAL;
            break;
        }
        if page == 65001 {
            match decode_utf8(&bytes[index..]) {
                None => {
                    result = CVT_PARTIAL;
                    break;
                }
                Some((0, 0)) => {
                    result = CVT_ERROR;
                    break;
                }
                Some((code, length)) => {
                    if code > 0xFFFF {
                        if (to as usize) + 4 > end_to {
                            result = CVT_PARTIAL;
                            break;
                        }
                        let code = code - 0x10000;
                        unsafe {
                            *to = (0xD800 + (code >> 10)) as u16;
                            *to.add(1) = (0xDC00 + (code & 0x3FF)) as u16;
                            to = to.add(2);
                        }
                    } else {
                        if (0xD800..=0xDFFF).contains(&code) {
                            result = CVT_ERROR;
                            break;
                        }
                        unsafe {
                            *to = code as u16;
                            to = to.add(1);
                        }
                    }
                    index += length;
                }
            }
        } else if page == 1252 {
            unsafe {
                *to = cp1252_to_unicode(bytes[index]);
                to = to.add(1);
            }
            index += 1;
        } else {
            unsafe {
                *to = u16::from(bytes[index]);
                to = to.add(1);
            }
            index += 1;
        }
    }
    if !next1.is_null() {
        unsafe { *next1 = first1.add(index) }
    }
    if !next2.is_null() {
        unsafe { *next2 = to }
    }
    result
}

unsafe extern "win64" fn codecvt_do_unshift(
    this: *mut u8,
    state: *mut u8,
    _first2: *mut i8,
    _last2: *mut i8,
    next2: *mut *mut i8,
) -> i32 {
    let _ = codecvt_page(this);
    if !state.is_null() {
        // SAFETY: `mbstate_t` is 8 bytes; reset it after flushing.
        unsafe { std::ptr::write_bytes(state, 0, 8) }
    }
    if !next2.is_null() {
        unsafe { *next2 = _first2 }
    }
    // The supported code pages are stateless: there is nothing to flush.
    CVT_NOCONV
}

unsafe extern "win64" fn codecvt_do_encoding(this: *mut u8) -> i32 {
    if codecvt_page(this) == 65001 {
        0 // variable-length
    } else {
        1
    }
}

unsafe extern "win64" fn codecvt_do_always_noconv(_this: *mut u8) -> u8 {
    // `wchar_t` and `char` are different element types, so never noconv.
    0
}

unsafe extern "win64" fn codecvt_do_length(
    this: *mut u8,
    state: *mut u8,
    first1: *const i8,
    last1: *const i8,
    max: usize,
) -> i32 {
    if first1.is_null() || last1.is_null() {
        return 0;
    }
    let page = codecvt_page(this);
    let total = (last1 as usize).saturating_sub(first1 as usize);
    let bytes = unsafe { std::slice::from_raw_parts(first1 as *const u8, total) };
    let mut index = 0usize;
    let mut chars = 0usize;
    while chars < max && index < bytes.len() {
        if page == 65001 {
            match decode_utf8(&bytes[index..]) {
                None => break,
                Some((0, 0)) => break,
                Some((code, length)) => {
                    if code > 0xFFFF && chars + 2 > max {
                        break;
                    }
                    index += length;
                    chars += if code > 0xFFFF { 2 } else { 1 };
                }
            }
        } else {
            index += 1;
            chars += 1;
        }
    }
    if !state.is_null() {
        // Stateless pages have no pending state at a complete boundary.
        unsafe { std::ptr::write_bytes(state, 0, 8) }
    }
    index as i32
}

unsafe extern "win64" fn codecvt_do_max_length(this: *mut u8) -> i32 {
    if codecvt_page(this) == 65001 {
        4
    } else {
        1
    }
}

fn codecvt_vtbl() -> *const usize {
    static TABLE: OnceLock<[usize; 10]> = OnceLock::new();
    TABLE
        .get_or_init(|| {
            [
                simple_facet_destroy as *const () as usize,
                facet_incref as *const () as usize,
                facet_decref as *const () as usize,
                codecvt_do_out as *const () as usize,
                codecvt_do_in as *const () as usize,
                codecvt_do_unshift as *const () as usize,
                codecvt_do_encoding as *const () as usize,
                codecvt_do_always_noconv as *const () as usize,
                codecvt_do_length as *const () as usize,
                codecvt_do_max_length as *const () as usize,
            ]
        })
        .as_ptr()
}

fn alloc_codecvt_facet(data: &LocaleData) -> *mut u8 {
    let cvt = Cvtvec {
        page: data.code_page,
        mbcurmax: data.mb_cur_max,
        isclocale: data.is_clocale,
        leadbyte: data.leadbyte,
    };
    alloc_facet(CodecvtFacet {
        vtable: codecvt_vtbl(),
        myrefs: 1,
        cvt,
    }) as *mut u8
}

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
    register_owned_facet(base as usize, LOCIMP_ALLOC, std::mem::align_of::<Locimp>());
    Box::into_raw(storage) as *mut Locimp
}

/// Data registry keyed by `_Locimp*`, kept out of the object because the
/// target reads other offsets of `_Locimp` (notably `+0x28`) as zero/string
/// fields and we must not disturb that layout.
static LOCIMP_DATA: Mutex<Option<std::collections::HashMap<usize, LocaleData>>> = Mutex::new(None);

fn set_locimp_data(locimp: *mut Locimp, data: LocaleData) {
    let mut guard = LOCIMP_DATA
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    guard
        .get_or_insert_with(std::collections::HashMap::new)
        .insert(locimp as usize, data);
}

/// Returns a copy of the data associated with a `_Locimp` (classic if none).
pub fn locimp_data(locimp: *const u8) -> LocaleData {
    if locimp.is_null() {
        return classic_locale_data();
    }
    let guard = LOCIMP_DATA
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    guard
        .as_ref()
        .and_then(|map| map.get(&(locimp as usize)).cloned())
        .unwrap_or_else(classic_locale_data)
}

fn locimp_facet(locimp: *const u8, id: usize) -> usize {
    if locimp.is_null() || id == 0 {
        return 0;
    }
    let imp = locimp as *const Locimp;
    // SAFETY: `locimp` is a `_Locimp` created by this module.
    unsafe {
        if id < (*imp).nfacets && !(*imp).fp.is_null() {
            *(*imp).fp.add(id)
        } else {
            0
        }
    }
}

/// Adds a facet created by this module to a `_Locimp` under its locale id.
fn add_new_facet(locimp: *mut Locimp, facet: *mut u8, id: usize) {
    if locimp.is_null() || facet.is_null() {
        return;
    }
    // The facet starts with one reference held by the locale.
    locimp_addfac(locimp as *mut u8, facet, id);
    set_facet_refcount(facet, 1);
}

fn fill_classic_facets(imp: *mut Locimp, data: &LocaleData) {
    add_new_facet(imp, alloc_ctype_facet(), id_index(&ID_CTYPE));
    add_new_facet(imp, alloc_codecvt_facet(data), id_index(&ID_CODECVT));
    add_new_facet(
        imp,
        alloc_collate_facet(data.clone()),
        id_index(&ID_COLLATE),
    );
    add_new_facet(
        imp,
        alloc_numpunct_facet(data.clone()),
        id_index(&ID_NUMPUNCT),
    );
    add_new_facet(
        imp,
        crate::msvcpp_time::alloc_time_get_facet(data.clone()),
        id_index(&ID_TIME_GET),
    );
    add_new_facet(
        imp,
        crate::msvcpp_time::alloc_time_put_facet(data.clone()),
        id_index(&ID_TIME_PUT),
    );
}

fn global_locimp() -> *mut Locimp {
    static PTR: OnceLock<usize> = OnceLock::new();
    let addr = *PTR.get_or_init(|| {
        let base = alloc_locimp();
        let data = classic_locale_data();
        set_locimp_data(base, data.clone());
        // SAFETY: `base` is the leaked singleton; the MSVC runtime treats the
        // global `_Locimp` as a process-lifetime object.
        unsafe {
            (*base).global = 1;
            (*base).cat = LC_ALL;
        }
        fill_classic_facets(base, &data);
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
        let data = locimp_data(right);
        set_locimp_data(copy, data.clone());
        // Copy the facet vector and take one reference per facet, like MSVC.
        let source = right as *const Locimp;
        // SAFETY: `source` is a live `_Locimp`.
        let (fp, nfacets) = unsafe { ((*source).fp, (*source).nfacets) };
        if !fp.is_null() && nfacets > 0 {
            // SAFETY: the vector holds `nfacets` entries.
            let entries = unsafe { std::slice::from_raw_parts(fp, nfacets) };
            for (id, &facet) in entries.iter().enumerate() {
                if facet != 0 {
                    locimp_addfac(copy as *mut u8, facet as *mut u8, id);
                }
            }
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
    locinfo: *const u8,
    category: i32,
    target: *mut u8,
    _other: *const u8,
) -> *mut u8 {
    let imp = if target.is_null() {
        alloc_locimp()
    } else {
        target as *mut Locimp
    };
    let data = locale_data_of_locinfo(locinfo);
    set_locimp_data(imp, data.clone());
    // SAFETY: `imp` is a `_Locimp` from this module.
    unsafe {
        (*imp).cat |= category;
    }
    if category & LC_CTYPE != 0 {
        add_new_facet(imp, alloc_ctype_facet(), id_index(&ID_CTYPE));
        add_new_facet(imp, alloc_codecvt_facet(&data), id_index(&ID_CODECVT));
    }
    if category & LC_COLLATE != 0 {
        add_new_facet(
            imp,
            alloc_collate_facet(data.clone()),
            id_index(&ID_COLLATE),
        );
    }
    if category & LC_NUMERIC != 0 {
        add_new_facet(
            imp,
            alloc_numpunct_facet(data.clone()),
            id_index(&ID_NUMPUNCT),
        );
    }
    if category & LC_TIME != 0 {
        add_new_facet(
            imp,
            crate::msvcpp_time::alloc_time_get_facet(data.clone()),
            id_index(&ID_TIME_GET),
        );
        add_new_facet(
            imp,
            crate::msvcpp_time::alloc_time_put_facet(data),
            id_index(&ID_TIME_PUT),
        );
    }
    imp as *mut u8
}

/// `_X_CTYPE` category bit (`stl/inc/xlocale`).
pub const LC_CTYPE: i32 = 0x0002;
/// `_X_COLLATE` category bit.
pub const LC_COLLATE: i32 = 0x0001;
/// `_X_MONETARY` category bit.
pub const LC_MONETARY: i32 = 0x0004;
/// `_X_NUMERIC` category bit.
pub const LC_NUMERIC: i32 = 0x0008;
/// `_X_TIME` category bit.
pub const LC_TIME: i32 = 0x0010;
/// `_X_MESSAGES` category bit.
pub const LC_MESSAGES: i32 = 0x0020;
/// `_X_ALL` category mask.
pub const LC_ALL: i32 = 0x001F;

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
    // Some callers (e.g. vtable slot 4 in the PE) pass a single character in
    // `first` (a small value, not a pointer) and expect the lowercased
    // character back in `rax`. Detect that case and handle it without
    // dereferencing. provenance: debugging aid — evidence: crash
    // rip=core::num::to_ascii_lowercase, first=0x6d, last=0xe0.
    if (first as usize) < 0x10000 {
        return ((first as u8).to_ascii_lowercase() as usize) as *const i8;
    }
    if first.is_null() || last.is_null() {
        return last;
    }
    if (last as usize) < (first as usize) {
        return last;
    }
    let count = (last as usize).saturating_sub(first as usize);
    if count > 0x100000 {
        return last;
    }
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
    if (first as usize) < 0x10000 {
        return ((first as u8).to_ascii_uppercase() as usize) as *const i8;
    }
    if first.is_null() || last.is_null() {
        return last;
    }
    if (last as usize) < (first as usize) {
        return last;
    }
    let count = (last as usize).saturating_sub(first as usize);
    if count > 0x100000 {
        return last;
    }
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
    alloc_facet(CtypeFacet {
        vtable: ctype_vtbl(),
        myrefs: 1,
        page: 0,
        _pad0: 0,
        table: CLASSIC_TABLE.as_ptr(),
        delfl: 0,
        _pad1: 0,
        locale_name: std::ptr::null_mut(),
    }) as *mut u8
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

fn locale_data_of_locale_pointer(ploc: *const u8) -> LocaleData {
    if ploc.is_null() {
        return classic_locale_data();
    }
    let imp = locale_imp(ploc);
    if imp.is_null() {
        classic_locale_data()
    } else {
        locimp_data(imp)
    }
}

/// `size_t codecvt<wchar_t, char, mbstate_t>::_Getcat(const facet**, const locale*)`.
pub extern "win64" fn getcat_codecvt(pfacet: *mut *mut u8, ploc: *const u8) -> usize {
    if !pfacet.is_null() {
        // SAFETY: the caller passes a valid out-parameter per the MSVC ABI.
        unsafe {
            if (*pfacet).is_null() {
                let data = locale_data_of_locale_pointer(ploc);
                *pfacet = alloc_codecvt_facet(&data);
            }
        }
    }
    LC_CTYPE as usize
}

/// `size_t time_get<char, ...>::_Getcat(const facet**, const locale*)`.
pub extern "win64" fn getcat_time_get(pfacet: *mut *mut u8, ploc: *const u8) -> usize {
    if !pfacet.is_null() {
        // SAFETY: as above.
        unsafe {
            if (*pfacet).is_null() {
                let data = locale_data_of_locale_pointer(ploc);
                *pfacet = crate::msvcpp_time::alloc_time_get_facet(data);
            }
        }
    }
    LC_TIME as usize
}

/// `size_t time_put<char, ...>::_Getcat(const facet**, const locale*)`.
pub extern "win64" fn getcat_time_put(pfacet: *mut *mut u8, ploc: *const u8) -> usize {
    if !pfacet.is_null() {
        // SAFETY: as above.
        unsafe {
            if (*pfacet).is_null() {
                let data = locale_data_of_locale_pointer(ploc);
                *pfacet = crate::msvcpp_time::alloc_time_put_facet(data);
            }
        }
    }
    LC_TIME as usize
}

/// Combined helper kept for tests/old callers: publishes a time_get facet.
pub extern "win64" fn getcat_time(pfacet: *mut *mut u8, ploc: *const u8) -> usize {
    getcat_time_get(pfacet, ploc)
}

/// `codecvt<wchar_t, char, mbstate_t>::codecvt(size_t _Refs)`.
pub extern "win64" fn codecvt_ctor(this: *mut u8, refs: usize) {
    if this.is_null() {
        return;
    }
    facet_ctor(this, refs);
    // SAFETY: the caller allocated a `codecvt` facet; `_Cvtvec` starts after
    // the facet subobject (`vtable` + `_Myrefs`).
    unsafe {
        std::ptr::write_bytes(this.add(16), 0, std::mem::size_of::<Cvtvec>());
        std::ptr::write_unaligned(this as *mut *const usize, codecvt_vtbl());
    }
}

/// `codecvt<wchar_t, char, mbstate_t>::~codecvt()` (base body is trivial).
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

const LOCK_LOCALE_CATEGORY: i32 = 1;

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
        (*yarn).nul = 0;
    }
}

fn locale_data_of_locinfo_name(name: *const i8) -> LocaleData {
    if name.is_null() {
        return classic_locale_data();
    }
    // SAFETY: the caller passes a NUL-terminated locale name per the ABI.
    let text = unsafe { std::ffi::CStr::from_ptr(name) }
        .to_string_lossy()
        .into_owned();
    locale_data_for_name(&text)
}

fn yarn_char_set_bytes(yarn: *mut YarnChar, bytes: &[u8]) {
    yarn_char_clear(yarn);
    // SAFETY: the caller passes a writable `_Yarn<char>`.
    unsafe {
        (*yarn).nul = 0;
    }
    if bytes.is_empty() {
        return;
    }
    let memory = crate::heap::malloc(bytes.len() + 1);
    if memory.is_null() {
        return;
    }
    // SAFETY: `memory` holds `bytes.len() + 1` bytes.
    unsafe {
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), memory, bytes.len());
        *memory.add(bytes.len()) = 0;
        (*yarn).text = memory.cast::<i8>();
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
    crate::msvcpp::lock_category_acquire(LOCK_LOCALE_CATEGORY);
    let object = this as *mut Locinfo;
    let data = locale_data_of_locinfo_name(name);
    // SAFETY: the caller allocated a `_Locinfo` sized object and passed it here.
    unsafe {
        std::ptr::write_bytes(this, 0, LOCINFO_SIZE);
        (*object).lock = crate::thread_id() as i32;
        yarn_char_set(std::ptr::addr_of_mut!((*object).new_locname), name);
        // `_Days`/`_Months` hold the colon-separated names MSVC's
        // `_Getdays`/`_Getmonths` expose.
        let mut days = Vec::new();
        for day in data.short_days.iter() {
            days.extend_from_slice(day);
            days.push(b':');
        }
        days.push(0);
        yarn_char_set_bytes(
            std::ptr::addr_of_mut!((*object).days),
            &days[..days.len() - 1],
        );
        let mut months = Vec::new();
        for month in data.short_months.iter() {
            months.extend_from_slice(month);
            months.push(b':');
        }
        months.push(0);
        yarn_char_set_bytes(
            std::ptr::addr_of_mut!((*object).months),
            &months[..months.len() - 1],
        );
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
    crate::msvcpp::lock_category_release(LOCK_LOCALE_CATEGORY);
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

/// Cached wide locale names returned in `_Collvec::_LocaleName`. Leaked
/// process-lifetime because the pointer is stored in the caller's struct.
static WIDE_LOCALE_NAMES: Mutex<Option<std::collections::HashMap<String, usize>>> =
    Mutex::new(None);

fn wide_locale_name(name: &str) -> *mut u16 {
    let mut guard = WIDE_LOCALE_NAMES
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let map = guard.get_or_insert_with(std::collections::HashMap::new);
    let pointer = *map.entry(name.to_owned()).or_insert_with(|| {
        let wide: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect();
        let boxed = wide.into_boxed_slice();
        Box::into_raw(boxed) as *mut u16 as usize
    });
    pointer as *mut u16
}

/// `_Collvec std::_Locinfo::_Getcoll() const`.
///
/// `_Collvec` is 16 bytes and returns through the hidden buffer in `RCX`
/// (`this` in `RDX`). The code page and wide locale name are resolved from the
/// `_Locinfo` locale name and consumed by the ICU/CLDR backend in `nls.rs`.
/// ICU collation is not claimed to be identical to Windows NLS.
pub extern "win64" fn locinfo_getcoll(result: *mut u8, this: *const u8) -> *mut u8 {
    if result.is_null() {
        return result;
    }
    let data = if this.is_null() {
        classic_locale_data()
    } else {
        locale_data_of_locinfo(this)
    };
    let name = if data.is_clocale != 0 || data.code_page == 0 {
        std::ptr::null_mut()
    } else {
        wide_locale_name(&data.name)
    };
    // SAFETY: `result` points at the caller's `_Collvec` (16 bytes).
    unsafe {
        std::ptr::write_bytes(result, 0, std::mem::size_of::<Collvec>());
        let collvec = result as *mut Collvec;
        (*collvec).page = data.code_page;
        (*collvec).locale_name = name;
    }
    result
}

/// `_Cvtvec std::_Locinfo::_Getcvt() const`.
///
/// `_Cvtvec` is 44 bytes and returns through the hidden buffer in `RCX`. The
/// values come from the locale data: C locale has page 0, `MB_CUR_MAX == 1`
/// and `_Isclocale == 1`; UTF-8 names use page 65001 with `MB_CUR_MAX == 4`
/// and the UTF-8 lead-byte table; other named locales use code page 1252.
pub extern "win64" fn locinfo_getcvt(result: *mut u8, this: *const u8) -> *mut u8 {
    if result.is_null() {
        return result;
    }
    let data = if this.is_null() {
        classic_locale_data()
    } else {
        locale_data_of_locinfo(this)
    };
    // SAFETY: `result` points at the caller's `_Cvtvec` (44 bytes).
    unsafe {
        std::ptr::write_bytes(result, 0, std::mem::size_of::<Cvtvec>());
        let cvt = result as *mut Cvtvec;
        (*cvt).page = data.code_page;
        (*cvt).mbcurmax = data.mb_cur_max;
        (*cvt).isclocale = data.is_clocale;
        (*cvt).leadbyte = data.leadbyte;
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
            // The classic locale now publishes the six C-locale facets:
            // ctype, codecvt, collate, numpunct, time_get and time_put.
            let mut populated = 0;
            for index in 0..(*p).nfacets {
                if *(*p).fp.add(index) != 0 {
                    populated += 1;
                }
            }
            assert_eq!(populated, 6);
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
        // `_Decref` never returns `this`: facets are process-lifetime and
        // are never freed through `_Decref` (avoids use-after-free crash).
        assert_eq!(facet_decref_export(facet), std::ptr::null_mut());
        assert_eq!(unsafe { *facet_refs(facet) }, 1);
        assert_eq!(facet_decref_export(facet), std::ptr::null_mut());
        assert_eq!(unsafe { *facet_refs(facet) }, 0);
        // A zero count stays zero and reports "nothing to delete".
        assert_eq!(facet_decref_export(facet), std::ptr::null_mut());
    }

    #[test]
    fn facet_vtable_slots_follow_the_msvc_order() {
        // `stl/inc/xfacet`: slot 0 is `~_Facet_base`, slot 1 `_Incref`,
        // slot 2 `_Decref`. Calling slot 2 as `_Decref` never returns the
        // facet (process-lifetime); the caller never runs slot 0.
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
        // `_Decref` never returns `this` (facets are process-lifetime).
        assert_eq!(unsafe { decref(facet) }, std::ptr::null_mut());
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
            let id = id_index(&ID_CTYPE);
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
    fn locale_names_resolve_c_and_named_data() {
        let classic = locale_data_for_name("C");
        assert_eq!(classic.decimal_point, b'.');
        assert!(classic.grouping.is_empty());
        assert_eq!(classic.mb_cur_max, 1);
        let german = locale_data_for_name("de-DE");
        assert_eq!(german.decimal_point, b',');
        assert_eq!(german.thousands_sep, b'.');
        assert_eq!(german.grouping, vec![3]);
        assert_eq!(german.long_months[2], b"M\xe4rz");
        let utf8 = locale_data_for_name("pt_BR.UTF-8");
        assert_eq!(utf8.code_page, 65001);
        assert_eq!(utf8.mb_cur_max, 4);
        assert_ne!(utf8.leadbyte[0xC3 / 8] & (1 << (0xC3 % 8)), 0);
    }

    #[test]
    fn codecvt_utf8_and_cp1252_roundtrip() {
        let data = locale_data_for_name("en-US.UTF-8");
        let facet = alloc_codecvt_facet(&data);
        // Call do_out: clip -> U+00E9 should encode as C3 A9.
        let input = [0x00E9u16, b'A' as u16, 0x20ACu16];
        let mut output = [0i8; 16];
        let mut next1: *const u16 = std::ptr::null();
        let mut next2: *mut i8 = std::ptr::null_mut();
        let mut state = [0u8; 8];
        let table = unsafe { *(facet as *const *const usize) };
        let do_out: unsafe extern "win64" fn(
            *mut u8,
            *mut u8,
            *const u16,
            *const u16,
            *mut *const u16,
            *mut i8,
            *mut i8,
            *mut *mut i8,
        ) -> i32 = unsafe { std::mem::transmute(*table.add(3)) };
        let result = unsafe {
            do_out(
                facet,
                state.as_mut_ptr(),
                input.as_ptr(),
                input.as_ptr().add(input.len()),
                &mut next1,
                output.as_mut_ptr(),
                output.as_mut_ptr().add(output.len()),
                &mut next2,
            )
        };
        assert_eq!(result, 0);
        let written = unsafe { next2.offset_from(output.as_ptr()) } as usize;
        assert_eq!(
            &output[..written]
                .iter()
                .map(|b| *b as u8)
                .collect::<Vec<_>>(),
            &[0xC3, 0xA9, b'A', 0xE2, 0x82, 0xAC]
        );
        // Decode back with do_in.
        let do_in: unsafe extern "win64" fn(
            *mut u8,
            *mut u8,
            *const i8,
            *const i8,
            *mut *const i8,
            *mut u16,
            *mut u16,
            *mut *mut u16,
        ) -> i32 = unsafe { std::mem::transmute(*table.add(4)) };
        let mut wide = [0u16; 8];
        let mut next_in: *const i8 = std::ptr::null();
        let mut next_out: *mut u16 = std::ptr::null_mut();
        let result = unsafe {
            do_in(
                facet,
                state.as_mut_ptr(),
                output.as_ptr(),
                output.as_ptr().add(written),
                &mut next_in,
                wide.as_mut_ptr(),
                wide.as_mut_ptr().add(wide.len()),
                &mut next_out,
            )
        };
        assert_eq!(result, 0);
        let count = unsafe { next_out.offset_from(wide.as_ptr()) } as usize;
        assert_eq!(&wide[..count], &input);
        // Invalid UTF-8 is an error, not silently replaced.
        let bad = [0xFFu8];
        let result = unsafe {
            do_in(
                facet,
                state.as_mut_ptr(),
                bad.as_ptr().cast::<i8>(),
                bad.as_ptr().add(1).cast::<i8>(),
                &mut next_in,
                wide.as_mut_ptr(),
                wide.as_mut_ptr().add(wide.len()),
                &mut next_out,
            )
        };
        assert_eq!(result, 2);
        unsafe { dealloc_facet(facet as *mut CodecvtFacet) };
    }

    #[test]
    fn numpunct_and_collate_facets_are_real() {
        let data = locale_data_for_name("de-DE");
        let facet = alloc_numpunct_facet(data);
        let table = unsafe { *(facet as *const *const usize) };
        let decimal: unsafe extern "win64" fn(*mut u8) -> i8 =
            unsafe { std::mem::transmute(*table.add(3)) };
        let thousands: unsafe extern "win64" fn(*mut u8) -> i8 =
            unsafe { std::mem::transmute(*table.add(4)) };
        let grouping: unsafe extern "win64" fn(*mut u8, *mut u8) =
            unsafe { std::mem::transmute(*table.add(5)) };
        let truename: unsafe extern "win64" fn(*mut u8, *mut u8) =
            unsafe { std::mem::transmute(*table.add(6)) };
        assert_eq!(unsafe { decimal(facet) }, b',' as i8);
        assert_eq!(unsafe { thousands(facet) }, b'.' as i8);
        let mut string = [0u8; 32];
        unsafe { grouping(string.as_mut_ptr(), facet) };
        let size = unsafe { *(string.as_ptr().add(0x10) as *const usize) };
        assert_eq!(size, 1);
        assert_eq!(string[0], 3);
        let mut string = [0u8; 32];
        unsafe { truename(string.as_mut_ptr(), facet) };
        assert_eq!(&string[..4], b"true");
        // Collate compares lexicographically and hashes deterministically.
        let collate = alloc_collate_facet(locale_data_for_name("C"));
        assert_eq!(collate_compare_of(collate, b"abc", b"abd"), -1);
        assert_eq!(collate_compare_of(collate, b"abc", b"abc"), 0);
        unsafe {
            dealloc_facet(facet as *mut NumpunctFacet);
            dealloc_facet(collate as *mut CollateFacet);
        }
    }

    #[test]
    fn decref_never_returns_this_for_process_lifetime_facets() {
        let facet = alloc_collate_facet(classic_locale_data());
        let table = unsafe { *(facet as *const *const usize) };
        let decref: unsafe extern "win64" fn(*mut u8) -> *mut u8 =
            unsafe { std::mem::transmute(*table.add(2)) };
        // `_Decref` never returns `this`: facets are process-lifetime.
        assert_eq!(unsafe { decref(facet) }, std::ptr::null_mut());
        // The facet can still be freed explicitly via `dealloc_facet`.
        unsafe { dealloc_facet(facet as *mut CollateFacet) };
        assert!(unregister_owned_facet(facet as usize).is_none());
    }
}
