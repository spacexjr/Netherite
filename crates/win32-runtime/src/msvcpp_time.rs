//! `std::time_put<char, ostreambuf_iterator<char>>` and
//! `std::time_get<char, istreambuf_iterator<char>>` — the two time facets the
//! target imports.
//!
//! Both members are out-of-line in `MSVCP140.dll`, so the game calls them
//! through the import table:
//!
//! ```text
//! put(_OutIt, ios_base&, char _Fill, const tm*, const char* _Fmt, const char* _Fmtend)
//! put(_OutIt, ios_base&, char _Fill, const tm*, char _Fmt, char _Pad)
//! get(_InIt, _InIt, ios_base&, iostate& _Err, tm*, const char* _Fmt, const char* _Fmtend)
//! ```
//!
//! The iterator types are 16-byte aggregates passed by reference in the Win64
//! ABI, and the returned iterator comes back through the hidden return buffer:
//!
//! ```text
//! ostreambuf_iterator<char>  +0x00 basic_streambuf* _Strbuf  +0x08 bool _Failed
//! istreambuf_iterator<char>  +0x00 basic_streambuf* _Strbuf  +0x08 bool _Got
//!                            +0x09 char _Val
//! ```
//!
//! # Locale data
//!
//! Only the C locale exists in this runtime, so the names and formats below are
//! the C-locale ones (`stl/inc/xlocale`: `time_put::do_put` formats with
//! `strftime`-style specifiers using the `_Locinfo` time names). `_Locinfo`
//! loads no time names here, so week/day/month names are the classic English
//! constants and `%c`, `%x`, `%X` use the C-locale layouts.
//!
//! provenance: reimplemented — evidence: `stl/inc/xlocale` (member signatures
//! and `do_put`/`do_get` behaviour), `stl/inc/iterator`
//! (`ostreambuf_iterator`/`istreambuf_iterator` layout), C11 `strftime`/
//! `strptime` semantics for the C locale.

#![allow(clippy::not_unsafe_ptr_arg_deref)]

use crate::msvcpp_iostream;
use crate::msvcpp_locale::{facet_decref_export, facet_incref_export, LocaleData};
use crate::msvcpp_streambuf;
use std::sync::OnceLock;

/// `struct tm` (MSVC): nine `int` fields, 36 bytes.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Tm {
    pub tm_sec: i32,
    pub tm_min: i32,
    pub tm_hour: i32,
    pub tm_mday: i32,
    pub tm_mon: i32,
    pub tm_year: i32,
    pub tm_wday: i32,
    pub tm_yday: i32,
    pub tm_isdst: i32,
}

/// `sizeof(struct tm)`, exposed for ABI tests.
pub const TM_SIZE: usize = std::mem::size_of::<Tm>();
/// `sizeof(ostreambuf_iterator<char>)` / `sizeof(istreambuf_iterator<char>)`.
pub const ITERATOR_SIZE: usize = 16;

const EOF: i32 = -1;

// ---------------------------------------------------------------------------
// ostreambuf_iterator
// ---------------------------------------------------------------------------

/// Writes one byte through an `ostreambuf_iterator<char>`.
///
/// MSVC's `operator=` calls `sputc` and sets `_Failed` when it reports `eof`.
fn output_put(iterator: *mut u8, byte: u8) {
    if iterator.is_null() {
        return;
    }
    // SAFETY: the caller passes an `ostreambuf_iterator<char>` (16 bytes).
    unsafe {
        let buffer = std::ptr::read_unaligned(iterator as *const *mut u8);
        if msvcpp_iostream::sputc(buffer, byte as i8) == EOF {
            *iterator.add(8) = 1;
        }
    }
}

fn output_result(result: *mut u8, iterator: *const u8) -> *mut u8 {
    if !result.is_null() && !iterator.is_null() {
        // SAFETY: both buffers hold an `ostreambuf_iterator` (16 bytes).
        unsafe { std::ptr::copy_nonoverlapping(iterator, result, ITERATOR_SIZE) };
    }
    result
}

// ---------------------------------------------------------------------------
// istreambuf_iterator
// ---------------------------------------------------------------------------

/// Reads the next byte without consuming it.
fn input_peek(iterator: *mut u8) -> Option<u8> {
    if iterator.is_null() {
        return None;
    }
    // SAFETY: the caller passes an `istreambuf_iterator<char>` (16 bytes).
    unsafe {
        if *iterator.add(8) != 0 {
            return Some(*iterator.add(9));
        }
        let buffer = std::ptr::read_unaligned(iterator as *const *mut u8);
        let meta = msvcpp_iostream::sgetc(buffer);
        if meta == EOF {
            None
        } else {
            Some((meta & 0xff) as u8)
        }
    }
}

/// Consumes the byte [`input_peek`] returned.
fn input_take(iterator: *mut u8) -> Option<u8> {
    if iterator.is_null() {
        return None;
    }
    // SAFETY: as `input_peek`.
    unsafe {
        if *iterator.add(8) != 0 {
            *iterator.add(8) = 0;
            return Some(*iterator.add(9));
        }
        let buffer = std::ptr::read_unaligned(iterator as *const *mut u8);
        let meta = msvcpp_iostream::sbumpc(buffer);
        if meta == EOF {
            None
        } else {
            Some((meta & 0xff) as u8)
        }
    }
}

// ---------------------------------------------------------------------------
// Formatting (`time_put::do_put`)
// ---------------------------------------------------------------------------

fn push_padded(out: &mut Vec<u8>, value: i32, width: usize, fill: u8) {
    let text = value.unsigned_abs().to_string();
    for _ in text.len()..width {
        out.push(fill);
    }
    if value < 0 {
        out.push(b'-');
    }
    out.extend_from_slice(text.as_bytes());
}

/// Renders one `strftime` specifier for the C locale.
fn specifier(out: &mut Vec<u8>, spec: u8, tm: &Tm, data: &LocaleData) {
    let wday = tm.tm_wday.rem_euclid(7) as usize;
    let mon = tm.tm_mon.clamp(0, 11) as usize;
    let year = tm.tm_year + 1900;
    match spec {
        b'a' => out.extend_from_slice(data.short_days[wday]),
        b'A' => out.extend_from_slice(data.long_days[wday]),
        b'b' | b'h' => out.extend_from_slice(data.short_months[mon]),
        b'B' => out.extend_from_slice(data.long_months[mon]),
        b'c' => out.extend_from_slice(&render(b"%a %b %e %H:%M:%S %Y", tm, data)),
        b'C' => push_padded(out, year / 100, 2, b'0'),
        b'd' => push_padded(out, tm.tm_mday, 2, b'0'),
        b'D' => out.extend_from_slice(&render(b"%m/%d/%y", tm, data)),
        b'x' => out.extend_from_slice(&render(date_format(data), tm, data)),
        b'e' => push_padded(out, tm.tm_mday, 2, b' '),
        b'H' => push_padded(out, tm.tm_hour, 2, b'0'),
        b'I' => {
            let hour = tm.tm_hour.rem_euclid(12);
            push_padded(out, if hour == 0 { 12 } else { hour }, 2, b'0');
        }
        b'j' => push_padded(out, tm.tm_yday + 1, 3, b'0'),
        b'm' => push_padded(out, tm.tm_mon + 1, 2, b'0'),
        b'M' => push_padded(out, tm.tm_min, 2, b'0'),
        b'n' => out.push(b'\n'),
        b'p' => out.extend_from_slice(if tm.tm_hour < 12 { data.am } else { data.pm }),
        b'r' => out.extend_from_slice(&render(b"%I:%M:%S %p", tm, data)),
        b'R' => out.extend_from_slice(&render(b"%H:%M", tm, data)),
        b'S' => push_padded(out, tm.tm_sec, 2, b'0'),
        b't' => out.push(b'\t'),
        b'T' | b'X' => out.extend_from_slice(&render(b"%H:%M:%S", tm, data)),
        b'u' => push_padded(out, if tm.tm_wday == 0 { 7 } else { tm.tm_wday }, 1, b'0'),
        b'U' => push_padded(out, (tm.tm_yday - tm.tm_wday + 7) / 7, 2, b'0'),
        b'w' => push_padded(out, tm.tm_wday, 1, b'0'),
        b'W' => push_padded(out, (tm.tm_yday - (tm.tm_wday + 6) % 7 + 7) / 7, 2, b'0'),
        b'y' => push_padded(out, year.rem_euclid(100), 2, b'0'),
        b'Y' => push_padded(out, year, 4, b'0'),
        b'Z' => {} // no time zone name is available
        b'%' => out.push(b'%'),
        other => {
            // Undefined by the standard; MSVC copies the directive verbatim.
            out.push(b'%');
            out.push(other);
        }
    }
}

/// Formats `format` for `tm` into the C-locale byte string.
fn render(format: &[u8], tm: &Tm, data: &LocaleData) -> Vec<u8> {
    let mut out = Vec::with_capacity(format.len() + 16);
    let mut index = 0;
    while index < format.len() {
        let byte = format[index];
        index += 1;
        if byte != b'%' {
            out.push(byte);
            continue;
        }
        if index >= format.len() {
            out.push(b'%');
            break;
        }
        let spec = format[index];
        index += 1;
        specifier(&mut out, spec, tm, data);
    }
    out
}

fn emit(result: *mut u8, iterator: *const u8, text: &[u8]) -> *mut u8 {
    if !iterator.is_null() && !result.is_null() {
        // SAFETY: `result` is the caller's iterator buffer; the copy makes the
        // return value independent of the argument.
        unsafe { std::ptr::copy_nonoverlapping(iterator, result, ITERATOR_SIZE) };
        for &byte in text {
            output_put(result, byte);
        }
    }
    result
}

/// `time_put::put(iter, ios_base&, char, const tm*, const char*, const char*)`.
pub extern "win64" fn time_put_format(
    result: *mut u8,
    this: *const u8,
    iterator: *const u8,
    _ios: *mut u8,
    _fill: i8,
    tm: *const Tm,
    format_begin: *const i8,
    format_end: *const i8,
) -> *mut u8 {
    if tm.is_null() || format_begin.is_null() {
        return output_result(result, iterator);
    }
    // SAFETY: `format_begin`/`format_end` delimit a readable byte range per the
    // ABI; `tm` is the caller's `struct tm`.
    let format = unsafe {
        let end = if format_end.is_null() {
            format_begin.add(std::ffi::CStr::from_ptr(format_begin).to_bytes().len())
        } else {
            format_end
        };
        let length = (end as usize).saturating_sub(format_begin as usize);
        std::slice::from_raw_parts(format_begin as *const u8, length)
    };
    // SAFETY: `tm` is a live `struct tm`.
    let tm = unsafe { &*tm };
    let data = facet_data(this);
    let text = render(format, tm, data);
    emit(result, iterator, &text)
}

/// `time_put::put(iter, ios_base&, char, const tm*, char, char)`.
pub extern "win64" fn time_put_char(
    result: *mut u8,
    this: *const u8,
    iterator: *const u8,
    _ios: *mut u8,
    _fill: i8,
    tm: *const Tm,
    format: i8,
    _pad: i8,
) -> *mut u8 {
    if tm.is_null() {
        return output_result(result, iterator);
    }
    // SAFETY: `tm` is a live `struct tm`.
    let tm = unsafe { &*tm };
    let data = facet_data(this);
    let mut out = Vec::new();
    if format == 0 {
        // Empty specification: MSVC leaves the output untouched.
    } else {
        specifier(&mut out, format as u8, tm, data);
    }
    emit(result, iterator, &out)
}

// ---------------------------------------------------------------------------
// Input parsing (`time_get::do_get`)
// ---------------------------------------------------------------------------

/// Result of parsing one directive.
enum Outcome {
    Ok,
    Failed,
}

fn read_digits(iterator: *mut u8, minimum: usize, maximum: usize) -> Option<(i32, usize)> {
    let mut value = 0i32;
    let mut count = 0usize;
    while count < maximum {
        match input_peek(iterator) {
            Some(byte) if byte.is_ascii_digit() => {
                let _ = input_take(iterator);
                value = value * 10 + i32::from(byte - b'0');
                count += 1;
            }
            _ => break,
        }
    }
    if count < minimum {
        None
    } else {
        Some((value, count))
    }
}

/// Reads an alphabetic name at the cursor with MSVC prefix matching.
///
/// The longest name that matches the consumed characters wins; if the input
/// stops after a prefix that is itself one of the names (for example "Mon" in
/// "Monday"), that shorter name is accepted. Characters that would make the
/// word match no name are left in the stream, so a following separator is
/// preserved.
fn read_name(iterator: *mut u8, names: &[&[u8]]) -> Option<usize> {
    let mut word: Vec<u8> = Vec::with_capacity(16);
    let mut best: Option<usize> = None;
    while let Some(next) = input_peek(iterator) {
        if !next.is_ascii_alphabetic() {
            break;
        }
        word.push(next.to_ascii_lowercase());
        let mut is_prefix = false;
        let mut exact = None;
        for (index, name) in names.iter().enumerate() {
            if name.len() < word.len() {
                continue;
            }
            if name[..word.len()].eq_ignore_ascii_case(&word) {
                is_prefix = true;
                if name.len() == word.len() {
                    exact = Some(index);
                }
            }
        }
        if !is_prefix {
            word.pop();
            break;
        }
        let _ = input_take(iterator);
        if let Some(index) = exact {
            best = Some(index);
        }
    }
    if word.is_empty() {
        None
    } else {
        best
    }
}

fn read_space(iterator: *mut u8) -> Outcome {
    while let Some(byte) = input_peek(iterator) {
        if matches!(byte, b' ' | b'\t' | b'\n' | b'\x0b' | b'\x0c' | b'\r') {
            let _ = input_take(iterator);
        } else {
            break;
        }
    }
    Outcome::Ok
}

fn read_day_name(iterator: *mut u8, data: &LocaleData) -> Option<i32> {
    let mut names: Vec<&[u8]> = Vec::with_capacity(14);
    names.extend_from_slice(&data.long_days);
    names.extend_from_slice(&data.short_days);
    read_name(iterator, &names).map(|index| (index % 7) as i32)
}

fn read_month_name(iterator: *mut u8, data: &LocaleData) -> Option<i32> {
    let mut names: Vec<&[u8]> = Vec::with_capacity(24);
    names.extend_from_slice(&data.long_months);
    names.extend_from_slice(&data.short_months);
    read_name(iterator, &names).map(|index| (index % 12) as i32)
}

fn date_format(data: &LocaleData) -> &'static [u8] {
    match (data.date_order[0], data.date_order[1]) {
        (b'd', b'm') => {
            if data.decimal_point == b',' && data.thousands_sep == b'.' {
                // de-DE uses dots in dates.
                b"%d.%m.%Y"
            } else {
                b"%d/%m/%Y"
            }
        }
        (b'y', b'm') => b"%y/%m/%d",
        _ => b"%m/%d/%y",
    }
}

fn parse_format(iterator: *mut u8, format: &[u8], tm: &mut Tm, data: &LocaleData) -> Outcome {
    let mut index = 0usize;
    while index < format.len() {
        let byte = format[index];
        index += 1;
        if byte == b'%' && index < format.len() {
            let spec = format[index];
            index += 1;
            if let Outcome::Failed = apply_directive(iterator, spec, tm, data) {
                return Outcome::Failed;
            }
            continue;
        }
        if matches!(byte, b' ' | b'\t' | b'\n') {
            read_space(iterator);
            continue;
        }
        match input_take(iterator) {
            Some(actual) if actual.eq_ignore_ascii_case(&byte) => {}
            _ => return Outcome::Failed,
        }
    }
    Outcome::Ok
}

fn apply_directive(iterator: *mut u8, spec: u8, tm: &mut Tm, data: &LocaleData) -> Outcome {
    match spec {
        b'a' | b'A' => match read_day_name(iterator, data) {
            Some(day) => {
                tm.tm_wday = day;
                Outcome::Ok
            }
            None => Outcome::Failed,
        },
        b'b' | b'B' | b'h' => match read_month_name(iterator, data) {
            Some(month) => {
                tm.tm_mon = month;
                Outcome::Ok
            }
            None => Outcome::Failed,
        },
        b'c' => parse_format(iterator, b"%a %b %e %H:%M:%S %Y", tm, data),
        b'C' => match read_digits(iterator, 1, 2) {
            Some((century, _)) => {
                let year_in_century = (tm.tm_year + 1900) % 100;
                tm.tm_year = century * 100 + year_in_century - 1900;
                Outcome::Ok
            }
            _ => Outcome::Failed,
        },
        b'd' | b'e' => match read_digits(iterator, 1, 2) {
            Some((day, _)) if (1..=31).contains(&day) => {
                tm.tm_mday = day;
                Outcome::Ok
            }
            _ => Outcome::Failed,
        },
        b'D' | b'x' => {
            let format = if spec == b'x' {
                date_format(data)
            } else {
                b"%m/%d/%y"
            };
            parse_format(iterator, format, tm, data)
        }
        b'F' => parse_format(iterator, b"%Y-%m-%d", tm, data),
        b'H' => match read_digits(iterator, 1, 2) {
            Some((hour, _)) if hour <= 23 => {
                tm.tm_hour = hour;
                Outcome::Ok
            }
            _ => Outcome::Failed,
        },
        b'I' => match read_digits(iterator, 1, 2) {
            Some((hour, _)) if (1..=12).contains(&hour) => {
                tm.tm_hour = if hour == 12 { 0 } else { hour };
                Outcome::Ok
            }
            _ => Outcome::Failed,
        },
        b'j' => match read_digits(iterator, 1, 3) {
            Some((day, _)) if (1..=366).contains(&day) => {
                tm.tm_yday = day - 1;
                Outcome::Ok
            }
            _ => Outcome::Failed,
        },
        b'm' => match read_digits(iterator, 1, 2) {
            Some((month, _)) if (1..=12).contains(&month) => {
                tm.tm_mon = month - 1;
                Outcome::Ok
            }
            _ => Outcome::Failed,
        },
        b'M' => match read_digits(iterator, 1, 2) {
            Some((minute, _)) if minute <= 59 => {
                tm.tm_min = minute;
                Outcome::Ok
            }
            _ => Outcome::Failed,
        },
        b'n' | b't' => read_space(iterator),
        b'p' => {
            let names: Vec<&[u8]> = vec![data.am, data.pm];
            match read_name(iterator, &names) {
                Some(0) => {
                    if tm.tm_hour >= 12 {
                        tm.tm_hour -= 12;
                    }
                }
                Some(_) => {
                    if tm.tm_hour < 12 {
                        tm.tm_hour += 12;
                    }
                }
                None => return Outcome::Failed,
            }
            Outcome::Ok
        }
        b'r' => parse_format(iterator, b"%I:%M:%S %p", tm, data),
        b'R' => parse_format(iterator, b"%H:%M", tm, data),
        b'S' => match read_digits(iterator, 1, 2) {
            Some((second, _)) if second <= 60 => {
                tm.tm_sec = second;
                Outcome::Ok
            }
            _ => Outcome::Failed,
        },
        b'T' | b'X' => parse_format(iterator, b"%H:%M:%S", tm, data),
        b'u' => match read_digits(iterator, 1, 1) {
            Some((day, _)) if (1..=7).contains(&day) => {
                tm.tm_wday = day % 7;
                Outcome::Ok
            }
            _ => Outcome::Failed,
        },
        b'U' | b'W' => match read_digits(iterator, 1, 2) {
            Some((week, _)) if week <= 53 => {
                // Week number: derive an approximate day-of-year consistent
                // with the weekday already known (MSVC stores the same fields).
                let offset = if spec == b'U' {
                    tm.tm_wday
                } else {
                    (tm.tm_wday + 6) % 7
                };
                tm.tm_yday = (week * 7 + offset).saturating_sub(tm.tm_wday).min(365);
                Outcome::Ok
            }
            _ => Outcome::Failed,
        },
        b'w' => match read_digits(iterator, 1, 1) {
            Some((day, _)) if day <= 6 => {
                tm.tm_wday = day;
                Outcome::Ok
            }
            _ => Outcome::Failed,
        },
        b'y' => match read_digits(iterator, 1, 2) {
            Some((year, _)) => {
                tm.tm_year = if year < 69 { year + 100 } else { year };
                Outcome::Ok
            }
            _ => Outcome::Failed,
        },
        b'Y' => match read_digits(iterator, 1, 4) {
            Some((year, _)) => {
                tm.tm_year = year - 1900;
                Outcome::Ok
            }
            _ => Outcome::Failed,
        },
        b'%' => match input_peek(iterator) {
            Some(b'%') => {
                let _ = input_take(iterator);
                Outcome::Ok
            }
            _ => Outcome::Failed,
        },
        _ => Outcome::Failed,
    }
}

/// `time_get::get(iter, iter, ios_base&, iostate&, tm*, const char*, const char*)`.
///
/// The MSVC return value is the iterator positioned after the parsed field and
/// `_Err` receives `ios_base::failbit` when the field does not match the
/// format. Directives the runtime does not model fail the same way instead of
/// silently leaving the `tm` untouched.
pub extern "win64" fn time_get(
    result: *mut u8,
    this: *const u8,
    first: *const u8,
    _last: *const u8,
    _ios: *mut u8,
    error: *mut i32,
    tm: *mut Tm,
    format_begin: *const i8,
    format_end: *const i8,
) -> *mut u8 {
    if first.is_null() {
        return result;
    }
    // SAFETY: the caller passes an `istreambuf_iterator` we may consume from;
    // `result` receives the updated copy.
    let iterator = unsafe {
        std::ptr::copy_nonoverlapping(first, result, ITERATOR_SIZE);
        result
    };
    if tm.is_null() || format_begin.is_null() {
        set_fail(error);
        return result;
    }
    // SAFETY: `format_begin`/`format_end` delimit a readable byte range.
    let format = unsafe {
        let end = if format_end.is_null() {
            format_begin.add(std::ffi::CStr::from_ptr(format_begin).to_bytes().len())
        } else {
            format_end
        };
        let length = (end as usize).saturating_sub(format_begin as usize);
        std::slice::from_raw_parts(format_begin as *const u8, length)
    };
    // SAFETY: `tm` is the caller's writable `struct tm`.
    let time = unsafe { &mut *tm };
    let data = facet_data(this);
    if let Outcome::Failed = parse_format(iterator, format, time, data) {
        set_fail(error);
    }
    result
}

fn set_fail(error: *mut i32) {
    if !error.is_null() {
        // SAFETY: `_Err` is the caller's `ios_base::iostate&`.
        unsafe { *error |= crate::msvcpp_iostream::FAILBIT };
    }
}

/// `sizeof(struct tm)` is 36 bytes; the iterator layout is 16.
pub fn sizes() -> (usize, usize) {
    (TM_SIZE, ITERATOR_SIZE)
}

// ---------------------------------------------------------------------------
// time_get / time_put facets
// ---------------------------------------------------------------------------

/// Facet object for the two time facets: header followed by the locale data
/// copied into the facet (MSVC's time facets own the `_Tnames` data).
#[repr(C)]
struct TimeFacet {
    vtable: *const usize,
    myrefs: usize,
    data: LocaleData,
}

fn facet_data(this: *const u8) -> &'static LocaleData {
    static CLASSIC: OnceLock<LocaleData> = OnceLock::new();
    if this.is_null() {
        return CLASSIC.get_or_init(crate::msvcpp_locale::classic_locale_data);
    }
    // SAFETY: `this` is a `TimeFacet` when called through our vtable or the
    // imported member functions with a facet object.
    unsafe { &(*(this as *const TimeFacet)).data }
}

unsafe extern "win64" fn time_facet_destroy(this: *mut u8) {
    // SAFETY: the pointer came from `alloc_facet<TimeFacet>`.
    unsafe { crate::msvcpp_locale::dealloc_facet(this as *mut TimeFacet) }
}

unsafe extern "win64" fn time_get_date_order(this: *mut u8) -> i32 {
    let data = facet_data(this);
    // `time_base::dateorder` in MSVC: no_order=0, dmy=1, mdy=2, ymd=3, ydm=4.
    match (data.date_order[0], data.date_order[1]) {
        (b'd', b'm') => 1,
        (b'm', b'd') => 2,
        (b'y', b'm') => 3,
        _ => 4,
    }
}

unsafe extern "win64" fn time_get_time(
    result: *mut u8,
    this: *const u8,
    first: *const u8,
    last: *const u8,
    ios: *mut u8,
    error: *mut i32,
    tm: *mut Tm,
) -> *mut u8 {
    let format = b"%H:%M:%S";
    time_get(
        result,
        this,
        first,
        last,
        ios,
        error,
        tm,
        format.as_ptr().cast::<i8>(),
        format.as_ptr().add(format.len()).cast::<i8>(),
    )
}

unsafe extern "win64" fn time_get_date(
    result: *mut u8,
    this: *const u8,
    first: *const u8,
    last: *const u8,
    ios: *mut u8,
    error: *mut i32,
    tm: *mut Tm,
) -> *mut u8 {
    let format = date_format(facet_data(this));
    time_get(
        result,
        this,
        first,
        last,
        ios,
        error,
        tm,
        format.as_ptr().cast::<i8>(),
        format.as_ptr().add(format.len()).cast::<i8>(),
    )
}

unsafe extern "win64" fn time_get_weekday(
    result: *mut u8,
    this: *const u8,
    first: *const u8,
    last: *const u8,
    ios: *mut u8,
    error: *mut i32,
    tm: *mut Tm,
) -> *mut u8 {
    let format = b"%A";
    time_get(
        result,
        this,
        first,
        last,
        ios,
        error,
        tm,
        format.as_ptr().cast::<i8>(),
        format.as_ptr().add(format.len()).cast::<i8>(),
    )
}

unsafe extern "win64" fn time_get_monthname(
    result: *mut u8,
    this: *const u8,
    first: *const u8,
    last: *const u8,
    ios: *mut u8,
    error: *mut i32,
    tm: *mut Tm,
) -> *mut u8 {
    let format = b"%B";
    time_get(
        result,
        this,
        first,
        last,
        ios,
        error,
        tm,
        format.as_ptr().cast::<i8>(),
        format.as_ptr().add(format.len()).cast::<i8>(),
    )
}

unsafe extern "win64" fn time_get_year(
    result: *mut u8,
    this: *const u8,
    first: *const u8,
    last: *const u8,
    ios: *mut u8,
    error: *mut i32,
    tm: *mut Tm,
) -> *mut u8 {
    let format = b"%Y";
    time_get(
        result,
        this,
        first,
        last,
        ios,
        error,
        tm,
        format.as_ptr().cast::<i8>(),
        format.as_ptr().add(format.len()).cast::<i8>(),
    )
}

fn time_get_vtbl() -> *const usize {
    static TABLE: OnceLock<[usize; 10]> = OnceLock::new();
    TABLE
        .get_or_init(|| {
            [
                time_facet_destroy as *const () as usize,
                facet_incref_export as *const () as usize,
                facet_decref_export as *const () as usize,
                time_get_date_order as *const () as usize,
                time_get_time as *const () as usize,
                time_get_date as *const () as usize,
                time_get_weekday as *const () as usize,
                time_get_monthname as *const () as usize,
                time_get_year as *const () as usize,
                time_get as *const () as usize,
            ]
        })
        .as_ptr()
}

fn time_put_vtbl() -> *const usize {
    static TABLE: OnceLock<[usize; 5]> = OnceLock::new();
    TABLE
        .get_or_init(|| {
            [
                time_facet_destroy as *const () as usize,
                facet_incref_export as *const () as usize,
                facet_decref_export as *const () as usize,
                time_put_format as *const () as usize,
                time_put_char as *const () as usize,
            ]
        })
        .as_ptr()
}

/// Allocate a `time_get<char, istreambuf_iterator<char>>` facet.
pub fn alloc_time_get_facet(data: LocaleData) -> *mut u8 {
    crate::msvcpp_locale::alloc_facet(TimeFacet {
        vtable: time_get_vtbl(),
        myrefs: 1,
        data,
    }) as *mut u8
}

/// Allocate a `time_put<char, ostreambuf_iterator<char>>` facet.
pub fn alloc_time_put_facet(data: LocaleData) -> *mut u8 {
    crate::msvcpp_locale::alloc_facet(TimeFacet {
        vtable: time_put_vtbl(),
        myrefs: 1,
        data,
    }) as *mut u8
}

// Keep the buffer module linked for the iterator helpers above.
#[allow(dead_code)]
fn _streambuf_reference(buffer: *mut u8) -> *mut u8 {
    let _ = msvcpp_streambuf::STREAMBUF_SIZE;
    buffer
}

#[cfg(test)]
mod tests {
    use super::*;

    thread_local! {
        /// Records everything the test stream writes, per test thread.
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

    fn sink_vtable() -> *const usize {
        static TABLE: std::sync::OnceLock<[usize; 15]> = std::sync::OnceLock::new();
        TABLE
            .get_or_init(|| {
                [
                    msvcpp_streambuf::dtor as *const () as usize, // 0  ~streambuf
                    msvcpp_streambuf::lock as *const () as usize, // 1  _Lock
                    msvcpp_streambuf::unlock as *const () as usize, // 2 _Unlock
                    sink_overflow as *const () as usize,          // 3  overflow
                    msvcpp_streambuf::pbackfail as *const () as usize, // 4
                    msvcpp_streambuf::showmanyc as *const () as usize, // 5
                    msvcpp_streambuf::underflow as *const () as usize, // 6
                    msvcpp_streambuf::uflow as *const () as usize, // 7  uflow
                    msvcpp_streambuf::xsgetn as *const () as usize, // 8 xsgetn
                    msvcpp_streambuf::xsputn as *const () as usize, // 9 xsputn
                    msvcpp_streambuf::seekoff as *const () as usize, // 10
                    msvcpp_streambuf::seekpos as *const () as usize, // 11
                    msvcpp_streambuf::setbuf as *const () as usize, // 12
                    sink_sync as *const () as usize,              // 13 sync
                    msvcpp_streambuf::imbue as *const () as usize, // 14
                ]
            })
            .as_ptr()
    }

    fn output_buffer() -> *mut u8 {
        let storage = vec![0u8; msvcpp_streambuf::STREAMBUF_SIZE].into_boxed_slice();
        let storage = Box::into_raw(storage) as *mut u8;
        let bytes = Box::into_raw(vec![0u8; 128].into_boxed_slice()) as *mut i8;
        // SAFETY: zeroed storage initialised by the constructor.
        unsafe {
            msvcpp_streambuf::ctor(storage);
            std::ptr::write_unaligned(storage as *mut *const usize, sink_vtable());
            msvcpp_streambuf::setp(storage, bytes, bytes.add(128));
        }
        storage
    }

    fn input_buffer(bytes: &'static [u8]) -> *mut u8 {
        let storage = vec![0u8; msvcpp_streambuf::STREAMBUF_SIZE].into_boxed_slice();
        let storage = Box::into_raw(storage) as *mut u8;
        // SAFETY: zeroed storage initialised by the constructor; the read area
        // points at the static slice.
        unsafe {
            msvcpp_streambuf::ctor(storage);
            std::ptr::write_unaligned(storage as *mut *const usize, sink_vtable());
            let first = bytes.as_ptr() as *mut i8;
            msvcpp_streambuf::setg(storage, first, first, first.add(bytes.len()));
        }
        storage
    }

    /// One past the last byte of the format slice.
    fn format_end_of(format: &[u8]) -> *const i8 {
        // SAFETY: the result is the end pointer of the same allocation.
        unsafe { format.as_ptr().add(format.len()) }.cast::<i8>()
    }

    fn sample_time() -> Tm {
        Tm {
            tm_sec: 5,
            tm_min: 4,
            tm_hour: 15,
            tm_mday: 6,
            tm_mon: 6,
            tm_year: 124,
            tm_wday: 6,
            tm_yday: 187,
            tm_isdst: 0,
        }
    }

    #[test]
    fn layout_matches_the_msvc_abi() {
        assert_eq!(TM_SIZE, 36);
        assert_eq!(ITERATOR_SIZE, 16);
        assert_eq!(sizes(), (36, 16));
        assert_eq!(std::mem::offset_of!(Tm, tm_isdst), 32);
    }

    #[test]
    fn formatting_uses_the_c_locale_names() {
        let time = sample_time();
        let format = b"%a %A %b %B %d/%m/%y %H:%M:%S %p %j %Y %%";
        let data = crate::msvcpp_locale::classic_locale_data();
        let text = render(format, &time, &data);
        assert_eq!(
            std::str::from_utf8(&text).unwrap(),
            "Sat Saturday Jul July 06/07/24 15:04:05 PM 188 2024 %"
        );
        assert_eq!(
            render(b"%e", &time, &crate::msvcpp_locale::classic_locale_data()),
            b" 6"
        );
        assert_eq!(
            render(b"%I", &time, &crate::msvcpp_locale::classic_locale_data()),
            b"03"
        );
        assert_eq!(
            render(b"%C", &time, &crate::msvcpp_locale::classic_locale_data()),
            b"20"
        );
        assert_eq!(
            render(b"%x", &time, &crate::msvcpp_locale::classic_locale_data()),
            b"07/06/24"
        );
        assert_eq!(
            render(b"%X", &time, &crate::msvcpp_locale::classic_locale_data()),
            b"15:04:05"
        );
        assert_eq!(
            render(b"%c", &time, &crate::msvcpp_locale::classic_locale_data()),
            b"Sat Jul  6 15:04:05 2024"
        );
        assert_eq!(
            render(b"%Z", &time, &crate::msvcpp_locale::classic_locale_data()),
            b""
        );
        assert_eq!(
            render(b"%q", &time, &crate::msvcpp_locale::classic_locale_data()),
            b"%q"
        );
        assert_eq!(
            render(
                b"100%%",
                &time,
                &crate::msvcpp_locale::classic_locale_data()
            ),
            b"100%"
        );
    }

    #[test]
    fn time_put_writes_through_the_output_iterator() {
        let buffer = output_buffer();
        let mut iterator = [0u8; ITERATOR_SIZE];
        iterator[..8].copy_from_slice(&(buffer as usize).to_ne_bytes());
        let time = sample_time();
        let mut result = [0u8; ITERATOR_SIZE];
        let format = b"%Y-%m-%d";
        time_put_format(
            result.as_mut_ptr(),
            std::ptr::null(),
            iterator.as_ptr(),
            std::ptr::null_mut(),
            b' ' as i8,
            &time,
            format.as_ptr().cast::<i8>(),
            format_end_of(format),
        );
        // SAFETY: `buffer` is the sink streambuf built above.
        unsafe { sink_sync(buffer) };
        SINK.with(|sink| {
            assert_eq!(sink.borrow().as_slice(), b"2024-07-06");
            sink.borrow_mut().clear();
        });
        assert_eq!(result[8], 0, "the iterator reports success");
    }

    #[test]
    fn time_put_char_formats_one_specifier() {
        let buffer = output_buffer();
        let mut iterator = [0u8; ITERATOR_SIZE];
        iterator[..8].copy_from_slice(&(buffer as usize).to_ne_bytes());
        let time = sample_time();
        let mut result = [0u8; ITERATOR_SIZE];
        time_put_char(
            result.as_mut_ptr(),
            std::ptr::null(),
            iterator.as_ptr(),
            std::ptr::null_mut(),
            b' ' as i8,
            &time,
            b'B' as i8,
            b' ' as i8,
        );
        // SAFETY: as above.
        unsafe { sink_sync(buffer) };
        SINK.with(|sink| {
            assert_eq!(sink.borrow().as_slice(), b"July");
            sink.borrow_mut().clear();
        });
    }

    #[test]
    fn time_get_parses_the_supported_directives() {
        let buffer = input_buffer(b"2024-07-06 15:04:05");
        let mut iterator = [0u8; ITERATOR_SIZE];
        iterator[..8].copy_from_slice(&(buffer as usize).to_ne_bytes());
        let mut result = [0u8; ITERATOR_SIZE];
        let mut error = 0i32;
        let mut time = Tm::default();
        let format = b"%Y-%m-%d %H:%M:%S";
        time_get(
            result.as_mut_ptr(),
            std::ptr::null(),
            iterator.as_ptr(),
            std::ptr::null(),
            std::ptr::null_mut(),
            &mut error,
            &mut time,
            format.as_ptr().cast::<i8>(),
            format_end_of(format),
        );
        assert_eq!(error, 0);
        assert_eq!(time.tm_year, 124);
        assert_eq!(time.tm_mon, 6);
        assert_eq!(time.tm_mday, 6);
        assert_eq!(time.tm_hour, 15);
        assert_eq!(time.tm_min, 4);
        assert_eq!(time.tm_sec, 5);
    }

    #[test]
    fn time_get_accepts_day_and_month_names() {
        let buffer = input_buffer(b"Saturday July");
        let mut iterator = [0u8; ITERATOR_SIZE];
        iterator[..8].copy_from_slice(&(buffer as usize).to_ne_bytes());
        let mut result = [0u8; ITERATOR_SIZE];
        let mut error = 0i32;
        let mut time = Tm::default();
        let format = b"%A %B";
        time_get(
            result.as_mut_ptr(),
            std::ptr::null(),
            iterator.as_ptr(),
            std::ptr::null(),
            std::ptr::null_mut(),
            &mut error,
            &mut time,
            format.as_ptr().cast::<i8>(),
            format_end_of(format),
        );
        assert_eq!(error, 0);
        assert_eq!(time.tm_wday, 6);
        assert_eq!(time.tm_mon, 6);
    }

    #[test]
    fn time_get_reports_failbit_on_a_mismatch_or_unknown_directive() {
        let buffer = input_buffer(b"oops");
        let mut iterator = [0u8; ITERATOR_SIZE];
        iterator[..8].copy_from_slice(&(buffer as usize).to_ne_bytes());
        let mut result = [0u8; ITERATOR_SIZE];
        let mut error = 0i32;
        let mut time = Tm::default();
        let format = b"%Y";
        time_get(
            result.as_mut_ptr(),
            std::ptr::null(),
            iterator.as_ptr(),
            std::ptr::null(),
            std::ptr::null_mut(),
            &mut error,
            &mut time,
            format.as_ptr().cast::<i8>(),
            format_end_of(format),
        );
        assert_eq!(error, crate::msvcpp_iostream::FAILBIT);

        // `%U` (week number) is parsed and updates `tm_yday`.
        let buffer = input_buffer(b"05");
        let mut iterator = [0u8; ITERATOR_SIZE];
        iterator[..8].copy_from_slice(&(buffer as usize).to_ne_bytes());
        let mut error = 0i32;
        let mut week_time = Tm::default();
        let format = b"%U";
        time_get(
            result.as_mut_ptr(),
            std::ptr::null(),
            iterator.as_ptr(),
            std::ptr::null(),
            std::ptr::null_mut(),
            &mut error,
            &mut week_time,
            format.as_ptr().cast::<i8>(),
            format_end_of(format),
        );
        assert_eq!(error, 0);
        assert_eq!(week_time.tm_yday, 35);

        // An unknown directive still fails explicitly.
        let buffer = input_buffer(b"x");
        let mut iterator = [0u8; ITERATOR_SIZE];
        iterator[..8].copy_from_slice(&(buffer as usize).to_ne_bytes());
        let mut error = 0i32;
        let format = b"%Z";
        time_get(
            result.as_mut_ptr(),
            std::ptr::null(),
            iterator.as_ptr(),
            std::ptr::null(),
            std::ptr::null_mut(),
            &mut error,
            &mut time,
            format.as_ptr().cast::<i8>(),
            format_end_of(format),
        );
        assert_eq!(error, crate::msvcpp_iostream::FAILBIT);
    }

    #[test]
    fn output_iterator_marks_failure_when_the_buffer_rejects() {
        let mut iterator = [0u8; ITERATOR_SIZE];
        iterator[..8].copy_from_slice(&0usize.to_ne_bytes());
        output_put(iterator.as_mut_ptr(), b'x');
        assert_eq!(iterator[8], 1, "a null buffer fails the iterator");
    }
    #[test]
    fn locale_time_names_and_prefixes_are_used() {
        let data = crate::msvcpp_locale::locale_data_for_name("de-DE");
        let mut time = sample_time();
        time.tm_mon = 2;
        let text = render(b"%B", &time, &data);
        assert_eq!(text, b"M\xe4rz");
        // Prefix matching accepts "Mon" for Monday and leaves the separator.
        let buffer = input_buffer(b"Mon 6");
        let mut iterator = [0u8; ITERATOR_SIZE];
        iterator[..8].copy_from_slice(&(buffer as usize).to_ne_bytes());
        let mut result = [0u8; ITERATOR_SIZE];
        let mut error = 0i32;
        let mut parsed = Tm::default();
        let format = b"%a %d";
        time_get(
            result.as_mut_ptr(),
            std::ptr::null(),
            iterator.as_ptr(),
            std::ptr::null(),
            std::ptr::null_mut(),
            &mut error,
            &mut parsed,
            format.as_ptr().cast::<i8>(),
            format_end_of(format),
        );
        assert_eq!(error, 0);
        assert_eq!(parsed.tm_wday, 1);
        assert_eq!(parsed.tm_mday, 6);
    }
}
