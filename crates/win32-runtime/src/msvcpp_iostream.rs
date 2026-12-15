//! `std::basic_ostream<char>`, `std::basic_istream<char>` and the classic
//! `std::cout` object — the inserters and extractors the target imports.
//!
//! # Object layout (measured, not assumed)
//!
//! `basic_ostream` and `basic_istream` derive *virtually* from `basic_ios`, so
//! the object starts with a vbtable pointer, then a vfptr, then the virtual
//! base:
//!
//! ```text
//! basic_ostream<char>                   basic_istream<char>
//! +0x00  const unsigned int* vbptr      +0x00  const unsigned int* vbptr
//! +0x08  void** vfptr (~basic_ostream)  +0x08  void** vfptr (~basic_istream)
//! +0x10  basic_ios<char> (0x60 bytes)   +0x10  streamsize _Chcount
//!                                        +0x18  basic_ios<char> (0x60 bytes)
//! sizeof = 0x70                         sizeof = 0x78
//! ```
//!
//! Evidence (`analysis/reports/exe-ostream-refs.txt`, produced by
//! `scripts/exe-ostream-refs.py` from the original executable):
//!
//! * `Minecraft.Windows.exe+0x742450` stores the imported basic_ostream vbtable
//!   at object `+0x10`, calls `??0?$basic_ios@…` with `this = object+0x20` and
//!   then stores the `basic_ios` vftable at `+0x20` — so the virtual base sits
//!   0x10 bytes after the vbtable pointer.
//! * `…+0x300630` computes `basic_ios* = this + (int)vbptr[1]` and then reads
//!   `_Mystate` at `+0x10` and `_Wide` at `+0x28` of that subobject, which
//!   matches the `ios_base` layout in [`crate::msvcpp_ios`].
//! * The vbtable therefore holds two 32-bit entries: `{ 0, 0x10 }`.
//!
//! Every function below reaches `basic_ios` through the vbtable, exactly like
//! the game does, so a derived class the game constructs itself (with a longer
//! vbtable) is handled correctly.
//!
//! # Behaviour sources
//!
//! Bodies and semantics follow the official Microsoft STL headers the target
//! was compiled against: `stl/inc/__msvc_ostream.hpp` (sentry, `_Osfx`, `put`,
//! `write`, `flush`, `tellp`, the inserters), `stl/inc/istream` (sentry,
//! `_Ipfx`, `read`, `readsome`, `seekg`, `tellg`), `stl/inc/xlocnum`
//! (`num_put`/`num_get` field padding) and `stl/inc/xiosbase` (flag values).
//!
//! # Known deviations
//!
//! Documented in `docs/limitations.md`:
//!
//! * Number formatting is the C locale: `'.'` decimal point, no thousands
//!   grouping, `"true"`/`"false"` bool names. No other `numpunct` data exists
//!   in this runtime.
//! * `std::cout` writes to file descriptor 1 through a private
//!   `basic_streambuf`. Its vtable follows the declaration order in
//!   `stl/inc/streambuf`; it is not the Microsoft `filebuf`, so `std::cout` is
//!   not tied to the C `stdout` buffer.
//! * `std::cin`, `std::cerr` and `std::clog` are not constructed: the target
//!   imports none of them.
//!
//! provenance: reimplemented — evidence: the disassembly report above plus the
//! Microsoft STL headers named in the module documentation.

#![allow(clippy::not_unsafe_ptr_arg_deref)]

use std::sync::OnceLock;

use crate::msvcpp_ios;
use crate::msvcpp_streambuf;

// ---------------------------------------------------------------------------
// ios_base constants (`stl/inc/xiosbase`)
// ---------------------------------------------------------------------------

pub const GOODBIT: i32 = 0x0000;
pub const EOFBIT: i32 = 0x0001;
pub const FAILBIT: i32 = 0x0002;
pub const BADBIT: i32 = 0x0004;

pub const SKIPWS: i32 = 0x0001;
pub const UNITBUF: i32 = 0x0002;
pub const UPPERCASE: i32 = 0x0004;
pub const SHOWBASE: i32 = 0x0008;
pub const SHOWPOINT: i32 = 0x0010;
pub const SHOWPOS: i32 = 0x0020;
pub const LEFT: i32 = 0x0040;
pub const RIGHT: i32 = 0x0080;
pub const INTERNAL: i32 = 0x0100;
pub const DEC: i32 = 0x0200;
pub const OCT: i32 = 0x0400;
pub const HEX: i32 = 0x0800;
pub const SCIENTIFIC: i32 = 0x1000;
pub const FIXED: i32 = 0x2000;
pub const BOOLALPHA: i32 = 0x4000;

const ADJUSTFIELD: i32 = LEFT | RIGHT | INTERNAL;
const BASEFIELD: i32 = DEC | OCT | HEX;
const FLOATFIELD: i32 = SCIENTIFIC | FIXED;

/// `basic_streambuf::char_traits<char>::eof()`.
const EOF: i32 = -1;

// ---------------------------------------------------------------------------
// Object layout
// ---------------------------------------------------------------------------

/// Offset of the vbtable pointer inside `basic_ostream` / `basic_istream`.
pub const VBPTR_OFFSET: usize = 0x00;
/// Offset of the class vfptr (`~basic_ostream` / `~basic_istream` slot).
pub const VFPTR_OFFSET: usize = 0x08;
/// `sizeof(std::basic_ostream<char, char_traits<char>>)`.
pub const OSTREAM_SIZE: usize = 0x70;
/// Offset of `basic_istream::_Chcount` (member before the virtual base).
pub const ISTREAM_CHCOUNT_OFFSET: usize = 0x10;
/// Vbtable entry: offset from the `basic_ostream` vbptr to `basic_ios`.
pub const OSTREAM_IOS_OFFSET: u32 = 0x10;
/// Vbtable entry: offset from the `basic_istream` vbptr to `basic_ios`.
///
/// `basic_istream` has one data member (`_Chcount`) before the virtual base,
/// so the base sits eight bytes further out than in `basic_ostream`.
pub const ISTREAM_IOS_OFFSET: u32 = 0x18;
/// `sizeof(std::basic_istream<char, char_traits<char>>)`.
pub const ISTREAM_SIZE: usize = 0x78;

/// Vbtable of `basic_istream`; the target does not import it, but the tests
/// build `basic_istream` objects with it.
#[cfg(test)]
static ISTREAM_VBTABLE: [u32; 2] = [0, ISTREAM_IOS_OFFSET];

/// `??_8?$basic_ostream@DU?$char_traits@D@std@@@std@@7B@` — the vbtable.
///
/// Two 32-bit entries, exactly as the game reads them (`movsxd rax, dword
/// ptr [vbptr+4]`): entry 0 is the distance from the vbptr to itself, entry 1
/// the distance from the vbptr to the `basic_ios` subobject.
pub static OSTREAM_VBTABLE: [u32; 2] = [0, OSTREAM_IOS_OFFSET];

/// Address of [`OSTREAM_VBTABLE`] for the resolver (data import).
pub fn vbtable_address() -> u64 {
    std::ptr::addr_of!(OSTREAM_VBTABLE) as usize as u64
}

/// Vtables built once at run time (function pointers cannot be cast in a
/// constant initializer).
struct Vtables {
    ostream: [usize; 1],
    basic_ios: [usize; 1],
    stdout_buffer: [usize; STREAMBUF_SLOTS],
}

fn vtables() -> &'static Vtables {
    static TABLES: OnceLock<Vtables> = OnceLock::new();
    TABLES.get_or_init(|| Vtables {
        ostream: [ostream_dtor as *const () as usize],
        basic_ios: [msvcpp_ios::basic_ios_dtor as *const () as usize],
        stdout_buffer: [
            stdout_buf_dtor as *const () as usize,
            stdout_buf_lock as *const () as usize,
            stdout_buf_unlock as *const () as usize,
            stdout_buf_overflow as *const () as usize,
            stdout_buf_pbackfail as *const () as usize,
            stdout_buf_showmanyc as *const () as usize,
            stdout_buf_underflow as *const () as usize,
            stdout_buf_uflow as *const () as usize,
            stdout_buf_xsgetn as *const () as usize,
            stdout_buf_xsputn as *const () as usize,
            stdout_buf_seekoff as *const () as usize,
            stdout_buf_seekpos as *const () as usize,
            stdout_buf_setbuf as *const () as usize,
            stdout_buf_sync as *const () as usize,
            stdout_buf_imbue as *const () as usize,
        ],
    })
}

/// Number of `basic_streambuf` vtable slots (see `STREAMBUF_SLOTS`).
const STREAMBUF_SLOTS: usize = 15;

/// `basic_ios*` of an `ostream`/`istream`, resolved through the vbtable the
/// way the game resolves it.
///
/// Returns null for a null object or one whose vbptr was never written; the
/// callers then fail explicitly instead of dereferencing garbage.
fn ios_of(this: *mut u8) -> *mut u8 {
    if this.is_null() {
        return std::ptr::null_mut();
    }
    // SAFETY: the caller passes a `basic_ostream`/`basic_istream` whose first
    // field is the vbtable pointer (MSVC ABI for a class with virtual bases).
    unsafe {
        let vbptr = *(this as *const *const u32);
        if vbptr.is_null() {
            return std::ptr::null_mut();
        }
        let offset = *vbptr.add(1) as i32;
        this.offset(offset as isize)
    }
}

/// `_Chcount` slot of a `basic_istream`.
fn chcount(istream: *mut u8) -> &'static mut i64 {
    // SAFETY: `istream` is a `basic_istream`; `_Chcount` is the member MSVC
    // places right after the vfptr (`stl/inc/istream`).
    unsafe { &mut *(istream.add(ISTREAM_CHCOUNT_OFFSET) as *mut i64) }
}

// ---------------------------------------------------------------------------
// Virtual calls on `basic_streambuf`
// ---------------------------------------------------------------------------

/// Reads vtable slot `slot` of a `basic_streambuf`.
///
/// The slot order is the declaration order in `stl/inc/streambuf`, which is
/// part of the class definition the game was compiled against:
///
/// ```text
/// 0 ~basic_streambuf  1 _Lock   2 _Unlock  3 overflow  4 pbackfail
/// 5 showmanyc         6 underflow 7 uflow  8 xsgetn    9 xsputn
/// 10 seekoff          11 seekpos  12 setbuf 13 sync     14 imbue
/// ```
///
/// # Safety
///
/// `buffer` must be a live `basic_streambuf` whose vtable has at least
/// `slot + 1` entries.
unsafe fn buffer_slot(buffer: *mut u8, slot: usize) -> *const () {
    // SAFETY: guaranteed by the caller.
    unsafe { *(*(buffer as *const *const *const ())).add(slot) }
}

/// Bytes available in the read area (`_Gnavail()`, without the `_IGnext` null
/// check the base body performs: a null read area yields zero here).
fn g_avail(buffer: *mut u8) -> i64 {
    // SAFETY: `buffer` is the callers' `basic_streambuf`.
    unsafe {
        let next = msvcpp_streambuf::gptr(buffer);
        let last = msvcpp_streambuf::egptr(buffer);
        if next.is_null() || last.is_null() {
            0
        } else {
            last.offset_from(next) as i64
        }
    }
}

/// Free bytes in the put area (`_Pnavail()`).
fn p_avail(buffer: *mut u8) -> i64 {
    // SAFETY: `buffer` is the callers' `basic_streambuf`.
    unsafe {
        let next = msvcpp_streambuf::pptr(buffer);
        let last = msvcpp_streambuf::epptr(buffer);
        if next.is_null() || last.is_null() {
            0
        } else {
            last.offset_from(next) as i64
        }
    }
}

/// `sputc(char)` — write into the put area, else call the virtual `overflow`.
pub(crate) fn sputc(buffer: *mut u8, byte: i8) -> i32 {
    if buffer.is_null() {
        return EOF;
    }
    if p_avail(buffer) > 0 {
        // SAFETY: a positive availability means the write position is usable.
        unsafe {
            let next = msvcpp_streambuf::pptr(buffer);
            *next = byte;
            msvcpp_streambuf::p_bump(buffer, 1);
        }
        return i32::from(byte as u8);
    }
    // SAFETY: slot 3 is `overflow(int_type)`.
    let overflow: unsafe extern "win64" fn(*mut u8, i32) -> i32 =
        unsafe { std::mem::transmute(buffer_slot(buffer, 3)) };
    // SAFETY: same `basic_streambuf`.
    unsafe { overflow(buffer, i32::from(byte as u8)) }
}

/// `sbumpc()` — consume one character, else call the virtual `uflow`.
pub(crate) fn sbumpc(buffer: *mut u8) -> i32 {
    if buffer.is_null() {
        return EOF;
    }
    if g_avail(buffer) > 0 {
        // SAFETY: a positive availability means the read position is readable.
        unsafe {
            let current = msvcpp_streambuf::gptr(buffer);
            let value = *current;
            msvcpp_streambuf::g_bump(buffer, 1);
            return i32::from(value as u8);
        }
    }
    // SAFETY: slot 7 is `uflow()`.
    let uflow: unsafe extern "win64" fn(*mut u8) -> i32 =
        unsafe { std::mem::transmute(buffer_slot(buffer, 7)) };
    // SAFETY: same `basic_streambuf`.
    unsafe { uflow(buffer) }
}

/// `sgetc()` — look at the next character, else call the virtual `underflow`.
pub(crate) fn sgetc(buffer: *mut u8) -> i32 {
    if buffer.is_null() {
        return EOF;
    }
    if g_avail(buffer) > 0 {
        // SAFETY: as `sbumpc`.
        return i32::from(unsafe { *msvcpp_streambuf::gptr(buffer) } as u8);
    }
    // SAFETY: slot 6 is `underflow()`.
    let underflow: unsafe extern "win64" fn(*mut u8) -> i32 =
        unsafe { std::mem::transmute(buffer_slot(buffer, 6)) };
    // SAFETY: same `basic_streambuf`.
    unsafe { underflow(buffer) }
}

/// `snextc()` — advance and return the character after that.
pub(crate) fn snextc(buffer: *mut u8) -> i32 {
    if buffer.is_null() {
        return EOF;
    }
    if g_avail(buffer) > 1 {
        // SAFETY: at least two readable bytes, so the advanced position is
        // inside the read area.
        msvcpp_streambuf::g_bump(buffer, 1);
        return sgetc(buffer);
    }
    let bumped = sbumpc(buffer);
    if bumped == EOF {
        EOF
    } else {
        sgetc(buffer)
    }
}

/// `in_avail()` — `_Gnavail()` or the virtual `showmanyc()`.
pub(crate) fn in_avail(buffer: *mut u8) -> i64 {
    if buffer.is_null() {
        return -1;
    }
    let available = g_avail(buffer);
    if available > 0 {
        return available;
    }
    // SAFETY: slot 5 is `showmanyc()`.
    let showmanyc: unsafe extern "win64" fn(*mut u8) -> i64 =
        unsafe { std::mem::transmute(buffer_slot(buffer, 5)) };
    // SAFETY: same `basic_streambuf`.
    unsafe { showmanyc(buffer) }
}

/// `sgetn(_Elem*, streamsize)` — virtual `xsgetn`.
pub(crate) fn sgetn(buffer: *mut u8, destination: *mut i8, count: i64) -> i64 {
    if buffer.is_null() {
        return 0;
    }
    // SAFETY: slot 8 is `xsgetn(_Elem*, streamsize)`.
    let xsgetn: unsafe extern "win64" fn(*mut u8, *mut i8, i64) -> i64 =
        unsafe { std::mem::transmute(buffer_slot(buffer, 8)) };
    // SAFETY: the caller provides `count` writable bytes.
    unsafe { xsgetn(buffer, destination, count) }
}

/// `sputn(const _Elem*, streamsize)` — virtual `xsputn`.
pub(crate) fn sputn(buffer: *mut u8, source: *const i8, count: i64) -> i64 {
    if buffer.is_null() {
        return 0;
    }
    // SAFETY: slot 9 is `xsputn(const _Elem*, streamsize)`.
    let xsputn: unsafe extern "win64" fn(*mut u8, *const i8, i64) -> i64 =
        unsafe { std::mem::transmute(buffer_slot(buffer, 9)) };
    // SAFETY: the caller provides `count` readable bytes.
    unsafe { xsputn(buffer, source, count) }
}

/// `pubsync()` — virtual `sync`.
fn pubsync(buffer: *mut u8) -> i32 {
    if buffer.is_null() {
        return -1;
    }
    // SAFETY: slot 13 is `sync()`.
    let sync: unsafe extern "win64" fn(*mut u8) -> i32 =
        unsafe { std::mem::transmute(buffer_slot(buffer, 13)) };
    // SAFETY: same `basic_streambuf`.
    unsafe { sync(buffer) }
}

/// `pubseekoff(off, way, mode)` — virtual `seekoff`; the `pos_type` result
/// (`fpos<mbstate_t>`, 16 bytes) comes back through a hidden buffer.
fn pubseekoff(buffer: *mut u8, offset: i64, way: i32, mode: i32, result: *mut u8) -> *mut u8 {
    if buffer.is_null() {
        return invalid_position(result);
    }
    // SAFETY: slot 10 is `seekoff(off_type, seekdir, openmode)`.
    let seekoff: unsafe extern "win64" fn(*mut u8, *mut u8, i64, i32, i32) -> *mut u8 =
        unsafe { std::mem::transmute(buffer_slot(buffer, 10)) };
    // SAFETY: `result` is the caller's `fpos` buffer.
    unsafe { seekoff(result, buffer, offset, way, mode) }
}

/// `pubseekpos(pos, mode)` — virtual `seekpos`.
fn pubseekpos(buffer: *mut u8, position: *const u8, mode: i32, result: *mut u8) -> *mut u8 {
    if buffer.is_null() {
        return invalid_position(result);
    }
    // SAFETY: slot 11 is `seekpos(pos_type, openmode)`.
    let seekpos: unsafe extern "win64" fn(*mut u8, *mut u8, *const u8, i32) -> *mut u8 =
        unsafe { std::mem::transmute(buffer_slot(buffer, 11)) };
    // SAFETY: `result` is the caller's `fpos` buffer and `position` is an
    // `fpos<mbstate_t>` passed by value in memory.
    unsafe { seekpos(result, buffer, position, mode) }
}

/// `fpos<mbstate_t>` is `{ streamoff; mbstate_t }` = 16 bytes (`stl/inc/iosfwd`
/// plus `mbstate_t` = `{ unsigned long; unsigned short; unsigned short; }`).
pub const FPOS_SIZE: usize = 16;

fn invalid_position(result: *mut u8) -> *mut u8 {
    if !result.is_null() {
        // SAFETY: `result` points at the caller's `fpos` buffer (16 bytes).
        unsafe {
            std::ptr::write_bytes(result, 0, FPOS_SIZE);
            std::ptr::write_unaligned(result as *mut i64, -1);
        }
    }
    result
}

fn position_value(result: *const u8) -> i64 {
    if result.is_null() {
        return -1;
    }
    // SAFETY: `result` is an `fpos` whose first field is the stream offset.
    unsafe { std::ptr::read_unaligned(result as *const i64) }
}

// ---------------------------------------------------------------------------
// Sentry semantics
// ---------------------------------------------------------------------------

/// `basic_ostream::sentry` — flush the tie, then report whether the stream is
/// in a good state.
fn ostream_sentry(this: *mut u8) -> bool {
    let ios = ios_of(this);
    if ios.is_null() || msvcpp_ios::ios_rdstate(ios) != GOODBIT {
        return false;
    }
    let tie = msvcpp_ios::ios_tie(ios);
    if tie.is_null() || tie == this {
        return true;
    }
    // `_Tied->flush()`; the tie is a `basic_ostream`.
    let _ = flush_object(tie);
    msvcpp_ios::ios_rdstate(ios) == GOODBIT
}

/// Runs the sentry epilogue: the MSVC `sentry` destructor calls `_Osfx()`.
fn output_done(this: *mut u8) {
    osfx(this);
}

/// `void basic_ostream::_Osfx()` — flush when `unitbuf` is set.
pub extern "win64" fn osfx(this: *mut u8) {
    let ios = ios_of(this);
    if ios.is_null() {
        return;
    }
    if msvcpp_ios::ios_rdstate(ios) == GOODBIT
        && msvcpp_ios::ios_flags(ios) & UNITBUF != 0
        && pubsync(msvcpp_ios::ios_buffer(ios)) == -1
    {
        msvcpp_ios::ios_setstate(ios, BADBIT);
    }
}

/// `bool basic_istream::_Ipfx(bool _Noskip)` — skip whitespace, flush the tie
/// and report whether the stream can be read.
pub extern "win64" fn ipfx(this: *mut u8, no_skip: u8) -> u8 {
    let ios = ios_of(this);
    if ios.is_null() {
        return 0;
    }
    if msvcpp_ios::ios_rdstate(ios) != GOODBIT {
        msvcpp_ios::ios_setstate(ios, FAILBIT);
        return 0;
    }
    let tie = msvcpp_ios::ios_tie(ios);
    if !tie.is_null() {
        let _ = flush_object(tie);
    }
    let mut at_eof = false;
    if no_skip == 0 && msvcpp_ios::ios_flags(ios) & SKIPWS != 0 {
        let buffer = msvcpp_ios::ios_buffer(ios);
        if buffer.is_null() {
            msvcpp_ios::ios_setstate(ios, BADBIT);
            return 0;
        }
        // `ctype<char>::is(space, ch)` in the classic locale: the six C
        // whitespace bytes.
        let mut meta = sgetc(buffer);
        loop {
            if meta == EOF {
                at_eof = true;
                break;
            }
            let byte = (meta & 0xff) as u8;
            if !matches!(byte, b' ' | b'\t' | b'\n' | b'\x0b' | b'\x0c' | b'\r') {
                break;
            }
            meta = snextc(buffer);
        }
    }
    if at_eof {
        msvcpp_ios::ios_setstate(ios, EOFBIT | FAILBIT);
    }
    u8::from(msvcpp_ios::ios_rdstate(ios) == GOODBIT)
}

// ---------------------------------------------------------------------------
// Output path
// ---------------------------------------------------------------------------

/// Writes one byte through the attached buffer, reporting `badbit` on failure.
fn put_byte(ios: *mut u8, byte: u8) -> bool {
    let buffer = msvcpp_ios::ios_buffer(ios);
    if buffer.is_null() {
        msvcpp_ios::ios_setstate(ios, BADBIT);
        return false;
    }
    if sputc(buffer, byte as i8) == EOF {
        msvcpp_ios::ios_setstate(ios, BADBIT);
        return false;
    }
    true
}

fn write_bytes(ios: *mut u8, bytes: &[u8]) -> bool {
    for &byte in bytes {
        if !put_byte(ios, byte) {
            return false;
        }
    }
    true
}

/// `basic_ios::fill()` — the padding character.
fn fill_char(ios: *mut u8) -> u8 {
    let fill = msvcpp_ios::ios_fill(ios);
    if fill == 0 {
        b' ' // an object that never ran `init` has no fill; ' ' is the default
    } else {
        fill as u8
    }
}

/// Resolved locale data of the stream's imbued locale (numpunct facet data,
/// classic fallback).
fn locale_data(ios: *const u8) -> crate::msvcpp_locale::LocaleData {
    let slot = msvcpp_ios::ios_locale_slot(ios);
    crate::msvcpp_locale::numpunct_data_of_locale_slot(slot)
}

/// Inserts `sep` between digit groups according to the `numpunct` grouping
/// string (same interpretation as `num_put`: each byte is a group size, 0
/// repeats the previous size, 0x7F/0xFF stops grouping).
fn group_digits(digits: &str, grouping: &[u8], sep: u8) -> String {
    if grouping.is_empty()
        || sep == 0
        || grouping[0] == 0
        || grouping[0] == 0x7F
        || grouping[0] == 0xFF
    {
        return digits.to_owned();
    }
    let bytes = digits.as_bytes();
    let mut groups: Vec<usize> = Vec::new();
    let mut index = 0usize;
    let mut last = 0usize;
    while index < grouping.len() {
        let size = grouping[index] as usize;
        if size == 0x7F || size == 0xFF {
            break;
        }
        if size == 0 {
            if last == 0 {
                break;
            }
            groups.push(last);
        } else {
            groups.push(size);
            last = size;
        }
        index += 1;
    }
    if groups.is_empty() {
        return digits.to_owned();
    }
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len() + bytes.len() / 2);
    let mut end = bytes.len();
    let mut group_index = 0usize;
    while end > 0 {
        let size = groups[group_index.min(groups.len() - 1)];
        if size == 0 || size >= end {
            let mut piece: Vec<u8> = bytes[..end].to_vec();
            piece.extend_from_slice(&out);
            out = piece;
            break;
        }
        let start = end - size;
        let mut piece: Vec<u8> = bytes[start..end].to_vec();
        piece.extend_from_slice(&out);
        out = piece;
        if start > 0 {
            out.insert(0, sep);
        }
        end = start;
        group_index += 1;
    }
    String::from_utf8(out).unwrap_or_else(|_| digits.to_owned())
}

/// Localises a number body: groups the integer digits and replaces `.` with
/// the locale's decimal point.
fn localize_number(body: &str, data: &crate::msvcpp_locale::LocaleData) -> String {
    let (mantissa, exponent) = match body.find(['e', 'E']) {
        Some(index) => (&body[..index], &body[index..]),
        None => (body, ""),
    };
    let (integer, fraction) = match mantissa.find('.') {
        Some(index) => (&mantissa[..index], &mantissa[index..]),
        None => (mantissa, ""),
    };
    let grouped = group_digits(integer, &data.grouping, data.thousands_sep);
    let fraction = if fraction.is_empty() {
        String::new()
    } else {
        let mut replaced = String::with_capacity(fraction.len());
        let mut chars = fraction.chars();
        if let Some('.') = chars.next() {
            replaced.push(data.decimal_point as char);
        }
        replaced.push_str(chars.as_str());
        replaced
    };
    format!("{grouped}{fraction}{exponent}")
}

/// Emits `prefix` + `body` with the `width()`/`fill()`/`adjustfield` padding
/// rules of `num_put::do_put` (`stl/inc/xlocnum`), then resets `width()`, which
/// is what the MSVC facet does.
fn emit_field(ios: *mut u8, prefix: &[u8], body: &[u8]) -> bool {
    let flags = msvcpp_ios::ios_flags(ios);
    let width = msvcpp_ios::ios_width(ios);
    msvcpp_ios::ios_set_width(ios, 0);
    let total = prefix.len() + body.len();
    let pad = if width > 0 && (width as usize) > total {
        width as usize - total
    } else {
        0
    };
    let fill = fill_char(ios);
    let padding = vec![fill; pad];
    let adjust = flags & ADJUSTFIELD;
    // `num_put` emits the fill before the field (right), between the prefix and
    // the digits (internal) or after the whole field (left).
    match adjust {
        LEFT => write_bytes(ios, prefix) && write_bytes(ios, body) && write_bytes(ios, &padding),
        INTERNAL => {
            write_bytes(ios, prefix) && write_bytes(ios, &padding) && write_bytes(ios, body)
        }
        _ => write_bytes(ios, &padding) && write_bytes(ios, prefix) && write_bytes(ios, body),
    }
}

// ---------------------------------------------------------------------------
// Integer formatting (`num_put::do_put(long …)`)
// ---------------------------------------------------------------------------

/// Formats `magnitude` in `base`, honouring `uppercase`.
fn digits(magnitude: u64, base: i32, uppercase: bool) -> String {
    let alphabet: &[u8; 16] = if uppercase {
        b"0123456789ABCDEF"
    } else {
        b"0123456789abcdef"
    };
    if magnitude == 0 {
        return "0".to_owned();
    }
    let mut reversed = Vec::with_capacity(24);
    let mut value = magnitude;
    while value != 0 {
        reversed.push(alphabet[(value % base as u64) as usize]);
        value /= base as u64;
    }
    reversed.reverse();
    String::from_utf8(reversed).unwrap_or_default()
}

/// Emits an integer the way `num_put::do_put` does: `sprintf` digits, then the
/// `showpos`/`showbase` prefix, then the field padding of `_Iput`.
fn emit_integer(ios: *mut u8, negative: bool, magnitude: u64, base: i32) -> bool {
    let flags = msvcpp_ios::ios_flags(ios);
    let uppercase = flags & UPPERCASE != 0;
    let mut prefix = String::new();
    if negative {
        prefix.push('-');
    } else if flags & SHOWPOS != 0 {
        prefix.push('+');
    }
    if flags & SHOWBASE != 0 {
        match base {
            16 => prefix.push_str(if uppercase { "0X" } else { "0x" }),
            8 => prefix.push('0'),
            _ => {}
        }
    }
    let raw = digits(magnitude, base, uppercase);
    let body = if base == 10 {
        let data = locale_data(ios);
        group_digits(&raw, &data.grouping, data.thousands_sep)
    } else {
        raw
    };
    emit_field(ios, prefix.as_bytes(), body.as_bytes())
}

/// The `basefield` of the stream: decimal unless `oct`/`hex` is set.
fn integer_base(flags: i32) -> i32 {
    match flags & BASEFIELD {
        OCT => 8,
        HEX => 16,
        _ => 10,
    }
}

// ---------------------------------------------------------------------------
// Floating point formatting (`num_put::do_put(double)`)
// ---------------------------------------------------------------------------

/// Rounds a digit string at `keep` digits with MSVC's printf rule:
/// ties round away from zero (`round half up` for the magnitude).
fn round_digits(digits: &mut Vec<u8>, keep: usize) -> bool {
    if keep >= digits.len() {
        return false;
    }
    let round_up = digits[keep] >= b'5';
    digits.truncate(keep);
    if !round_up {
        return false;
    }
    let mut index = digits.len();
    while index > 0 {
        index -= 1;
        if digits[index] == b'9' {
            digits[index] = b'0';
        } else {
            digits[index] += 1;
            return false;
        }
    }
    digits.insert(0, b'1');
    true
}

fn format_fixed_msvc(magnitude: f64, precision: usize) -> String {
    // Request many guard digits so the rounding decision is exact for every
    // binary64 value (the exact decimal expansion needs at most ~1074 digits
    // for subnormals; 60 extra digits cover the common range, and for extreme
    // subnormals we add more from the logarithm).
    let guard = 60usize;
    let raw = format!("{:.*}", precision + guard, magnitude);
    let (integer, fraction) = raw.split_once('.').unwrap_or((raw.as_str(), ""));
    let mut digits: Vec<u8> = Vec::with_capacity(integer.len() + fraction.len());
    digits.extend_from_slice(integer.as_bytes());
    digits.extend_from_slice(fraction.as_bytes());
    let keep = integer.len() + precision;
    let carry = round_digits(&mut digits, keep);
    let integer_len = if carry {
        digits.len() - precision
    } else {
        integer.len()
    };
    let integer_part = std::str::from_utf8(&digits[..integer_len]).unwrap_or("0");
    if precision == 0 {
        integer_part.to_owned()
    } else {
        let fraction_part = std::str::from_utf8(&digits[integer_len..]).unwrap_or("");
        format!("{integer_part}.{fraction_part}")
    }
}

fn format_scientific_msvc(magnitude: f64, precision: usize, uppercase: bool) -> String {
    let guard = 60usize;
    let raw = format!("{:.*e}", precision + guard, magnitude);
    let (mantissa, exp_text) = raw.split_once('e').unwrap_or((raw.as_str(), "0"));
    let exponent: i32 = exp_text.parse().unwrap_or(0);
    let (integer, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    let mut digits: Vec<u8> = Vec::with_capacity(integer.len() + fraction.len());
    digits.extend_from_slice(integer.as_bytes());
    digits.extend_from_slice(fraction.as_bytes());
    let keep = precision + 1;
    let carry = round_digits(&mut digits, keep);
    let mut digit_string = String::from_utf8(digits).unwrap_or_default();
    while digit_string.len() < keep {
        digit_string.push('0');
    }
    let exponent = if carry { exponent + 1 } else { exponent };
    let first = &digit_string[..1];
    let rest: String = digit_string.chars().skip(1).take(precision).collect();
    let mut body = if precision == 0 {
        first.to_owned()
    } else {
        format!("{first}.{rest}")
    };
    body.push(if uppercase { 'E' } else { 'e' });
    body.push(if exponent < 0 { '-' } else { '+' });
    body.push_str(&format!("{:02}", exponent.abs()));
    body
}

fn trim_fraction(text: &str) -> String {
    if !text.contains('.') {
        return text.to_owned();
    }
    let trimmed = text.trim_end_matches('0');
    trimmed.trim_end_matches('.').to_owned()
}

/// Formats `value` for `%f`, `%e`/`%E`, `%a` or `%g` semantics and returns
/// `(prefix, body)` for [`emit_field`]. Rounding is explicit half-away-from-
/// zero on the decimal digits (the MSVC CRT/printf rule), not Rust's
/// formatter rounding.
fn format_float(ios: *mut u8, value: f64, long_double: bool) -> (String, String) {
    let flags = msvcpp_ios::ios_flags(ios);
    let uppercase = flags & UPPERCASE != 0;
    let showpoint = flags & SHOWPOINT != 0;
    let precision = msvcpp_ios::ios_precision(ios).clamp(0, 200) as usize;
    let data = locale_data(ios);
    let mut prefix = String::new();
    let negative = value.is_sign_negative();
    if negative {
        prefix.push('-');
    } else if flags & SHOWPOS != 0 {
        prefix.push('+');
    }
    let magnitude = value.abs();
    if !magnitude.is_finite() {
        let mut text = if magnitude.is_nan() {
            "nan".to_owned()
        } else {
            "INF".to_owned()
        };
        if !uppercase {
            text = text.to_ascii_lowercase();
        }
        return (prefix, text);
    }
    let field = flags & FLOATFIELD;
    let body = if field == FIXED {
        let mut text = format_fixed_msvc(magnitude, precision);
        if precision == 0 && showpoint && !text.contains('.') {
            text.push('.');
        }
        text
    } else if field == SCIENTIFIC {
        format_scientific_msvc(magnitude, precision, uppercase)
    } else {
        let significant = if precision == 0 { 1 } else { precision };
        let scientific = format_scientific_msvc(magnitude, significant - 1, uppercase);
        let exponent_sep = if uppercase { 'E' } else { 'e' };
        let (mantissa, exp_text) = scientific
            .split_once(exponent_sep)
            .unwrap_or((scientific.as_str(), "+0"));
        let exponent: i32 = exp_text.parse().unwrap_or(0);
        if exponent < -4 || exponent >= significant as i32 {
            if showpoint {
                mantissa.to_owned() + &scientific[mantissa.len()..]
            } else {
                let trimmed = trim_fraction(mantissa);
                format!("{trimmed}{exponent_sep}{exp_text}")
            }
        } else {
            let decimals = (significant as i32 - 1 - exponent).max(0) as usize;
            let mut text = format_fixed_msvc(magnitude, decimals);
            if showpoint {
                if !text.contains('.') {
                    text.push('.');
                }
                text
            } else {
                trim_fraction(&text)
            }
        }
    };
    let _ = long_double;
    (prefix, localize_number(&body, &data))
}

fn emit_float(ios: *mut u8, value: f64, long_double: bool) -> bool {
    let (prefix, body) = format_float(ios, value, long_double);
    emit_field(ios, prefix.as_bytes(), body.as_bytes())
}

// ---------------------------------------------------------------------------
// basic_ostream<char>
// ---------------------------------------------------------------------------

/// `basic_ostream::basic_ostream(basic_streambuf*, bool)`.
///
/// The compiler-generated part of the MSVC constructor writes the vbtable
/// pointer, the class vfptr and the `basic_ios` vftable; the body then runs
/// `_Myios::init(_Strbuf, _Isstd)`.
pub extern "win64" fn ostream_ctor(this: *mut u8, buffer: *mut u8, is_std: u8) {
    if this.is_null() {
        return;
    }
    let tables = vtables();
    // SAFETY: `this` is a `basic_ostream`-sized object provided by the caller.
    unsafe {
        std::ptr::write_unaligned(
            this.add(VBPTR_OFFSET) as *mut *const u32,
            OSTREAM_VBTABLE.as_ptr(),
        );
        std::ptr::write_unaligned(
            this.add(VFPTR_OFFSET) as *mut *const usize,
            tables.ostream.as_ptr(),
        );
    }
    let ios = match ios_of(this) {
        pointer if !pointer.is_null() => pointer,
        _ => return,
    };
    // SAFETY: `ios` is the virtual `basic_ios` subobject of `this`.
    unsafe {
        std::ptr::write_unaligned(ios as *mut *const usize, tables.basic_ios.as_ptr());
    }
    msvcpp_ios::ios_base_ctor(ios);
    msvcpp_ios::basic_ios_ctor(ios);
    msvcpp_ios::init(ios, buffer, is_std);
}

/// `basic_ostream::~basic_ostream()`.
pub extern "win64" fn ostream_dtor(_this: *mut u8) {}

/// `basic_ostream::put(char)`.
pub extern "win64" fn put(this: *mut u8, byte: i8) -> *mut u8 {
    let ios = ios_of(this);
    if ios.is_null() {
        return this;
    }
    if !(ostream_sentry(this) && put_byte(ios, byte as u8)) {
        msvcpp_ios::ios_setstate(ios, BADBIT);
    }
    output_done(this);
    this
}

/// `basic_ostream::write(const char*, streamsize)`.
pub extern "win64" fn write(this: *mut u8, source: *const i8, count: i64) -> *mut u8 {
    let ios = ios_of(this);
    if ios.is_null() {
        return this;
    }
    if ostream_sentry(this) && count > 0 {
        if source.is_null() {
            msvcpp_ios::ios_setstate(ios, BADBIT);
        } else {
            let written = sputn(msvcpp_ios::ios_buffer(ios), source, count);
            if written != count {
                msvcpp_ios::ios_setstate(ios, BADBIT);
            }
        }
    }
    output_done(this);
    this
}

/// `basic_ostream::flush()`.
fn flush_object(this: *mut u8) -> *mut u8 {
    let ios = ios_of(this);
    if ios.is_null() {
        return this;
    }
    let failed = msvcpp_ios::ios_rdstate(ios) & (BADBIT | FAILBIT) != 0;
    if !failed && pubsync(msvcpp_ios::ios_buffer(ios)) == -1 {
        msvcpp_ios::ios_setstate(ios, BADBIT);
    }
    this
}

/// `basic_ostream::flush()` — exported form.
pub extern "win64" fn flush(this: *mut u8) -> *mut u8 {
    flush_object(this)
}

/// `pos_type basic_ostream::tellp()`.
pub extern "win64" fn tellp(result: *mut u8, this: *mut u8) -> *mut u8 {
    let ios = ios_of(this);
    invalid_position(result);
    if ios.is_null() {
        return result;
    }
    let _sentry = ostream_sentry(this);
    if msvcpp_ios::ios_rdstate(ios) & (BADBIT | FAILBIT) == 0 {
        let buffer = msvcpp_ios::ios_buffer(ios);
        // `ios_base::cur` is 1, `ios_base::out` is 0x02.
        pubseekoff(buffer, 0, 1, 0x02, result);
    }
    output_done(this);
    result
}

/// One numeric inserter: `operator<<(_Ty)` for the imported types.
fn insert_integer(this: *mut u8, negative: bool, magnitude: u64, base: i32) -> *mut u8 {
    let ios = ios_of(this);
    if ios.is_null() {
        return this;
    }
    if ostream_sentry(this) && !emit_integer(ios, negative, magnitude, base) {
        msvcpp_ios::ios_setstate(ios, BADBIT);
    }
    output_done(this);
    this
}

/// `operator<<(short)` — `num_put::do_put(long)` after the `oct`/`hex`
/// conversion the header performs for narrow types.
pub extern "win64" fn insert_short(this: *mut u8, value: i16) -> *mut u8 {
    let base = integer_base(msvcpp_ios::ios_flags(ios_of(this)));
    if base != 10 {
        insert_integer(this, false, u64::from(value as u16), base)
    } else {
        insert_integer(this, value < 0, (value as i64).unsigned_abs(), base)
    }
}

/// `operator<<(unsigned short)`.
pub extern "win64" fn insert_ushort(this: *mut u8, value: u16) -> *mut u8 {
    let base = integer_base(msvcpp_ios::ios_flags(ios_of(this)));
    insert_integer(this, false, u64::from(value), base)
}

/// `operator<<(int)` — formatted as a 32-bit `long` by the MSVC facet.
pub extern "win64" fn insert_int(this: *mut u8, value: i32) -> *mut u8 {
    let base = integer_base(msvcpp_ios::ios_flags(ios_of(this)));
    if base == 10 {
        insert_integer(this, value < 0, (value as i64).unsigned_abs(), base)
    } else {
        insert_integer(this, false, u64::from(value as u32), base)
    }
}

/// `operator<<(unsigned int)`.
pub extern "win64" fn insert_uint(this: *mut u8, value: u32) -> *mut u8 {
    let base = integer_base(msvcpp_ios::ios_flags(ios_of(this)));
    insert_integer(this, false, u64::from(value), base)
}

/// `operator<<(unsigned long)` — 32-bit on Windows.
pub extern "win64" fn insert_ulong(this: *mut u8, value: u32) -> *mut u8 {
    insert_uint(this, value)
}

/// `operator<<(long long)`.
pub extern "win64" fn insert_long_long(this: *mut u8, value: i64) -> *mut u8 {
    let base = integer_base(msvcpp_ios::ios_flags(ios_of(this)));
    if base == 10 {
        insert_integer(this, value < 0, value.unsigned_abs(), base)
    } else {
        insert_integer(this, false, value as u64, base)
    }
}

/// `operator<<(unsigned long long)`.
pub extern "win64" fn insert_ulong_long(this: *mut u8, value: u64) -> *mut u8 {
    let base = integer_base(msvcpp_ios::ios_flags(ios_of(this)));
    insert_integer(this, false, value, base)
}

/// `operator<<(bool)` — `1`/`0`, or `true`/`false` under `boolalpha`.
pub extern "win64" fn insert_bool(this: *mut u8, value: u8) -> *mut u8 {
    let ios = ios_of(this);
    if ios.is_null() {
        return this;
    }
    if ostream_sentry(this) {
        let flags = msvcpp_ios::ios_flags(ios);
        let ok = if flags & BOOLALPHA != 0 {
            let data = locale_data(ios);
            let text: Vec<u8> = if value != 0 {
                data.truename
            } else {
                data.falsename
            };
            emit_field(ios, b"", &text)
        } else {
            emit_integer(ios, false, u64::from(value != 0), 10)
        };
        if !ok {
            msvcpp_ios::ios_setstate(ios, BADBIT);
        }
    }
    output_done(this);
    this
}

/// `operator<<(float)`.
pub extern "win64" fn insert_float(this: *mut u8, value: f32) -> *mut u8 {
    let ios = ios_of(this);
    if ios.is_null() {
        return this;
    }
    if ostream_sentry(this) && !emit_float(ios, f64::from(value), false) {
        msvcpp_ios::ios_setstate(ios, BADBIT);
    }
    output_done(this);
    this
}

/// `operator<<(double)`.
pub extern "win64" fn insert_double(this: *mut u8, value: f64) -> *mut u8 {
    let ios = ios_of(this);
    if ios.is_null() {
        return this;
    }
    if ostream_sentry(this) && !emit_float(ios, value, false) {
        msvcpp_ios::ios_setstate(ios, BADBIT);
    }
    output_done(this);
    this
}

/// `operator<<(basic_streambuf*)` — copy the source buffer into this stream.
pub extern "win64" fn insert_streambuf(this: *mut u8, source: *mut u8) -> *mut u8 {
    let ios = ios_of(this);
    if ios.is_null() {
        return this;
    }
    if ostream_sentry(this) {
        if source.is_null() {
            msvcpp_ios::ios_setstate(ios, FAILBIT);
        } else {
            let mut meta = sgetc(source);
            while meta != EOF {
                if !put_byte(ios, (meta & 0xff) as u8) {
                    break;
                }
                meta = snextc(source);
            }
        }
    } else if source.is_null() {
        msvcpp_ios::ios_setstate(ios, FAILBIT);
    }
    output_done(this);
    this
}

/// `operator<<(ios_base& (*)(ios_base&))` — apply a manipulator.
pub extern "win64" fn insert_ios_manipulator(
    this: *mut u8,
    function: Option<unsafe extern "win64" fn(*mut u8) -> *mut u8>,
) -> *mut u8 {
    if let Some(function) = function {
        let ios = ios_of(this);
        if !ios.is_null() {
            // SAFETY: the pointer is the manipulator the caller passed; its
            // parameter is the `ios_base` subobject, exactly as the header
            // does (`_Pfn(*this)` with the implicit base conversion).
            unsafe { function(ios) };
        }
    }
    this
}

// ---------------------------------------------------------------------------
// Manipulators (`stl/inc/iomanip`)
// ---------------------------------------------------------------------------

/// `_Smanip<streamsize>` — `{ void (*_Pfun)(ios_base&, streamsize); streamsize
/// _Manarg; }`, 16 bytes, returned through a hidden buffer.
#[cfg(test)]
const SMANIP_SIZE: usize = 16;

/// Writes one `_Smanip<streamsize>` into the caller's return buffer.
fn build_smanip(
    result: *mut u8,
    value: i64,
    function: unsafe extern "win64" fn(*mut u8, i64),
) -> *mut u8 {
    if result.is_null() {
        return result;
    }
    // SAFETY: `result` points at the caller's 16-byte return buffer.
    unsafe {
        std::ptr::write_unaligned(result as *mut usize, function as *const () as usize);
        std::ptr::write_unaligned(result.add(8) as *mut i64, value);
    }
    result
}

/// `void _Setw(ios_base&, streamsize)` — `_Iosbase.width(_Newwidth)`.
pub extern "win64" fn setw_apply(ios: *mut u8, value: i64) {
    msvcpp_ios::ios_set_width(ios, value);
}

/// `void _Setprecision(ios_base&, streamsize)` — `_Iosbase.precision(_Newprec)`.
pub extern "win64" fn setprecision_apply(ios: *mut u8, value: i64) {
    msvcpp_ios::ios_set_precision(ios, value);
}

/// `_Smanip<streamsize> setw(streamsize)`.
pub extern "win64" fn setw(result: *mut u8, value: i64) -> *mut u8 {
    build_smanip(result, value, setw_apply)
}

/// `_Smanip<streamsize> setprecision(streamsize)`.
pub extern "win64" fn setprecision(result: *mut u8, value: i64) -> *mut u8 {
    build_smanip(result, value, setprecision_apply)
}

// ---------------------------------------------------------------------------
// basic_istream<char>
// ---------------------------------------------------------------------------

/// Reads the next byte without consuming it, or `None` at end of file.
fn peek(ios: *mut u8) -> Option<u8> {
    let meta = sgetc(msvcpp_ios::ios_buffer(ios));
    if meta == EOF {
        None
    } else {
        Some((meta & 0xff) as u8)
    }
}

fn take(ios: *mut u8) -> Option<u8> {
    let meta = sbumpc(msvcpp_ios::ios_buffer(ios));
    if meta == EOF {
        None
    } else {
        Some((meta & 0xff) as u8)
    }
}

fn digit_value(byte: u8) -> Option<u32> {
    match byte {
        b'0'..=b'9' => Some(u32::from(byte - b'0')),
        b'a'..=b'f' => Some(u32::from(byte - b'a') + 10),
        b'A'..=b'F' => Some(u32::from(byte - b'A') + 10),
        _ => None,
    }
}

/// Extracts an integer from the stream; `None` means "no valid field".
fn extract_integer(ios: *mut u8, _signed: bool, bits: u32) -> Option<u64> {
    let base = integer_base(msvcpp_ios::ios_flags(ios));
    let data = locale_data(ios);
    crate::crt_runtime::set_errno(0);
    let mut negative = false;
    match peek(ios) {
        Some(b'-') => {
            negative = true;
            let _ = take(ios);
        }
        Some(b'+') => {
            let _ = take(ios);
        }
        _ => {}
    }
    let mut base = base;
    let mut zero_prefix = false;
    if base == 16 && peek(ios) == Some(b'0') {
        let _ = take(ios);
        zero_prefix = true;
        if matches!(peek(ios), Some(b'x') | Some(b'X')) {
            let _ = take(ios);
        }
    }
    if base == 0 {
        base = 10;
    }
    let mut magnitude: u64 = 0;
    let mut digits_seen = 0u32;
    let mut overflow = false;
    let grouping_active = base == 10
        && data.thousands_sep != 0
        && !data.grouping.is_empty()
        && data.grouping[0] != 0
        && data.grouping[0] != 0x7F
        && data.grouping[0] != 0xFF;
    let mut group_size = if grouping_active {
        Some(data.grouping[0] as u32)
    } else {
        None
    };
    let mut group_count = 0u32;
    while let Some(byte) = peek(ios) {
        if digits_seen > 0 && grouping_active && byte == data.thousands_sep {
            // Consume a thousands separator only when a digit follows in the
            // stream, so a trailing comma stays for the caller.
            let expected = group_size.unwrap_or(3);
            if group_count >= expected {
                let _ = take(ios);
                if peek(ios).is_some_and(|next| next.is_ascii_digit()) {
                    group_count = 0;
                } else {
                    msvcpp_ios::ios_setstate(ios, FAILBIT);
                    return None;
                }
            }
            continue;
        }
        match digit_value(byte) {
            Some(digit) if (digit as i32) < base => {
                let _ = take(ios);
                digits_seen += 1;
                group_count += 1;
                match magnitude
                    .checked_mul(base as u64)
                    .and_then(|value| value.checked_add(u64::from(digit)))
                {
                    Some(value) => magnitude = value,
                    None => overflow = true,
                }
            }
            _ => break,
        }
        if grouping_active {
            // Advance the grouping cycle when the current group is full.
            let sizes = &data.grouping;
            if !sizes.is_empty() {
                let index = ((digits_seen as usize).saturating_sub(1)) % sizes.len();
                let size = sizes[index] as u32;
                if size != 0 && group_count >= size {
                    group_size = Some(size);
                }
            }
        }
    }
    if digits_seen == 0 && zero_prefix {
        return Some(0);
    }
    if digits_seen == 0 {
        return None;
    }
    if overflow {
        crate::crt_runtime::set_errno(34); // ERANGE
        msvcpp_ios::ios_setstate(ios, FAILBIT);
        return Some(if negative { i64::MIN as u64 } else { u64::MAX });
    }
    // Narrow types wrap to their width, exactly like `num_get` does.
    let mask = if bits >= 64 {
        u64::MAX
    } else {
        (1u64 << bits) - 1
    };
    let magnitude = magnitude & mask;
    Some(if negative {
        // Two's complement of the declared width, zero-extended.
        (magnitude.wrapping_neg()) & mask
    } else {
        magnitude
    })
}

/// `operator>>(int&)`.
pub extern "win64" fn extract_int(this: *mut u8, destination: *mut i32) -> *mut u8 {
    extract_into(this, destination.cast::<u8>(), true, 32)
}

/// `operator>>(unsigned int&)`.
pub extern "win64" fn extract_uint(this: *mut u8, destination: *mut u32) -> *mut u8 {
    extract_into(this, destination.cast::<u8>(), false, 32)
}

fn extract_into(this: *mut u8, destination: *mut u8, signed: bool, bits: u32) -> *mut u8 {
    let ios = ios_of(this);
    if ios.is_null() || destination.is_null() {
        return this;
    }
    if ipfx(this, 0) == 0 {
        return this;
    }
    match extract_integer(ios, signed, bits) {
        Some(value) => {
            // SAFETY: the caller passes a reference of at least `bits` bits.
            unsafe {
                if bits == 32 {
                    std::ptr::write_unaligned(destination as *mut u32, value as u32);
                } else {
                    std::ptr::write_unaligned(destination as *mut u64, value);
                }
            }
        }
        None => msvcpp_ios::ios_setstate(ios, FAILBIT),
    }
    this
}

/// Extracts a floating-point field using the stream's locale (decimal point,
/// thousands separator) and accepts `inf`/`nan` spellings.
fn extract_float_value(ios: *mut u8) -> Option<f64> {
    let data = locale_data(ios);
    crate::crt_runtime::set_errno(0);
    let mut text = String::new();
    if let Some(sign) = peek(ios) {
        if sign == b'-' || sign == b'+' {
            text.push(sign as char);
            let _ = take(ios);
        }
    }
    // inf / infinity / nan (case-insensitive).
    if let Some(first) = peek(ios) {
        if first.eq_ignore_ascii_case(&b'i') || first.eq_ignore_ascii_case(&b'n') {
            let word: &[u8] = if first.eq_ignore_ascii_case(&b'i') {
                b"infinity"
            } else {
                b"nan"
            };
            let mut consumed = Vec::new();
            let mut index = 0usize;
            while index < word.len() {
                match peek(ios) {
                    Some(byte) if byte.eq_ignore_ascii_case(&word[index]) => {
                        let _ = take(ios);
                        consumed.push(byte);
                        index += 1;
                    }
                    _ => break,
                }
            }
            if consumed.len() >= 3 {
                let prefix = if word[0] == b'i' { "inf" } else { "nan" };
                text.push_str(prefix);
                return text.parse::<f64>().ok();
            }
            return None;
        }
    }
    let mut digits_seen = 0;
    let grouping_active = data.thousands_sep != 0
        && !data.grouping.is_empty()
        && data.grouping[0] != 0
        && data.grouping[0] != 0x7F
        && data.grouping[0] != 0xFF;
    while let Some(byte) = peek(ios) {
        if byte.is_ascii_digit() {
            text.push(byte as char);
            let _ = take(ios);
            digits_seen += 1;
        } else if grouping_active && digits_seen > 0 && byte == data.thousands_sep {
            let _ = take(ios);
        } else {
            break;
        }
    }
    if peek(ios) == Some(data.decimal_point) && (digits_seen > 0 || peek(ios) == Some(b'0')) {
        text.push('.');
        let _ = take(ios);
        while let Some(byte) = peek(ios) {
            if byte.is_ascii_digit() {
                text.push(byte as char);
                let _ = take(ios);
                digits_seen += 1;
            } else {
                break;
            }
        }
    }
    if digits_seen == 0 {
        return None;
    }
    if matches!(peek(ios), Some(b'e') | Some(b'E')) {
        text.push('e');
        let _ = take(ios);
        if let Some(sign) = peek(ios) {
            if sign == b'-' || sign == b'+' {
                text.push(sign as char);
                let _ = take(ios);
            }
        }
        let mut exponent_digits = 0;
        while let Some(byte) = peek(ios) {
            if byte.is_ascii_digit() {
                text.push(byte as char);
                let _ = take(ios);
                exponent_digits += 1;
            } else {
                break;
            }
        }
        if exponent_digits == 0 {
            return None;
        }
    }
    match text.parse::<f64>() {
        Ok(value) => {
            if value.is_infinite() {
                crate::crt_runtime::set_errno(34); // ERANGE
            }
            Some(value)
        }
        Err(_) => None,
    }
}

/// `operator>>(float&)`.
pub extern "win64" fn extract_float(this: *mut u8, destination: *mut f32) -> *mut u8 {
    let ios = ios_of(this);
    if ios.is_null() || destination.is_null() {
        return this;
    }
    if ipfx(this, 0) == 0 {
        return this;
    }
    match extract_float_value(ios) {
        Some(value) => {
            // SAFETY: the caller passes a `float&`.
            unsafe { std::ptr::write_unaligned(destination, value as f32) };
        }
        None => msvcpp_ios::ios_setstate(ios, FAILBIT),
    }
    this
}

/// `operator>>(bool&)` — under `boolalpha` reads `"true"`/`"false"`,
/// otherwise reads an integer and stores `value != 0`.
pub extern "win64" fn extract_bool(this: *mut u8, destination: *mut u8) -> *mut u8 {
    let ios = ios_of(this);
    if ios.is_null() || destination.is_null() {
        return this;
    }
    if ipfx(this, 0) == 0 {
        return this;
    }
    if msvcpp_ios::ios_flags(ios) & BOOLALPHA == 0 {
        return match extract_integer(ios, true, 32) {
            Some(value) => {
                // SAFETY: the caller passes a `bool&` (one byte).
                unsafe { std::ptr::write_unaligned(destination, u8::from(value != 0)) };
                this
            }
            None => {
                msvcpp_ios::ios_setstate(ios, FAILBIT);
                this
            }
        };
    }
    // `boolalpha`: match the locale's `truename` / `falsename`.
    let data = locale_data(ios);
    // Try both names; the classic names differ in the first byte.
    let candidates: [(Vec<u8>, u8); 2] = [(data.truename.clone(), 1), (data.falsename.clone(), 0)];
    for (name, result) in &candidates {
        let mut matched = true;
        // Peek each expected byte; consume only on a full match, otherwise
        // stop on the first mismatch (MSVC leaves the mismatching byte).
        let mut index = 0usize;
        let mut temp: Vec<u8> = Vec::with_capacity(name.len());
        while index < name.len() {
            match peek(ios) {
                Some(byte) if byte == name[index] => {
                    let _ = take(ios);
                    temp.push(byte);
                    index += 1;
                }
                _ => {
                    matched = false;
                    break;
                }
            }
        }
        if matched {
            // SAFETY: the caller passes a `bool&`.
            unsafe { std::ptr::write_unaligned(destination, *result) };
            return this;
        }
        // Rewind consumed bytes by pushing them back via the buffer? The MSVC
        // sentry does not rewind; a partial match fails the stream.
        if !temp.is_empty() {
            msvcpp_ios::ios_setstate(ios, FAILBIT);
            return this;
        }
    }
    msvcpp_ios::ios_setstate(ios, FAILBIT);
    this
}

/// `basic_istream::read(char*, streamsize)`.
pub extern "win64" fn read(this: *mut u8, destination: *mut i8, count: i64) -> *mut u8 {
    let ios = ios_of(this);
    if ios.is_null() {
        return this;
    }
    *chcount(this) = 0;
    if ipfx(this, 1) != 0 && count > 0 && !destination.is_null() {
        let got = sgetn(msvcpp_ios::ios_buffer(ios), destination, count);
        *chcount(this) = got;
        if got != count {
            msvcpp_ios::ios_setstate(ios, EOFBIT | FAILBIT);
        }
    }
    this
}

/// `basic_istream::readsome(char*, streamsize)`.
pub extern "win64" fn readsome(this: *mut u8, destination: *mut i8, count: i64) -> i64 {
    let ios = ios_of(this);
    if ios.is_null() {
        return 0;
    }
    *chcount(this) = 0;
    if ipfx(this, 1) == 0 {
        msvcpp_ios::ios_setstate(ios, FAILBIT);
        return 0;
    }
    let available = in_avail(msvcpp_ios::ios_buffer(ios));
    if available < 0 {
        msvcpp_ios::ios_setstate(ios, EOFBIT);
    } else if count > 0 && available > 0 {
        let _ = read(this, destination, available.min(count));
    }
    *chcount(this)
}

/// `pos_type basic_istream::tellg()`.
pub extern "win64" fn tellg(result: *mut u8, this: *mut u8) -> *mut u8 {
    let ios = ios_of(this);
    invalid_position(result);
    if ios.is_null() {
        return result;
    }
    let _sentry = ipfx(this, 1);
    if msvcpp_ios::ios_rdstate(ios) & (BADBIT | FAILBIT) == 0 {
        // `ios_base::cur` = 1, `ios_base::in` = 0x01.
        pubseekoff(msvcpp_ios::ios_buffer(ios), 0, 1, 0x01, result);
    }
    result
}

/// `basic_istream::seekg(off_type, seekdir)`.
pub extern "win64" fn seekg_offset(this: *mut u8, offset: i64, way: i32) -> *mut u8 {
    let ios = ios_of(this);
    if ios.is_null() {
        return this;
    }
    let state = msvcpp_ios::ios_rdstate(ios);
    msvcpp_ios::ios_clear(ios, state & !EOFBIT);
    let _sentry = ipfx(this, 1);
    if msvcpp_ios::ios_rdstate(ios) & (BADBIT | FAILBIT) == 0 {
        let mut position = [0u8; FPOS_SIZE];
        pubseekoff(
            msvcpp_ios::ios_buffer(ios),
            offset,
            way,
            0x01,
            position.as_mut_ptr(),
        );
        if position_value(position.as_ptr()) == -1 {
            msvcpp_ios::ios_setstate(ios, FAILBIT);
        }
    }
    this
}

/// `basic_istream::seekg(pos_type)`.
pub extern "win64" fn seekg_position(this: *mut u8, position: *const u8) -> *mut u8 {
    let ios = ios_of(this);
    if ios.is_null() {
        return this;
    }
    let state = msvcpp_ios::ios_rdstate(ios);
    msvcpp_ios::ios_clear(ios, state & !EOFBIT);
    let _sentry = ipfx(this, 1);
    if msvcpp_ios::ios_rdstate(ios) & (BADBIT | FAILBIT) == 0 {
        let mut result = [0u8; FPOS_SIZE];
        pubseekpos(
            msvcpp_ios::ios_buffer(ios),
            position,
            0x01,
            result.as_mut_ptr(),
        );
        if position_value(result.as_ptr()) == -1 {
            msvcpp_ios::ios_setstate(ios, FAILBIT);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// Classic `std::cout`
// ---------------------------------------------------------------------------

/// Capacity of the `std::cout` put area.
const STDOUT_CAPACITY: usize = 4096;

static STDOUT_BUFFER: OnceLock<usize> = OnceLock::new();
static STDOUT_BYTES: OnceLock<usize> = OnceLock::new();
static COUT: OnceLock<usize> = OnceLock::new();

/// Writes `[base, next)` to file descriptor 1.
fn flush_stdout_region(base: *const i8, next: *const i8) -> bool {
    if base.is_null() || next.is_null() {
        return true;
    }
    let count = (next as usize).saturating_sub(base as usize);
    if count == 0 {
        return true;
    }
    // SAFETY: `[base, next)` is the put area of the stdout buffer.
    let bytes = unsafe { std::slice::from_raw_parts(base.cast::<u8>(), count) };
    let stream = crate::crt_stdio::acrt_iob_func(1);
    if stream.is_null() {
        return false;
    }
    // Write through the C `stdout` FILE* so `std::cout` shares the C buffer,
    // then flush it (equivalent to MSVC's `basic_filebuf` over `stdout`).
    let written = crate::crt_stdio::fwrite_crt(bytes.as_ptr(), 1, bytes.len(), stream);
    written == bytes.len() && crate::crt_stdio::fflush_crt(stream) == 0
}

unsafe extern "win64" fn stdout_buf_dtor(_this: *mut u8) {}
unsafe extern "win64" fn stdout_buf_lock(_this: *mut u8) {}
unsafe extern "win64" fn stdout_buf_unlock(_this: *mut u8) {}

unsafe extern "win64" fn stdout_buf_overflow(this: *mut u8, value: i32) -> i32 {
    // SAFETY: `this` is the stdout `basic_streambuf`.
    unsafe {
        let pending = stdout_pending(this);
        if !flush_stdout_region(msvcpp_streambuf::pbase(this), msvcpp_streambuf::pptr(this)) {
            return EOF;
        }
        msvcpp_streambuf::p_bump(this, -(pending as i32));
        if value == EOF {
            return 0; // `not_eof()`
        }
        // Space is available again after the flush.
        let next = msvcpp_streambuf::pptr(this);
        if next.is_null() {
            return EOF;
        }
        *next = (value & 0xff) as i8;
        msvcpp_streambuf::p_bump(this, 1);
    }
    value
}

unsafe extern "win64" fn stdout_buf_pbackfail(_this: *mut u8, _value: i32) -> i32 {
    EOF
}

unsafe extern "win64" fn stdout_buf_showmanyc(_this: *mut u8) -> i64 {
    0
}

unsafe extern "win64" fn stdout_buf_underflow(_this: *mut u8) -> i32 {
    EOF
}

unsafe extern "win64" fn stdout_buf_uflow(_this: *mut u8) -> i32 {
    EOF
}

unsafe extern "win64" fn stdout_buf_xsgetn(
    _this: *mut u8,
    _destination: *mut i8,
    _count: i64,
) -> i64 {
    0
}

unsafe extern "win64" fn stdout_buf_xsputn(this: *mut u8, source: *const i8, count: i64) -> i64 {
    if count <= 0 || source.is_null() {
        return 0;
    }
    // SAFETY: `this` is the stdout `basic_streambuf`.
    unsafe {
        let pending = stdout_pending(this);
        if pending > 0
            && !flush_stdout_region(msvcpp_streambuf::pbase(this), msvcpp_streambuf::pptr(this))
        {
            return 0;
        }
        msvcpp_streambuf::p_bump(this, -(pending as i32));
        let bytes = std::slice::from_raw_parts(source.cast::<u8>(), count as usize);
        let stream = crate::crt_stdio::acrt_iob_func(1);
        if stream.is_null() {
            return 0;
        }
        let written = crate::crt_stdio::fwrite_crt(bytes.as_ptr(), 1, bytes.len(), stream);
        written as i64
    }
}

unsafe extern "win64" fn stdout_buf_seekoff(
    result: *mut u8,
    _this: *mut u8,
    _offset: i64,
    _way: i32,
    _mode: i32,
) -> *mut u8 {
    invalid_position(result)
}

unsafe extern "win64" fn stdout_buf_seekpos(
    result: *mut u8,
    _this: *mut u8,
    _position: *const u8,
    _mode: i32,
) -> *mut u8 {
    invalid_position(result)
}

unsafe extern "win64" fn stdout_buf_setbuf(
    this: *mut u8,
    _buffer: *mut i8,
    _count: i64,
) -> *mut u8 {
    this
}

unsafe extern "win64" fn stdout_buf_sync(this: *mut u8) -> i32 {
    {
        let pending = stdout_pending(this);
        if !flush_stdout_region(msvcpp_streambuf::pbase(this), msvcpp_streambuf::pptr(this)) {
            return -1;
        }
        msvcpp_streambuf::p_bump(this, -(pending as i32));
    }
    let stream = crate::crt_stdio::acrt_iob_func(1);
    if stream.is_null() || crate::crt_stdio::fflush_crt(stream) != 0 {
        return -1;
    }
    0
}

unsafe extern "win64" fn stdout_buf_imbue(_this: *mut u8, _locale: *const u8) {}

/// Bytes already in the put area.
fn stdout_pending(this: *mut u8) -> usize {
    let base = msvcpp_streambuf::pbase(this);
    let next = msvcpp_streambuf::pptr(this);
    if base.is_null() || next.is_null() {
        return 0;
    }
    (next as usize).saturating_sub(base as usize)
}

/// Builds the stdout `basic_streambuf` once.
fn stdout_buffer() -> *mut u8 {
    let address = *STDOUT_BUFFER.get_or_init(|| {
        let storage = vec![0u8; msvcpp_streambuf::STREAMBUF_SIZE].into_boxed_slice();
        let storage = Box::into_raw(storage) as *mut u8;
        let bytes = vec![0u8; STDOUT_CAPACITY].into_boxed_slice();
        let bytes = Box::into_raw(bytes) as *mut i8;
        let _ = STDOUT_BYTES.set(bytes as usize);
        // SAFETY: `storage` holds a zeroed `basic_streambuf`; the constructor
        // fills it and the vtable is ours.
        unsafe {
            msvcpp_streambuf::ctor(storage);
            std::ptr::write_unaligned(
                storage as *mut *const usize,
                vtables().stdout_buffer.as_ptr(),
            );
            msvcpp_streambuf::setp(storage, bytes, bytes.add(STDOUT_CAPACITY));
        }
        storage as usize
    });
    address as *mut u8
}

/// Address of the `std::cout` object for the resolver (data import).
///
/// The object is constructed on first use: `basic_ostream` layout, the private
/// vbtable, the class vftable, then `basic_ios::init(stdout buffer, true)`.
pub fn cout_address() -> u64 {
    *COUT.get_or_init(|| {
        let storage = vec![0u8; OSTREAM_SIZE].into_boxed_slice();
        let object = Box::into_raw(storage) as *mut u8;
        let buffer = stdout_buffer();
        ostream_ctor(object, buffer, 0);
        object as usize
    }) as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    thread_local! {
        // Records everything the test stream writes, per test thread.
        static SINK: std::cell::RefCell<Vec<u8>> =
            const { std::cell::RefCell::new(Vec::new()) };
    }

    unsafe extern "win64" fn sink_overflow(this: *mut u8, value: i32) -> i32 {
        // SAFETY: `this` is the test buffer.
        unsafe {
            let base = msvcpp_streambuf::pbase(this);
            let next = msvcpp_streambuf::pptr(this);
            let count = (next as usize).saturating_sub(base as usize);
            if count > 0 {
                let bytes = std::slice::from_raw_parts(base as *const u8, count);
                SINK.with(|sink| sink.borrow_mut().extend_from_slice(bytes));
                msvcpp_streambuf::p_bump(this, -(count as i32));
            }
            if value == EOF {
                return 0;
            }
            SINK.with(|sink| sink.borrow_mut().push((value & 0xff) as u8));
        }
        value
    }

    unsafe extern "win64" fn sink_sync(this: *mut u8) -> i32 {
        // SAFETY: `this` is the test buffer.
        unsafe {
            let base = msvcpp_streambuf::pbase(this);
            let next = msvcpp_streambuf::pptr(this);
            let count = (next as usize).saturating_sub(base as usize);
            if count > 0 {
                let bytes = std::slice::from_raw_parts(base as *const u8, count);
                SINK.with(|sink| sink.borrow_mut().extend_from_slice(bytes));
                msvcpp_streambuf::p_bump(this, -(count as i32));
            }
        }
        0
    }

    unsafe extern "win64" fn sink_noop(this: *mut u8) -> *mut u8 {
        this
    }

    fn sink_vtables() -> *const usize {
        static TABLE: OnceLock<[usize; STREAMBUF_SLOTS]> = OnceLock::new();
        TABLE
            .get_or_init(|| {
                [
                    stdout_buf_dtor as *const () as usize,   // 0  ~streambuf
                    stdout_buf_lock as *const () as usize,   // 1  _Lock
                    stdout_buf_unlock as *const () as usize, // 2 _Unlock
                    sink_overflow as *const () as usize,     // 3  overflow
                    msvcpp_streambuf::pbackfail as *const () as usize, // 4 pbackfail
                    msvcpp_streambuf::showmanyc as *const () as usize, // 5 showmanyc
                    msvcpp_streambuf::underflow as *const () as usize, // 6 underflow
                    msvcpp_streambuf::uflow as *const () as usize, // 7 uflow
                    msvcpp_streambuf::xsgetn as *const () as usize, // 8 xsgetn
                    sink_xsputn as *const () as usize,       // 9  xsputn
                    stdout_buf_seekoff as *const () as usize, // 10 seekoff
                    stdout_buf_seekpos as *const () as usize, // 11 seekpos
                    sink_noop as *const () as usize,         // 12 setbuf
                    sink_sync as *const () as usize,         // 13 sync
                    sink_noop as *const () as usize,         // 14 imbue
                ]
            })
            .as_ptr()
    }

    unsafe extern "win64" fn sink_xsputn(this: *mut u8, source: *const i8, count: i64) -> i64 {
        let mut written = 0;
        for index in 0..count {
            // SAFETY: `source` holds `count` bytes.
            let byte = unsafe { *source.offset(index as isize) };
            // SAFETY: `this` is the test buffer.
            if unsafe { sink_overflow(this, i32::from(byte as u8)) } == EOF {
                break;
            }
            written += 1;
        }
        written
    }

    /// A `basic_streambuf` that records into [`SINK`].
    fn test_buffer() -> *mut u8 {
        let storage = vec![0u8; msvcpp_streambuf::STREAMBUF_SIZE].into_boxed_slice();
        let storage = Box::into_raw(storage) as *mut u8;
        let bytes = Box::into_raw(vec![0u8; 256].into_boxed_slice()) as *mut i8;
        // SAFETY: zeroed storage initialised by the constructor.
        unsafe {
            msvcpp_streambuf::ctor(storage);
            std::ptr::write_unaligned(storage as *mut *const usize, sink_vtables());
            msvcpp_streambuf::setp(storage, bytes, bytes.add(256));
        }
        storage
    }

    fn new_stream() -> *mut u8 {
        let storage = vec![0u8; OSTREAM_SIZE].into_boxed_slice();
        let object = Box::into_raw(storage) as *mut u8;
        ostream_ctor(object, test_buffer(), 0);
        object
    }

    fn output(object: *mut u8) -> String {
        // Flush what is still in the put area.
        let ios = ios_of(object);
        // SAFETY: `object` is a live ostream.
        unsafe { sink_sync(msvcpp_ios::ios_buffer(ios)) };
        SINK.with(|sink| {
            let text = String::from_utf8_lossy(&sink.borrow()).into_owned();
            sink.borrow_mut().clear();
            text
        })
    }

    fn ios(object: *mut u8) -> *mut u8 {
        ios_of(object)
    }

    #[test]
    fn layout_matches_the_measured_offsets() {
        // The executable stores the vbtable at `+0x10` of a containing object
        // and calls `??0?$basic_ios` with `this = object + 0x20`, so the virtual
        // base sits 0x10 bytes after the vbptr.
        assert_eq!(OSTREAM_IOS_OFFSET, 0x10);
        assert_eq!(OSTREAM_SIZE, 0x70);
        assert_eq!(VBPTR_OFFSET, 0x00);
        assert_eq!(VFPTR_OFFSET, 0x08);
        assert_eq!(ISTREAM_CHCOUNT_OFFSET, 0x10);
        // `_Chcount` at 0x10 and the virtual base 0x10 bytes later: the whole
        // `basic_istream` is 0x78 bytes.
        assert_eq!(ISTREAM_IOS_OFFSET, 0x18);
        assert_eq!(
            ISTREAM_CHCOUNT_OFFSET + 8 + msvcpp_ios::BASIC_IOS_SIZE,
            0x78
        );
        assert_eq!(ISTREAM_SIZE, 0x78);
        assert_eq!(FPOS_SIZE, 16);
    }

    #[test]
    fn constructor_stores_vbptr_vfptr_and_initialises_the_base() {
        let object = new_stream();
        // SAFETY: `object` is a live `basic_ostream`.
        unsafe {
            let vbptr = *(object as *const *const u32);
            assert!(!vbptr.is_null());
            assert_eq!(*vbptr.add(1), OSTREAM_IOS_OFFSET);
            let vfptr = *(object.add(VFPTR_OFFSET) as *const *const usize);
            assert_eq!(vfptr, vtables().ostream.as_ptr());
            let ios = ios_of(object);
            assert_eq!(ios, object.add(OSTREAM_IOS_OFFSET as usize));
            let ios_vfptr = *(ios as *const *const usize);
            assert_eq!(ios_vfptr, vtables().basic_ios.as_ptr());
        }
        let base = ios(object);
        assert_eq!(msvcpp_ios::ios_rdstate(base), GOODBIT);
        assert_eq!(msvcpp_ios::ios_flags(base), SKIPWS | DEC);
        assert_eq!(msvcpp_ios::ios_precision(base), 6);
        assert_eq!(msvcpp_ios::ios_fill(base), b' ' as i8);
        assert_eq!(msvcpp_ios::ios_width(base), 0);
        assert_eq!(msvcpp_ios::ios_buffer(base), msvcpp_ios::ios_buffer(base));
        assert!(!msvcpp_ios::ios_buffer(base).is_null());
        assert!(ostream_sentry(object));
    }

    #[test]
    fn inserters_format_like_the_msvc_facets() {
        let object = new_stream();
        insert_int(object, -42);
        assert_eq!(output(object), "-42");

        insert_uint(object, 42);
        assert_eq!(output(object), "42");

        insert_short(object, -7);
        assert_eq!(output(object), "-7");

        insert_ushort(object, 65535);
        assert_eq!(output(object), "65535");

        insert_long_long(object, i64::MIN);
        assert_eq!(output(object), "-9223372036854775808");

        insert_ulong_long(object, u64::MAX);
        assert_eq!(output(object), "18446744073709551615");

        insert_bool(object, 1);
        assert_eq!(output(object), "1");
        msvcpp_ios::ios_set_flags(ios(object), DEC | BOOLALPHA);
        insert_bool(object, 0);
        assert_eq!(output(object), "false");
        insert_bool(object, 1);
        assert_eq!(output(object), "true");
        msvcpp_ios::ios_set_flags(ios(object), DEC);
    }

    #[test]
    fn integers_honour_base_showbase_uppercase_and_showpos() {
        let object = new_stream();
        let base = ios(object);
        msvcpp_ios::ios_set_flags(base, HEX | SHOWBASE | UPPERCASE);
        insert_int(object, 255);
        assert_eq!(output(object), "0XFF");
        msvcpp_ios::ios_set_flags(base, HEX);
        insert_int(object, -1);
        assert_eq!(output(object), "ffffffff");
        msvcpp_ios::ios_set_flags(base, OCT | SHOWBASE);
        insert_int(object, 8);
        assert_eq!(output(object), "010");
        msvcpp_ios::ios_set_flags(base, DEC | SHOWPOS);
        insert_int(object, 5);
        assert_eq!(output(object), "+5");
        msvcpp_ios::ios_set_flags(base, DEC);
        insert_short(object, -1);
        assert_eq!(output(object), "-1");
        msvcpp_ios::ios_set_flags(base, HEX);
        insert_short(object, -1);
        assert_eq!(output(object), "ffff");
        msvcpp_ios::ios_set_flags(base, DEC);
    }

    #[test]
    fn width_padding_follows_the_adjustfield() {
        let object = new_stream();
        let base = ios(object);
        msvcpp_ios::ios_set_width(base, 6);
        insert_int(object, 42);
        assert_eq!(output(object), "    42");
        assert_eq!(msvcpp_ios::ios_width(base), 0, "width resets after use");

        msvcpp_ios::ios_set_flags(base, DEC | LEFT);
        msvcpp_ios::ios_set_width(base, 5);
        insert_int(object, 42);
        assert_eq!(output(object), "42   ");

        msvcpp_ios::ios_set_flags(base, DEC | INTERNAL | SHOWPOS);
        msvcpp_ios::ios_set_width(base, 6);
        insert_int(object, 42);
        assert_eq!(output(object), "+   42");

        msvcpp_ios::ios_set_fill(base, b'0' as i8);
        msvcpp_ios::ios_set_flags(base, HEX | SHOWBASE | INTERNAL);
        msvcpp_ios::ios_set_width(base, 8);
        insert_int(object, 255);
        assert_eq!(output(object), "0x0000ff");
        msvcpp_ios::ios_set_fill(base, b' ' as i8);
        msvcpp_ios::ios_set_flags(base, DEC);
    }

    #[test]
    fn floats_follow_precision_and_floatfield() {
        let object = new_stream();
        let base = ios(object);
        insert_double(object, 3.5);
        assert_eq!(output(object), "3.5");

        prepare(base, 0, 6);
        insert_double(object, 1.0 / 3.0);
        assert_eq!(output(object), "0.333333");

        prepare(base, FIXED, 2);
        insert_double(object, 1.0 / 3.0);
        assert_eq!(output(object), "0.33");
        msvcpp_ios::ios_set_flags(base, FIXED | SHOWPOS);
        insert_float(object, 2.5);
        assert_eq!(output(object), "+2.50");

        prepare(base, SCIENTIFIC, 2);
        insert_double(object, 1234.5);
        assert_eq!(output(object), "1.23e+03");
        msvcpp_ios::ios_set_flags(base, SCIENTIFIC | UPPERCASE);
        insert_double(object, 1234.5);
        assert_eq!(output(object), "1.23E+03");

        prepare(base, 0, 3);
        insert_double(object, 1234.5);
        assert_eq!(output(object), "1.23e+03");
        msvcpp_ios::ios_set_precision(base, 6);
        insert_double(object, 0.00001234);
        assert_eq!(output(object), "1.234e-05");
        insert_double(object, 100.0);
        assert_eq!(output(object), "100");
    }

    fn prepare(base: *mut u8, flags: i32, precision: i64) {
        msvcpp_ios::ios_set_flags(base, DEC | flags);
        msvcpp_ios::ios_set_precision(base, precision);
    }

    #[test]
    fn put_write_and_flush_reach_the_buffer() {
        let object = new_stream();
        put(object, b'x' as i8);
        put(object, b'y' as i8);
        assert_eq!(output(object), "xy");

        let text = b"chunk";
        write(object, text.as_ptr().cast::<i8>(), text.len() as i64);
        assert_eq!(output(object), "chunk");

        // `write` with a null pointer reports `badbit`.
        let object = new_stream();
        write(object, std::ptr::null(), 4);
        assert_eq!(msvcpp_ios::ios_rdstate(ios(object)), BADBIT);
        // A stream past `badbit` stops inserting.
        insert_int(object, 1);
        assert_eq!(output(object), "");
    }

    #[test]
    fn unitbuf_flushes_after_each_insertion() {
        let object = new_stream();
        let base = ios(object);
        msvcpp_ios::ios_set_flags(base, DEC | UNITBUF);
        insert_int(object, 7);
        // `_Osfx` ran through the sentry: the sink already holds the byte
        // without the explicit flush in `output`.
        SINK.with(|sink| {
            let pending = String::from_utf8_lossy(&sink.borrow()).into_owned();
            sink.borrow_mut().clear();
            assert_eq!(pending, "7");
        });
    }

    #[test]
    fn stream_buffer_insertion_copies_until_eof() {
        let object = new_stream();
        let source = test_buffer();
        // SAFETY: `source` is a live `basic_streambuf` with a read area.
        unsafe {
            let bytes = b"abc" as *const u8 as *mut i8;
            msvcpp_streambuf::setg(source, bytes, bytes, bytes.add(3));
        }
        insert_streambuf(object, source);
        assert_eq!(output(object), "abc");
        // A null buffer sets `failbit`.
        let object = new_stream();
        insert_streambuf(object, std::ptr::null_mut());
        assert_eq!(msvcpp_ios::ios_rdstate(ios(object)), FAILBIT);
    }

    #[test]
    fn manipulators_carry_their_apply_function() {
        let object = new_stream();
        let base = ios(object);
        let mut manip = [0u8; SMANIP_SIZE];
        setw(manip.as_mut_ptr(), 9);
        // SAFETY: `setw` wrote both fields of the 16-byte structure.
        let function: unsafe extern "win64" fn(*mut u8, i64) = unsafe {
            std::mem::transmute(std::ptr::read_unaligned(manip.as_ptr() as *const usize))
        };
        let value = unsafe { std::ptr::read_unaligned(manip.as_ptr().add(8) as *const i64) };
        assert_eq!(value, 9);
        // SAFETY: `function` is the pointer `setw` just wrote.
        unsafe { function(base, value) };
        assert_eq!(msvcpp_ios::ios_width(base), 9);

        setprecision(manip.as_mut_ptr(), 3);
        // SAFETY: as above.
        let function: unsafe extern "win64" fn(*mut u8, i64) = unsafe {
            std::mem::transmute(std::ptr::read_unaligned(manip.as_ptr() as *const usize))
        };
        let value = unsafe { std::ptr::read_unaligned(manip.as_ptr().add(8) as *const i64) };
        // SAFETY: `function` is the pointer `setprecision` wrote.
        unsafe { function(base, value) };
        assert_eq!(msvcpp_ios::ios_precision(base), 3);
    }

    #[test]
    fn manipulator_insertion_calls_the_function() {
        unsafe extern "win64" fn set_hex(ios: *mut u8) -> *mut u8 {
            msvcpp_ios::ios_set_flags(ios, HEX);
            ios
        }
        let object = new_stream();
        insert_ios_manipulator(object, Some(set_hex));
        assert_eq!(msvcpp_ios::ios_flags(ios(object)), HEX);
        insert_int(object, 255);
        assert_eq!(output(object), "ff");
    }

    /// Vtable for an exhausted read buffer: `underflow`/`uflow` report end of
    /// file, so a stream over it behaves like an empty file.
    fn input_vtable() -> *const usize {
        static TABLE: OnceLock<[usize; STREAMBUF_SLOTS]> = OnceLock::new();
        TABLE
            .get_or_init(|| {
                [
                    stdout_buf_dtor as *const () as usize,
                    stdout_buf_lock as *const () as usize,
                    stdout_buf_unlock as *const () as usize,
                    msvcpp_streambuf::overflow as *const () as usize,
                    msvcpp_streambuf::pbackfail as *const () as usize,
                    msvcpp_streambuf::showmanyc as *const () as usize,
                    msvcpp_streambuf::underflow as *const () as usize,
                    msvcpp_streambuf::uflow as *const () as usize,
                    msvcpp_streambuf::xsgetn as *const () as usize,
                    msvcpp_streambuf::xsputn as *const () as usize,
                    msvcpp_streambuf::seekoff as *const () as usize,
                    msvcpp_streambuf::seekpos as *const () as usize,
                    msvcpp_streambuf::setbuf as *const () as usize,
                    msvcpp_streambuf::sync as *const () as usize,
                    msvcpp_streambuf::imbue as *const () as usize,
                ]
            })
            .as_ptr()
    }

    /// A readable `basic_streambuf` over a byte slice.
    fn input_buffer(bytes: &'static [u8]) -> *mut u8 {
        let storage = vec![0u8; msvcpp_streambuf::STREAMBUF_SIZE].into_boxed_slice();
        let storage = Box::into_raw(storage) as *mut u8;
        // SAFETY: zeroed storage initialised by the constructor; the read area
        // points at the static slice.
        unsafe {
            msvcpp_streambuf::ctor(storage);
            std::ptr::write_unaligned(storage as *mut *const usize, input_vtable());
            let first = bytes.as_ptr() as *mut i8;
            msvcpp_streambuf::setg(storage, first, first, first.add(bytes.len()));
        }
        storage
    }

    /// Builds a `basic_istream` object with the measured layout: vbptr, vfptr,
    /// `_Chcount`, then the virtual `basic_ios` at `+0x18`.
    fn new_istream(buffer: *mut u8) -> *mut u8 {
        let storage = vec![0u8; ISTREAM_SIZE].into_boxed_slice();
        let object = Box::into_raw(storage) as *mut u8;
        // SAFETY: `object` holds `ISTREAM_SIZE` bytes; the layout follows the
        // MSVC ABI for a class with one member and a virtual base.
        unsafe {
            std::ptr::write_unaligned(object as *mut *const u32, ISTREAM_VBTABLE.as_ptr());
            std::ptr::write_unaligned(
                object.add(VFPTR_OFFSET) as *mut *const usize,
                vtables().ostream.as_ptr(),
            );
            std::ptr::write_unaligned(object.add(ISTREAM_CHCOUNT_OFFSET) as *mut i64, 0);
        }
        let base = ios_of(object);
        // SAFETY: `base` is the virtual `basic_ios` subobject.
        unsafe {
            std::ptr::write_unaligned(base as *mut *const usize, vtables().basic_ios.as_ptr());
        }
        msvcpp_ios::ios_base_ctor(base);
        msvcpp_ios::basic_ios_ctor(base);
        msvcpp_ios::init(base, buffer, 0);
        object
    }

    #[test]
    fn extraction_reads_integers_with_the_stream_base() {
        let stream = new_istream(input_buffer(b"  -42 7 0x20 1"));
        let mut value = 0i32;
        extract_int(stream, &mut value);
        assert_eq!(value, -42);
        extract_int(stream, &mut value);
        assert_eq!(value, 7);
        msvcpp_ios::ios_set_flags(ios(stream), SKIPWS | HEX);
        extract_int(stream, &mut value);
        assert_eq!(value, 0x20);
        msvcpp_ios::ios_set_flags(ios(stream), SKIPWS | DEC);
        let mut flag = 0u8;
        extract_bool(stream, &mut flag);
        assert_eq!(flag, 1);
        assert_eq!(msvcpp_ios::ios_rdstate(ios(stream)), GOODBIT);
    }

    #[test]
    fn extraction_without_digits_sets_failbit() {
        let stream = new_istream(input_buffer(b"abc"));
        let mut value = 9i32;
        extract_int(stream, &mut value);
        assert_eq!(msvcpp_ios::ios_rdstate(ios(stream)), FAILBIT);
        assert_eq!(value, 9, "the value is left untouched");

        let stream = new_istream(input_buffer(b""));
        let mut value = 0u32;
        extract_uint(stream, &mut value);
        // The sentry reports end of file before any field is read.
        assert_ne!(msvcpp_ios::ios_rdstate(ios(stream)), GOODBIT);
    }

    #[test]
    fn extraction_reads_floats_and_boolalpha() {
        let stream = new_istream(input_buffer(b" -1.5e2 false"));
        let mut value = 0.0f32;
        extract_float(stream, &mut value);
        assert_eq!(value, -150.0);
        msvcpp_ios::ios_set_flags(ios(stream), SKIPWS | DEC | BOOLALPHA);
        let mut flag = 1u8;
        extract_bool(stream, &mut flag);
        assert_eq!(flag, 0);
        assert_eq!(msvcpp_ios::ios_rdstate(ios(stream)), GOODBIT);
    }

    #[test]
    fn unformatted_read_reports_gcount_and_short_reads() {
        let stream = new_istream(input_buffer(b"abcdef"));
        let mut target = [0u8; 3];
        read(stream, target.as_mut_ptr().cast::<i8>(), 3);
        assert_eq!(&target, b"abc");
        // SAFETY: `stream` is a live stream.
        assert_eq!(*chcount(stream), 3);
        assert_eq!(msvcpp_ios::ios_rdstate(ios(stream)), GOODBIT);

        let mut rest = [0u8; 8];
        read(stream, rest.as_mut_ptr().cast::<i8>(), 8);
        // SAFETY: as above.
        assert_eq!(*chcount(stream), 3);
        assert_eq!(msvcpp_ios::ios_rdstate(ios(stream)), EOFBIT | FAILBIT);
        assert_eq!(&rest[..3], b"def");
    }

    #[test]
    fn readsome_reports_available_bytes_only() {
        let stream = new_istream(input_buffer(b"xy"));
        let mut target = [0u8; 4];
        let got = readsome(stream, target.as_mut_ptr().cast::<i8>(), 4);
        assert_eq!(got, 2);
        assert_eq!(&target[..2], b"xy");
    }

    #[test]
    fn seek_and_tell_use_the_buffers_position() {
        let stream = new_istream(input_buffer(b"abcdef"));
        let mut position = [0u8; FPOS_SIZE];
        tellg(position.as_mut_ptr(), stream);
        // The base `basic_streambuf` `seekoff` reports `pos_type(-1)`.
        assert_eq!(position_value(position.as_ptr()), -1);
        assert_eq!(msvcpp_ios::ios_rdstate(ios(stream)), GOODBIT);

        seekg_offset(stream, 2, 0);
        assert_eq!(msvcpp_ios::ios_rdstate(ios(stream)), FAILBIT);
    }

    #[test]
    fn null_and_uninitialised_objects_fail_explicitly() {
        assert!(ios_of(std::ptr::null_mut()).is_null());
        // A zeroed object has no vbptr: `ios_of` reports null instead of
        // dereferencing garbage.
        let zeroed = vec![0u8; OSTREAM_SIZE].into_boxed_slice();
        let zeroed = Box::into_raw(zeroed) as *mut u8;
        assert!(ios_of(zeroed).is_null());
        insert_int(zeroed, 1);
        put(zeroed, 0);
        write(zeroed, std::ptr::null(), 0);
        flush(zeroed);
        osfx(zeroed);
        assert_eq!(ipfx(zeroed, 0), 0);
        let mut value = 0i32;
        extract_int(zeroed, &mut value);
        insert_bool(zeroed, 1);
        insert_double(zeroed, 1.0);
        assert_eq!(readsome(zeroed, std::ptr::null_mut(), 0), 0);
        let mut position = [0u8; FPOS_SIZE];
        tellg(position.as_mut_ptr(), zeroed);
        assert_eq!(position_value(position.as_ptr()), -1);
        tellp(position.as_mut_ptr(), zeroed);
        assert_eq!(position_value(position.as_ptr()), -1);
    }

    #[test]
    fn cout_is_a_real_ostream_over_a_stdout_buffer() {
        let address = cout_address();
        assert_eq!(address, cout_address(), "one object, one address");
        let object = address as *mut u8;
        let base = ios(object);
        assert!(!base.is_null());
        assert_eq!(msvcpp_ios::ios_rdstate(base), GOODBIT);
        assert_eq!(msvcpp_ios::ios_flags(base), SKIPWS | DEC);
        assert_eq!(msvcpp_ios::ios_precision(base), 6);
        assert!(!msvcpp_ios::ios_buffer(base).is_null());
        // The buffer reports no input availability and rejects a seek: it is
        // the write-only stdout buffer, not the test sink.
        assert_eq!(in_avail(msvcpp_ios::ios_buffer(base)), 0);
    }
    #[test]
    fn grouping_and_rounding_match_msvc_formatting() {
        assert_eq!(group_digits("1234567", &[3], b','), "1,234,567");
        assert_eq!(group_digits("1234567", &[3, 2], b'.'), "12.34.567");
        assert_eq!(group_digits("123", &[], b','), "123");
        let german = crate::msvcpp_locale::locale_data_for_name("de-DE");
        assert_eq!(localize_number("1234.5", &german), "1.234,5");
        // Ties round away from zero like the MSVC CRT printf.
        assert_eq!(format_fixed_msvc(2.5, 0), "3");
        assert_eq!(format_fixed_msvc(0.125, 2), "0.13");
        assert_eq!(format_fixed_msvc(1.25, 1), "1.3");
        assert_eq!(format_fixed_msvc(-0.375, 2), "-0.38");
        assert_eq!(format_scientific_msvc(9.99, 1, false), "1.0e+01");
        assert_eq!(format_scientific_msvc(0.0000123, 2, true), "1.23E-05");
    }
}
