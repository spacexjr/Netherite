//! `std::ios_base` and `std::basic_ios<char, char_traits<char>>` — the state
//! and format layer every iostream sits on.
//!
//! The target imports the out-of-line `MSVCP140` bodies of both classes
//! (`analysis/imports/Minecraft.Windows.exe.imports.txt`): the constructors and
//! destructors, `clear`, `fill`, `init`, `imbue`, `widen` on `basic_ios`, and
//! `good`/`eof`/`fail`/`bad`/`getloc`/`setf` on `ios_base`.
//!
//! The object layout comes from the official headers (`stl/inc/xiosbase` and
//! `stl/inc/ios`), which is the ABI the target was compiled against:
//!
//! ```text
//! ios_base                              basic_ios<char>
//! +0x00  vftable                        +0x48  basic_streambuf* _Mystrbuf
//! +0x08  size_t   _Stdstr               +0x50  basic_ostream*  _Tiestr
//! +0x10  int      _Mystate              +0x58  char            _Fillch
//! +0x14  int      _Except
//! +0x18  int      _Fmtfl
//! +0x20  streamsize _Prec
//! +0x28  streamsize _Wide
//! +0x30  _Iosarray* _Arr
//! +0x38  _Fnarray*  _Calls
//! +0x40  locale*    _Ploc
//! ```
//!
//! `basic_ios` inherits `ios_base`, so its first base subobject is at offset
//! zero and the vtable pointer stays at offset zero of the whole object. This
//! module never writes the vtable: the derived constructor (the game's own
//! `basic_ostream`) stores it.
//!
//! provenance: reimplemented — evidence: `stl/inc/xiosbase`, `stl/inc/ios`,
//! `stl/inc/streambuf` (member order, `_Init`, `clear`, `fill`, `widen`,
//! `imbue`) and `analysis/imports/Minecraft.Windows.exe.imports.txt`.
//!
//! Known deviations, documented in `docs/limitations.md`:
//!
//! * `_Callfns` (event callbacks) never runs: `register_callback` is not
//!   imported by the target, so `_Calls` can only be null here.
//! * The exception path of `clear` has no C++ unwinding, so it reports and
//!   terminates like the other `_X*` helpers.
//! * `init(…, true)` reports that `_Addstd` (standard-stream registration) is
//!   not implemented instead of pretending the stream was registered.

#![allow(clippy::not_unsafe_ptr_arg_deref)]

use crate::msvcpp_locale;
use crate::msvcpp_streambuf;

// ---------------------------------------------------------------------------
// ios_base constants (`stl/inc/xiosbase`)
// ---------------------------------------------------------------------------

/// `ios_base::goodbit`.
pub const GOODBIT: i32 = 0x0;
/// `ios_base::eofbit`.
pub const EOFBIT: i32 = 0x1;
/// `ios_base::failbit`.
pub const FAILBIT: i32 = 0x2;
/// `ios_base::badbit`.
pub const BADBIT: i32 = 0x4;
/// `ios_base::_Statmask` — the only state bits that exist.
const STATMASK: i32 = 0x17;
/// `ios_base::_Fmtmask`.
const FMTMASK: i32 = 0xffff;
/// `ios_base::skipws`.
pub const SKIPWS: i32 = 0x0001;
/// `ios_base::dec`.
pub const DEC: i32 = 0x0200;

// ---------------------------------------------------------------------------
// ios_base
// ---------------------------------------------------------------------------

/// `std::ios_base` as laid out by the MSVC header.
#[repr(C)]
pub struct IosBase {
    vtable: *const u8,
    std_str: usize,
    mystate: i32,
    except: i32,
    fmtfl: i32,
    _pad0: i32,
    prec: i64,
    wide: i64,
    arr: *mut u8,
    calls: *mut u8,
    ploc: *mut usize,
}

/// `sizeof(std::ios_base)`, exposed for ABI tests.
pub const IOSBASE_SIZE: usize = std::mem::size_of::<IosBase>();

pub(crate) fn base(this: *mut u8) -> *mut IosBase {
    this as *mut IosBase
}

/// `void ios_base::clear(iostate _State, bool _Reraise)`.
///
/// MSVC throws `ios_base::failure` when the new state hits the exception mask.
/// This runtime has no C++ unwinding, so the report is printed and `terminate`
/// runs — the same policy as the `_X*` helpers in [`crate::msvcpp`].
fn clear(this: *mut u8, state: i32, reraise: u8) {
    if this.is_null() {
        return;
    }
    let object = base(this);
    // SAFETY: `object` is an `ios_base` supplied by the caller.
    unsafe {
        (*object).mystate = state & STATMASK;
        let filtered = (*object).mystate & (*object).except;
        if filtered == 0 {
            return;
        }
        let message = if filtered & BADBIT != 0 {
            "ios_base::badbit set"
        } else if filtered & FAILBIT != 0 {
            "ios_base::failbit set"
        } else {
            "ios_base::eofbit set"
        };
        if reraise != 0 {
            eprintln!("[netherite] MSVCP140: ios_base::failure reraised ({message})");
        } else {
            eprintln!("[netherite] MSVCP140: ios_base::failure {message}");
        }
        eprintln!("[netherite] MSVCP140: C++ unwind is not implemented; terminating");
    }
    crate::crt_runtime::terminate()
}

/// `void ios_base::_Init()` — the defaults `basic_ios::init` installs.
fn ios_base_init(this: *mut u8) {
    let object = base(this);
    // SAFETY: `object` is an `ios_base` supplied by the caller.
    unsafe {
        (*object).std_str = 0;
        (*object).except = GOODBIT;
        (*object).fmtfl = SKIPWS | DEC;
        (*object).prec = 6;
        (*object).wide = 0;
        (*object).arr = std::ptr::null_mut();
        (*object).calls = std::ptr::null_mut();
        (*object).ploc = std::ptr::null_mut();
    }
    clear(this, GOODBIT, 0);
    // SAFETY: as above; `_Ploc` owns one reference on the global `_Locimp`.
    unsafe { (*object).ploc = msvcpp_locale::new_locale_box() }
}

/// `ios_base::ios_base()` — the protected constructor.
///
/// MSVC declares it empty, and the member initialisers zero every field. The
/// vtable pointer belongs to the derived constructor and is left alone.
pub extern "win64" fn ios_base_ctor(this: *mut u8) {
    if this.is_null() {
        return;
    }
    let object = base(this);
    // SAFETY: `object` is an `ios_base` supplied by the caller.
    unsafe {
        (*object).std_str = 0;
        (*object).mystate = GOODBIT;
        (*object).except = GOODBIT;
        (*object).fmtfl = 0;
        (*object).prec = 0;
        (*object).wide = 0;
        (*object).arr = std::ptr::null_mut();
        (*object).calls = std::ptr::null_mut();
        (*object).ploc = std::ptr::null_mut();
    }
}

/// `ios_base::~ios_base()` — `_Ios_base_dtor` releases `_Ploc` and `_Tidy`.
///
/// `_Arr` and `_Calls` are always null here: `iword`/`pword` and
/// `register_callback` are not imported by the target.
pub extern "win64" fn ios_base_dtor(this: *mut u8) {
    if this.is_null() {
        return;
    }

    // Unregister before releasing resources to prevent stale pointers
    // from being accessed by flush_standard_streams at process exit.
    STANDARD_STREAMS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .retain(|&address| address != this as usize);

    let object = base(this);
    // SAFETY: `object` is an `ios_base`; `_Ploc` came from `new_locale_box`.
    unsafe {
        if !(*object).ploc.is_null() {
            msvcpp_locale::locale_free((*object).ploc.cast::<u8>());
            (*object).ploc = std::ptr::null_mut();
        }
    }
}

/// `bool ios_base::good() const` — `rdstate() == goodbit`.
pub extern "win64" fn good(this: *const u8) -> u8 {
    if this.is_null() {
        return 0;
    }
    // SAFETY: `this` is an `ios_base`.
    u8::from(unsafe { (*base(this as *mut u8)).mystate } == GOODBIT)
}

/// `bool ios_base::eof() const` — `rdstate() & eofbit`.
pub extern "win64" fn eof(this: *const u8) -> u8 {
    if this.is_null() {
        return 0;
    }
    // SAFETY: `this` is an `ios_base`.
    u8::from(unsafe { (*base(this as *mut u8)).mystate } & EOFBIT != 0)
}

/// `bool ios_base::fail() const` — `rdstate() & (badbit | failbit)`.
pub extern "win64" fn fail(this: *const u8) -> u8 {
    if this.is_null() {
        return 0;
    }
    // SAFETY: `this` is an `ios_base`.
    let state = unsafe { (*base(this as *mut u8)).mystate };
    u8::from(state & (BADBIT | FAILBIT) != 0)
}

/// `bool ios_base::bad() const` — `rdstate() & badbit`.
pub extern "win64" fn bad(this: *const u8) -> u8 {
    if this.is_null() {
        return 0;
    }
    // SAFETY: `this` is an `ios_base`.
    u8::from(unsafe { (*base(this as *mut u8)).mystate } & BADBIT != 0)
}

/// `fmtflags ios_base::setf(fmtflags _Newfmtflags)` — merge in the flags.
pub extern "win64" fn setf(this: *mut u8, flags: i32) -> i32 {
    if this.is_null() {
        return 0;
    }
    let object = base(this);
    // SAFETY: `object` is an `ios_base`.
    unsafe {
        let old = (*object).fmtfl;
        (*object).fmtfl |= flags & FMTMASK;
        old
    }
}

/// `fmtflags ios_base::setf(fmtflags _Newfmtflags, fmtflags _Mask)`.
pub extern "win64" fn setf_masked(this: *mut u8, flags: i32, mask: i32) -> i32 {
    if this.is_null() {
        return 0;
    }
    let object = base(this);
    // SAFETY: `object` is an `ios_base`.
    unsafe {
        let old = (*object).fmtfl;
        (*object).fmtfl = (old & !mask) | (flags & mask & FMTMASK);
        old
    }
}

/// `locale ios_base::getloc() const`.
///
/// A `std::locale` is a single pointer, so it is returned in `RAX`. The copy
/// takes a reference on the `_Locimp`, exactly like `locale`'s copy
/// constructor.
pub extern "win64" fn getloc(this: *const u8) -> usize {
    if this.is_null() {
        return 0;
    }
    // SAFETY: `this` is an `ios_base`.
    let object = unsafe { &*base(this as *mut u8) };
    if object.ploc.is_null() {
        return 0;
    }
    msvcpp_locale::locale_copy(object.ploc.cast::<u8>() as *const u8)
}

/// `locale ios_base::imbue(const locale& _Loc)` — returns the old locale.
fn ios_base_imbue(this: *mut u8, locale: *const u8) -> usize {
    let object = base(this);
    if object.is_null() || locale.is_null() {
        return 0;
    }
    // SAFETY: `object` is an `ios_base` whose `_Ploc` came from `new_locale_box`.
    let slot = unsafe { (*object).ploc };
    if slot.is_null() {
        return 0;
    }
    let old = msvcpp_locale::locale_copy(slot.cast::<u8>() as *const u8);
    msvcpp_locale::locale_assign(slot.cast::<u8>(), locale);
    // `_Callfns(imbue_event)` runs here in MSVC. The target never registers a
    // callback (`register_callback` is not imported), so the list is empty.
    old
}

// ---------------------------------------------------------------------------
// basic_ios<char, char_traits<char>>
// ---------------------------------------------------------------------------

/// `std::basic_ios<char, char_traits<char>>` — `ios_base` plus the stream
/// pointers and the fill character.
#[repr(C)]
pub struct BasicIos {
    base: IosBase,
    mystrbuf: *mut u8,
    tiestr: *mut u8,
    fillch: i8,
    _pad: [u8; 7],
}

/// `sizeof(std::basic_ios<char>)`, exposed for ABI tests.
pub const BASIC_IOS_SIZE: usize = std::mem::size_of::<BasicIos>();

fn ios(this: *mut u8) -> *mut BasicIos {
    this as *mut BasicIos
}

/// `basic_ios::basic_ios()` — the protected constructor.
///
/// MSVC declares it empty, but the three members have `{}` initialisers, so it
/// still zeroes `_Mystrbuf`, `_Tiestr` and `_Fillch`.
pub extern "win64" fn basic_ios_ctor(this: *mut u8) {
    if this.is_null() {
        return;
    }
    let object = ios(this);
    // SAFETY: `object` is a `basic_ios` supplied by the caller.
    unsafe {
        (*object).mystrbuf = std::ptr::null_mut();
        (*object).tiestr = std::ptr::null_mut();
        (*object).fillch = 0;
    }
}

/// `basic_ios::~basic_ios()` — empty in the MSVC header.
pub extern "win64" fn basic_ios_dtor(_this: *mut u8) {}

/// `void basic_ios::clear(iostate _State, bool _Reraise)`.
///
/// `basic_ios` forces `badbit` when no stream buffer is attached.
pub extern "win64" fn clear_state(this: *mut u8, state: i32, reraise: u8) {
    if this.is_null() {
        return;
    }
    // SAFETY: `this` is a `basic_ios`.
    let has_buffer = unsafe { !(*ios(this)).mystrbuf.is_null() };
    let state = if has_buffer { state } else { state | BADBIT };
    clear(this, state, reraise);
}

/// `_Elem basic_ios::fill(_Elem _Newfill)` — returns the previous character.
pub extern "win64" fn fill(this: *mut u8, value: i8) -> i8 {
    if this.is_null() {
        return value;
    }
    let object = ios(this);
    // SAFETY: `object` is a `basic_ios`.
    unsafe {
        let old = (*object).fillch;
        (*object).fillch = value;
        old
    }
}

/// `_Elem basic_ios::widen(char _Byte) const`.
///
/// MSVC asks the imbued `ctype<char>` facet, whose `do_widen` is the identity
/// for the `char` specialization (and ours returns the byte unchanged, see
/// `msvcpp_locale::ctype_do_widen`), so the answer is the argument.
pub extern "win64" fn widen(_this: *const u8, byte: i8) -> i8 {
    byte
}

/// `locale basic_ios::imbue(const locale& _Loc)`.
///
/// Sets the `ios_base` locale, passes it to the attached buffer through
/// `pubimbue`, and returns the previous locale (a copy, so it holds its own
/// reference).
pub extern "win64" fn imbue(this: *mut u8, locale: *const u8) -> usize {
    if this.is_null() || locale.is_null() {
        return 0;
    }
    let old = ios_base_imbue(this, locale);
    // SAFETY: `this` is a `basic_ios`.
    let buffer = unsafe { (*ios(this)).mystrbuf };
    if !buffer.is_null() {
        msvcpp_streambuf::pubimbue(buffer, locale);
    }
    old
}

/// `void basic_ios::init(basic_streambuf* _Strbuf, bool _Isstd)`.
pub extern "win64" fn init(this: *mut u8, buffer: *mut u8, is_std: u8) {
    if this.is_null() {
        return;
    }
    ios_base_init(this);
    let object = ios(this);
    // SAFETY: `object` is a `basic_ios`.
    unsafe {
        (*object).mystrbuf = buffer;
        (*object).tiestr = std::ptr::null_mut();
        (*object).fillch = widen(this, b' ' as i8);
    }
    if buffer.is_null() {
        clear_state(this, BADBIT, 0);
    }
    if is_std != 0 {
        register_standard_stream(this);
    }
}

static STANDARD_STREAMS: std::sync::Mutex<Vec<usize>> = std::sync::Mutex::new(Vec::new());
static ATEXIT_INSTALLED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

extern "C" {
    fn atexit(callback: extern "C" fn()) -> i32;
}

extern "C" fn flush_standard_streams() {
    let streams: Vec<usize> = STANDARD_STREAMS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clone();
    for address in streams {
        let ios = address as *mut u8;
        let buffer = ios_buffer(ios);
        if !buffer.is_null() {
            // SAFETY: `buffer` is a live `basic_streambuf`; its vtable slot 13
            // is `pubsync()`.
            let sync: unsafe extern "win64" fn(*mut u8) -> i32 = unsafe {
                let table = *(buffer as *const *const usize);
                std::mem::transmute(*table.add(13))
            };
            // SAFETY: the same live buffer.
            let _ = unsafe { sync(buffer) };
        }
    }
}

/// `_Addstd(this)`: registers the stream and flushes it at process exit.
fn register_standard_stream(this: *mut u8) {
    let mut streams = STANDARD_STREAMS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if !streams.contains(&(this as usize)) {
        streams.push(this as usize);
    }
    drop(streams);
    if !ATEXIT_INSTALLED.swap(true, std::sync::atomic::Ordering::AcqRel) {
        // SAFETY: the callback is a valid `extern "C"` function.
        unsafe {
            atexit(flush_standard_streams);
        }
    }
}

// ---------------------------------------------------------------------------
// Accessors used by `msvcpp_iostream`
// ---------------------------------------------------------------------------
//
// The iostream layer lives in another module and cannot see these private
// fields. Every accessor below is a direct field read/write on the same
// layout the game compiled against (`stl/inc/xiosbase`, `stl/inc/ios`), so the
// ABI does not change: only the Rust visibility does.

/// The `locale` slot (`_Ploc`) of an `ios_base`, for facet lookups.
pub(crate) fn ios_locale_slot(this: *const u8) -> *const u8 {
    if this.is_null() {
        return std::ptr::null();
    }
    // SAFETY: `this` is an `ios_base`.
    unsafe {
        let slot = (*base(this as *mut u8)).ploc;
        slot as *const u8
    }
}

/// `_Mystate` of an `ios_base` / `basic_ios`.
pub(crate) fn ios_state(this: *const u8) -> i32 {
    if this.is_null() {
        return 0;
    }
    // SAFETY: `this` is an `ios_base`.
    unsafe { (*base(this as *mut u8)).mystate }
}

/// `_Except` of an `ios_base`.
#[allow(dead_code)] // used by the iostream tests
pub(crate) fn ios_exceptions(this: *const u8) -> i32 {
    if this.is_null() {
        return 0;
    }
    // SAFETY: `this` is an `ios_base`.
    unsafe { (*base(this as *mut u8)).except }
}

/// `_Fmtfl` of an `ios_base`.
pub(crate) fn ios_flags(this: *const u8) -> i32 {
    if this.is_null() {
        return 0;
    }
    // SAFETY: `this` is an `ios_base`.
    unsafe { (*base(this as *mut u8)).fmtfl }
}

/// Stores `_Fmtfl` (already masked by the caller).
#[allow(dead_code)] // used by the iostream tests
pub(crate) fn ios_set_flags(this: *mut u8, flags: i32) {
    if this.is_null() {
        return;
    }
    // SAFETY: `this` is an `ios_base`.
    unsafe { (*base(this)).fmtfl = flags & FMTMASK }
}

/// `_Wide` — the field `width()` reads and writes.
pub(crate) fn ios_width(this: *const u8) -> i64 {
    if this.is_null() {
        return 0;
    }
    // SAFETY: `this` is an `ios_base`.
    unsafe { (*base(this as *mut u8)).wide }
}

/// Stores `width(_Newwidth)`.
pub(crate) fn ios_set_width(this: *mut u8, width: i64) {
    if this.is_null() {
        return;
    }
    // SAFETY: `this` is an `ios_base`.
    unsafe { (*base(this)).wide = width }
}

/// `_Prec` — the field `precision()` reads and writes.
pub(crate) fn ios_precision(this: *const u8) -> i64 {
    if this.is_null() {
        return 0;
    }
    // SAFETY: `this` is an `ios_base`.
    unsafe { (*base(this as *mut u8)).prec }
}

/// Stores `precision(_Newprecision)`.
pub(crate) fn ios_set_precision(this: *mut u8, precision: i64) {
    if this.is_null() {
        return;
    }
    // SAFETY: `this` is an `ios_base`.
    unsafe { (*base(this)).prec = precision }
}

/// `_Fillch` of a `basic_ios` (`basic_ios` is needed, not `ios_base`).
pub(crate) fn ios_fill(this: *const u8) -> i8 {
    if this.is_null() {
        return 0;
    }
    // SAFETY: `this` is a `basic_ios`.
    unsafe { (*ios(this as *mut u8)).fillch }
}

/// Stores `fill(_Newfill)`.
#[allow(dead_code)] // used by the iostream tests
pub(crate) fn ios_set_fill(this: *mut u8, value: i8) {
    if this.is_null() {
        return;
    }
    // SAFETY: `this` is a `basic_ios`.
    unsafe { (*ios(this)).fillch = value }
}

/// `_Mystrbuf` of a `basic_ios`.
pub(crate) fn ios_buffer(this: *const u8) -> *mut u8 {
    if this.is_null() {
        return std::ptr::null_mut();
    }
    // SAFETY: `this` is a `basic_ios`.
    unsafe { (*ios(this as *mut u8)).mystrbuf }
}

/// Stores `rdbuf(_Newbuf)`.
#[allow(dead_code)] // used by the iostream tests
pub(crate) fn ios_set_buffer(this: *mut u8, buffer: *mut u8) {
    if this.is_null() {
        return;
    }
    // SAFETY: `this` is a `basic_ios`.
    unsafe { (*ios(this)).mystrbuf = buffer }
}

/// `_Tiestr` of a `basic_ios`.
pub(crate) fn ios_tie(this: *const u8) -> *mut u8 {
    if this.is_null() {
        return std::ptr::null_mut();
    }
    // SAFETY: `this` is a `basic_ios`.
    unsafe { (*ios(this as *mut u8)).tiestr }
}

/// Stores `tie(_Newtie)`.
#[allow(dead_code)] // used by the iostream tests
pub(crate) fn ios_set_tie(this: *mut u8, tie: *mut u8) {
    if this.is_null() {
        return;
    }
    // SAFETY: `this` is a `basic_ios`.
    unsafe { (*ios(this)).tiestr = tie }
}

/// `basic_ios::setstate(iostate)` — `clear(rdstate() | _State, false)`.
pub(crate) fn ios_setstate(this: *mut u8, bits: i32) {
    if this.is_null() || bits == 0 {
        return;
    }
    let state = ios_state(this) | bits;
    clear_state(this, state, 0);
}

/// `basic_ios::clear(iostate)` with the stored exception mask.
pub(crate) fn ios_clear(this: *mut u8, state: i32) {
    clear_state(this, state, 0);
}

/// `basic_ios::rdstate()`.
pub(crate) fn ios_rdstate(this: *const u8) -> i32 {
    ios_state(this)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn new_ios(with_buffer: bool) -> Box<BasicIos> {
        // SAFETY: the storage is zeroed and then initialised by the
        // constructors under test.
        let mut object: Box<BasicIos> = unsafe { Box::new(std::mem::zeroed()) };
        let pointer = object.as_mut() as *mut BasicIos as *mut u8;
        ios_base_ctor(pointer);
        basic_ios_ctor(pointer);
        let buffer = if with_buffer {
            0x1000usize as *mut u8
        } else {
            std::ptr::null_mut()
        };
        init(pointer, buffer, 0);
        object
    }

    #[test]
    fn layout_matches_the_msvc_offsets() {
        assert_eq!(std::mem::offset_of!(IosBase, std_str), 0x08);
        assert_eq!(std::mem::offset_of!(IosBase, mystate), 0x10);
        assert_eq!(std::mem::offset_of!(IosBase, except), 0x14);
        assert_eq!(std::mem::offset_of!(IosBase, fmtfl), 0x18);
        assert_eq!(std::mem::offset_of!(IosBase, prec), 0x20);
        assert_eq!(std::mem::offset_of!(IosBase, wide), 0x28);
        assert_eq!(std::mem::offset_of!(IosBase, arr), 0x30);
        assert_eq!(std::mem::offset_of!(IosBase, calls), 0x38);
        assert_eq!(std::mem::offset_of!(IosBase, ploc), 0x40);
        assert_eq!(IOSBASE_SIZE, 0x48);

        assert_eq!(std::mem::offset_of!(BasicIos, mystrbuf), 0x48);
        assert_eq!(std::mem::offset_of!(BasicIos, tiestr), 0x50);
        assert_eq!(std::mem::offset_of!(BasicIos, fillch), 0x58);
        assert_eq!(BASIC_IOS_SIZE, 0x60);
        // `ios_base` is the first base subobject, so the vtable pointer stays
        // at offset zero of the whole object.
        assert_eq!(std::mem::offset_of!(BasicIos, base), 0);
    }

    #[test]
    fn protected_constructors_zero_the_members_but_keep_the_vtable() {
        let mut storage = [0u64; 12];
        let pointer = storage.as_mut_ptr() as *mut u8;
        // The derived constructor runs first and stores the vtable.
        // SAFETY: `storage` holds at least `BASIC_IOS_SIZE` bytes.
        unsafe { std::ptr::write_unaligned(pointer as *mut usize, 0xdead_beef) };
        ios_base_ctor(pointer);
        basic_ios_ctor(pointer);
        // SAFETY: the same buffer, read back through the object layout.
        unsafe {
            assert_eq!(
                *(pointer as *const usize),
                0xdead_beef,
                "vtable was overwritten"
            );
            let object = &*(pointer as *const BasicIos);
            assert_eq!(object.base.mystate, GOODBIT);
            assert_eq!(object.base.except, GOODBIT);
            assert_eq!(object.base.fmtfl, 0);
            assert_eq!(object.base.prec, 0);
            assert_eq!(object.base.wide, 0);
            assert!(object.base.arr.is_null());
            assert!(object.base.calls.is_null());
            assert!(object.base.ploc.is_null());
            assert!(object.mystrbuf.is_null());
            assert!(object.tiestr.is_null());
            assert_eq!(object.fillch, 0);
        }
    }

    #[test]
    fn init_installs_the_msvc_defaults_and_allocates_the_locale() {
        let object = new_ios(true);
        assert_eq!(object.base.mystate, GOODBIT);
        assert_eq!(object.base.except, GOODBIT);
        assert_eq!(object.base.fmtfl, SKIPWS | DEC);
        assert_eq!(object.base.prec, 6);
        assert_eq!(object.base.wide, 0);
        assert_eq!(object.fillch, b' ' as i8);
        assert_eq!(object.mystrbuf, 0x1000usize as *mut u8);
        assert!(object.tiestr.is_null());
        assert!(!object.base.ploc.is_null());
        // `_Ploc` holds the global `_Locimp`.
        // SAFETY: `_Ploc` came from `new_locale_box`.
        let imp = unsafe { *object.base.ploc };
        assert_eq!(imp, msvcpp_locale::get_global_locale() as usize);
    }

    #[test]
    fn init_without_a_buffer_sets_badbit() {
        let mut object = new_ios(false);
        assert_eq!(object.base.mystate, BADBIT);
        assert_eq!(bad(object.as_mut() as *mut BasicIos as *const u8), 1);
        assert_eq!(fail(object.as_mut() as *mut BasicIos as *const u8), 1);
        assert_eq!(good(object.as_mut() as *mut BasicIos as *const u8), 0);
        assert_eq!(eof(object.as_mut() as *mut BasicIos as *const u8), 0);
    }

    #[test]
    fn clear_adds_badbit_only_when_the_buffer_is_missing() {
        let mut with_buffer = new_ios(true);
        let pointer = with_buffer.as_mut() as *mut BasicIos as *mut u8;
        clear_state(pointer, EOFBIT | FAILBIT, 0);
        // SAFETY: `pointer` is a live `basic_ios`.
        unsafe {
            assert_eq!((*pointer.cast::<BasicIos>()).base.mystate, EOFBIT | FAILBIT);
        }
        assert_eq!(eof(pointer), 1);
        assert_eq!(fail(pointer), 1);
        assert_eq!(bad(pointer), 0);
        assert_eq!(good(pointer), 0);
        // Bits outside `_Statmask` are dropped.
        clear_state(pointer, 0x7fff, 0);
        // SAFETY: as above.
        unsafe {
            assert_eq!((*pointer.cast::<BasicIos>()).base.mystate, STATMASK);
        }
        // Removing the buffer makes the next `clear` report `badbit`.
        // SAFETY: as above.
        unsafe { (*pointer.cast::<BasicIos>()).mystrbuf = std::ptr::null_mut() };
        clear_state(pointer, GOODBIT, 0);
        assert_eq!(bad(pointer), 1);
    }

    #[test]
    fn fill_returns_the_previous_character() {
        let mut object = new_ios(true);
        let pointer = object.as_mut() as *mut BasicIos as *mut u8;
        assert_eq!(fill(pointer, b'*' as i8), b' ' as i8);
        assert_eq!(fill(pointer, b'+' as i8), b'*' as i8);
        assert_eq!(widen(pointer, b'x' as i8), b'x' as i8);
        // Null objects are ignored instead of faulting.
        assert_eq!(fill(std::ptr::null_mut(), b'#' as i8), b'#' as i8);
    }

    #[test]
    fn setf_merges_flags_and_returns_the_old_value() {
        let mut object = new_ios(true);
        let pointer = object.as_mut() as *mut BasicIos as *mut u8;
        let old = setf(pointer, 0x0004); // uppercase
        assert_eq!(old, SKIPWS | DEC);
        // SAFETY: `pointer` is a live `basic_ios`.
        unsafe {
            assert_eq!(
                (*pointer.cast::<BasicIos>()).base.fmtfl,
                SKIPWS | DEC | 0x0004
            );
        }
        let old = setf_masked(pointer, 0x0800, 0x0e00); // hex under basefield
        assert_eq!(old, SKIPWS | DEC | 0x0004);
        // SAFETY: as above.
        unsafe {
            assert_eq!(
                (*pointer.cast::<BasicIos>()).base.fmtfl,
                SKIPWS | 0x0800 | 0x0004
            );
        }
        // Flags above `_Fmtmask` are dropped.
        setf(pointer, 0x1_0000);
        // SAFETY: as above.
        unsafe {
            assert_eq!(
                (*pointer.cast::<BasicIos>()).base.fmtfl,
                SKIPWS | 0x0800 | 0x0004
            );
        }
    }

    #[test]
    fn getloc_and_imbue_move_the_locale_reference() {
        let global = msvcpp_locale::get_global_locale() as usize;
        let other_imp = msvcpp_locale::new_locimp_flag(0) as usize;

        // A real stream buffer, because `imbue` forwards the locale to it.
        let mut buffer: Box<msvcpp_streambuf::Streambuf> =
            // SAFETY: zeroed storage, then initialised by the constructor.
            unsafe { Box::new(std::mem::zeroed()) };
        let buffer = buffer.as_mut() as *mut msvcpp_streambuf::Streambuf as *mut u8;
        msvcpp_streambuf::ctor(buffer);

        let mut object: Box<BasicIos> = unsafe { Box::new(std::mem::zeroed()) };
        let pointer = object.as_mut() as *mut BasicIos as *mut u8;
        ios_base_ctor(pointer);
        basic_ios_ctor(pointer);
        init(pointer, buffer, 0);

        assert_eq!(getloc(pointer), global);
        let other_locale = std::ptr::addr_of!(other_imp) as *const u8;

        let previous = imbue(pointer, other_locale);
        assert_eq!(previous, global);
        assert_eq!(getloc(pointer), other_imp, "ios_base keeps the new locale");
        // `basic_ios::imbue` also hands the locale to the attached buffer.
        assert_eq!(msvcpp_streambuf::getloc(buffer), other_imp);
        // `pubimbue` returns the locale the buffer held before.
        assert_eq!(msvcpp_streambuf::pubimbue(buffer, other_locale), other_imp);

        // A second `imbue` returns the locale installed by the first one.
        assert_eq!(imbue(pointer, other_locale), other_imp);

        // Null arguments are ignored.
        assert_eq!(imbue(std::ptr::null_mut(), other_locale), 0);
        assert_eq!(imbue(pointer, std::ptr::null()), 0);
        assert_eq!(getloc(std::ptr::null()), 0);

        msvcpp_streambuf::dtor(buffer);
        ios_base_dtor(pointer);
    }

    #[test]
    fn destructor_releases_the_locale_and_tolerates_uninitialised_objects() {
        let mut object = new_ios(true);
        ios_base_dtor(object.as_mut() as *mut BasicIos as *mut u8);
        assert!(object.base.ploc.is_null());

        // A `basic_ios()` that never ran `init` has a null `_Ploc`.
        let mut empty: Box<BasicIos> = unsafe { Box::new(std::mem::zeroed()) };
        ios_base_dtor(empty.as_mut() as *mut BasicIos as *mut u8);
        ios_base_dtor(std::ptr::null_mut());
        basic_ios_dtor(std::ptr::null_mut());
        ios_base_ctor(std::ptr::null_mut());
        basic_ios_ctor(std::ptr::null_mut());
        clear_state(std::ptr::null_mut(), GOODBIT, 0);
        init(std::ptr::null_mut(), std::ptr::null_mut(), 0);
        assert_eq!(good(std::ptr::null()), 0);
        assert_eq!(bad(std::ptr::null()), 0);
        assert_eq!(fail(std::ptr::null()), 0);
        assert_eq!(eof(std::ptr::null()), 0);
        assert_eq!(setf(std::ptr::null_mut(), 0), 0);
        assert_eq!(setf_masked(std::ptr::null_mut(), 0, 0), 0);
    }

    #[test]
    fn init_reports_standard_stream_registration() {
        let mut object: Box<BasicIos> = unsafe { Box::new(std::mem::zeroed()) };
        let pointer = object.as_mut() as *mut BasicIos as *mut u8;
        ios_base_ctor(pointer);
        basic_ios_ctor(pointer);
        init(pointer, std::ptr::null_mut(), 1);
        // SAFETY: `pointer` is a live `basic_ios`.
        unsafe {
            let state = (*pointer.cast::<BasicIos>()).base.mystate;
            assert_eq!(state, BADBIT, "no buffer means badbit, as in MSVC");
        }

        assert!(STANDARD_STREAMS
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .contains(&(pointer as usize)));

        ios_base_dtor(pointer);

        assert!(
            !STANDARD_STREAMS
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner())
                .contains(&(pointer as usize)),
            "destroyed stream must not remain registered"
        );
    }
}
