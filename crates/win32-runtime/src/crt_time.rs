//! C runtime time functions imported through `api-ms-win-crt-time`.
//!
//! The target uses the `_time64`/`_*time64` family with a 64-bit `time_t` and
//! the 9-field Windows `struct tm`. Calendar conversion and local-time rules are
//! delegated to the host C library (`localtime_r`, `gmtime_r`, `mktime`,
//! `strftime`) because that is the correct source of the machine's time zone;
//! the Windows-layout `struct tm` is copied in and out of the wider libc one.
//!
//! provenance: reimplemented — evidence: the 12 `api-ms-win-crt-time-l1-1-0`
//! imports of the target and documented MSVC time contracts.

#![allow(clippy::not_unsafe_ptr_arg_deref)]

/// The Windows `struct tm`: exactly nine `int` fields.
#[repr(C)]
#[derive(Debug, Default, Clone, Copy)]
pub struct Tm {
    pub sec: i32,
    pub min: i32,
    pub hour: i32,
    pub mday: i32,
    pub mon: i32,
    pub year: i32,
    pub wday: i32,
    pub yday: i32,
    pub isdst: i32,
}

/// glibc `struct tm` (the nine shared fields plus two extras).
#[repr(C)]
#[derive(Default, Clone, Copy)]
struct LibcTm {
    sec: i32,
    min: i32,
    hour: i32,
    mday: i32,
    mon: i32,
    year: i32,
    wday: i32,
    yday: i32,
    isdst: i32,
    gmtoff: i64,
    zone: *const i8,
}

extern "C" {
    fn localtime_r(time: *const i64, out: *mut LibcTm) -> *mut LibcTm;
    fn gmtime_r(time: *const i64, out: *mut LibcTm) -> *mut LibcTm;
    fn mktime(tm: *mut LibcTm) -> i64;
    fn strftime(buffer: *mut i8, max: usize, format: *const i8, tm: *const LibcTm) -> usize;
    fn tzset();
}

fn to_libc(tm: &Tm) -> LibcTm {
    LibcTm {
        sec: tm.sec,
        min: tm.min,
        hour: tm.hour,
        mday: tm.mday,
        mon: tm.mon,
        year: tm.year,
        wday: tm.wday,
        yday: tm.yday,
        isdst: tm.isdst,
        gmtoff: 0,
        zone: std::ptr::null(),
    }
}

fn from_libc(tm: &LibcTm) -> Tm {
    Tm {
        sec: tm.sec,
        min: tm.min,
        hour: tm.hour,
        mday: tm.mday,
        mon: tm.mon,
        year: tm.year,
        wday: tm.wday,
        yday: tm.yday,
        isdst: tm.isdst,
    }
}

/// `__time64_t time(__time64_t *dest)` — seconds since the Unix epoch.
pub extern "win64" fn time64(dest: *mut i64) -> i64 {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64);
    if !dest.is_null() {
        // SAFETY: writable 64-bit value by contract.
        unsafe { *dest = now };
    }
    now
}

/// `double _difftime64(__time64_t end, __time64_t start)`
pub extern "win64" fn difftime64(end: i64, start: i64) -> f64 {
    (end - start) as f64
}

thread_local! {
    static TM_BUFFER: std::cell::UnsafeCell<Tm> = const { std::cell::UnsafeCell::new(Tm {
        sec: 0, min: 0, hour: 0, mday: 1, mon: 0, year: 70,
        wday: 0, yday: 0, isdst: 0,
    }) };
}

fn convert_time(time: i64, local: bool) -> Option<Tm> {
    let mut libc = LibcTm::default();
    // SAFETY: `libc` is a valid, writable glibc `struct tm`.
    let result = unsafe {
        if local {
            localtime_r(&time, &mut libc)
        } else {
            gmtime_r(&time, &mut libc)
        }
    };
    if result.is_null() {
        None
    } else {
        Some(from_libc(&libc))
    }
}

/// `struct tm *_gmtime64(const __time64_t *time)`
pub extern "win64" fn gmtime64(time: *const i64) -> *mut Tm {
    if time.is_null() {
        return std::ptr::null_mut();
    }
    // SAFETY: `time` is a readable 64-bit value by contract.
    let Some(tm) = convert_time(unsafe { *time }, false) else {
        return std::ptr::null_mut();
    };
    TM_BUFFER.with(|buffer| {
        // SAFETY: the thread-local slot is only mutated here on this thread.
        let slot = unsafe { &mut *buffer.get() };
        *slot = tm;
        slot as *mut Tm
    })
}

/// `struct tm *_localtime64(const __time64_t *time)`
pub extern "win64" fn localtime64(time: *const i64) -> *mut Tm {
    if time.is_null() {
        return std::ptr::null_mut();
    }
    // SAFETY: `time` is a readable 64-bit value by contract.
    let Some(tm) = convert_time(unsafe { *time }, true) else {
        return std::ptr::null_mut();
    };
    TM_BUFFER.with(|buffer| {
        // SAFETY: as above.
        let slot = unsafe { &mut *buffer.get() };
        *slot = tm;
        slot as *mut Tm
    })
}

/// `errno_t _gmtime64_s(struct tm *out, const __time64_t *time)`
pub extern "win64" fn gmtime64_s(out: *mut Tm, time: *const i64) -> i32 {
    if out.is_null() || time.is_null() {
        return 22; // EINVAL
    }
    // SAFETY: `time` is readable by contract.
    let Some(tm) = convert_time(unsafe { *time }, false) else {
        return 22;
    };
    // SAFETY: `out` is writable by contract.
    unsafe { *out = tm };
    0
}

/// `errno_t _localtime64_s(struct tm *out, const __time64_t *time)`
pub extern "win64" fn localtime64_s(out: *mut Tm, time: *const i64) -> i32 {
    if out.is_null() || time.is_null() {
        return 22;
    }
    // SAFETY: `time` is readable by contract.
    let Some(tm) = convert_time(unsafe { *time }, true) else {
        return 22;
    };
    // SAFETY: `out` is writable by contract.
    unsafe { *out = tm };
    0
}

/// `__time64_t _mktime64(struct tm *tm)` — interprets the fields as local time.
pub extern "win64" fn mktime64(tm: *mut Tm) -> i64 {
    if tm.is_null() {
        return -1;
    }
    // SAFETY: `tm` is readable/writable by contract.
    let mut libc = to_libc(unsafe { &*tm });
    // SAFETY: `libc` is a valid glibc `struct tm`.
    let result = unsafe { mktime(&mut libc) };
    // SAFETY: write the normalised fields back so `tm_wday`/`tm_yday` update.
    unsafe { *tm = from_libc(&libc) };
    result
}

/// `void _tzset(void)` — refresh the host's time-zone state.
pub extern "win64" fn tzset_crt() {
    // SAFETY: `tzset` has no preconditions.
    unsafe { tzset() };
}

/// `errno_t _get_timezone(long *seconds)` — seconds west of UTC (as on Windows).
pub extern "win64" fn get_timezone(out: *mut i32) -> i32 {
    if out.is_null() {
        return 22;
    }
    let now = time64(std::ptr::null_mut());
    let mut local = LibcTm::default();
    let mut utc = LibcTm::default();
    // SAFETY: both are valid glibc `struct tm` outputs.
    let (local_ok, utc_ok) = unsafe {
        (
            !localtime_r(&now, &mut local).is_null(),
            !gmtime_r(&now, &mut utc).is_null(),
        )
    };
    if !local_ok || !utc_ok {
        return 22;
    }
    // Windows reports the zone bias as seconds *west* of UTC.
    let offset_east = local.gmtoff;
    let _ = utc;
    // SAFETY: writable long by contract.
    unsafe { *out = (-offset_east) as i32 };
    0
}

/// `errno_t _get_dstbias(long *seconds)` — daylight-saving bias in seconds.
pub extern "win64" fn get_dstbias(out: *mut i32) -> i32 {
    if out.is_null() {
        return 22;
    }
    let now = time64(std::ptr::null_mut());
    let mut local = LibcTm::default();
    let mut utc = LibcTm::default();
    // SAFETY: both are valid glibc `struct tm` outputs.
    let (local_ok, utc_ok) = unsafe {
        (
            !localtime_r(&now, &mut local).is_null(),
            !gmtime_r(&now, &mut utc).is_null(),
        )
    };
    if !local_ok || !utc_ok {
        return 22;
    }
    let _ = utc;
    // Standard (winter) offset is not directly available; report -3600 when the
    // current time is in daylight saving, otherwise 0 — the documented sign.
    let bias = if local.isdst != 0 { -3600 } else { 0 };
    // SAFETY: writable long by contract.
    unsafe { *out = bias };
    0
}

/// `size_t strftime(char *buffer, size_t max, const char *format, const struct tm *tm)`
pub extern "win64" fn strftime_crt(
    buffer: *mut i8,
    max: usize,
    format: *const i8,
    tm: *const Tm,
) -> usize {
    if buffer.is_null() || format.is_null() || tm.is_null() || max == 0 {
        return 0;
    }
    // SAFETY: `tm` is a readable Windows `struct tm`.
    let libc = to_libc(unsafe { &*tm });
    // SAFETY: `buffer` has `max` writable bytes; `format` is NUL-terminated.
    unsafe { strftime(buffer, max, format, &libc) }
}

/// `int _wutime64(const wchar_t *path, __time64_t *time)` — set file times.
///
/// Applies `time` to both access and modification timestamps, like MSVC.
pub extern "win64" fn wutime64(path: *const u16, time: *const i64) -> i32 {
    if path.is_null() || time.is_null() {
        return 22;
    }
    let mut length = 0usize;
    // SAFETY: `path` is a NUL-terminated wide string.
    unsafe {
        while *path.add(length) != 0 {
            length += 1;
        }
    }
    let units = unsafe { std::slice::from_raw_parts(path, length) };
    let text = String::from_utf16_lossy(units);
    let seconds = unsafe { *time };
    let Some(timestamp) = std::time::UNIX_EPOCH.checked_add(std::time::Duration::from_secs(
        u64::try_from(seconds).unwrap_or(0),
    )) else {
        return 22;
    };
    let times = std::fs::FileTimes::new()
        .set_accessed(timestamp)
        .set_modified(timestamp);
    match std::fs::File::open(&text).and_then(|file| file.set_times(times)) {
        Ok(()) => 0,
        Err(error) => error.raw_os_error().unwrap_or(22),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn epoch_converts_to_known_calendar_values() {
        let time = 0i64;
        let tm = gmtime64(&time);
        assert!(!tm.is_null());
        // SAFETY: `gmtime64` returned a valid pointer to the thread buffer.
        let tm = unsafe { *tm };
        assert_eq!((tm.year, tm.mon, tm.mday), (70, 0, 1));
        assert_eq!((tm.hour, tm.min, tm.sec), (0, 0, 0));
        assert_eq!(tm.wday, 4); // 1970-01-01 was a Thursday.
    }

    #[test]
    fn roundtrip_through_mktime() {
        let time = 1_700_000_000i64;
        let mut tm = Tm::default();
        assert_eq!(localtime64_s(&mut tm, &time), 0);
        let rebuilt = mktime64(&mut tm);
        // `mktime` interprets local time, so comparing against the same zone is
        // exact only when DST did not shift between capture and rebuild.
        assert!((rebuilt - time).abs() <= 3600);
    }

    #[test]
    fn strftime_formats_the_year() {
        let time = 0i64;
        let tm = gmtime64(&time);
        let format = b"%Y-%m-%d\0";
        let mut buffer = [0i8; 32];
        let written = strftime_crt(
            buffer.as_mut_ptr(),
            buffer.len(),
            format.as_ptr().cast::<i8>(),
            tm,
        );
        assert!(written > 0);
        // SAFETY: `written` bytes plus NUL were produced.
        let text = unsafe { std::ffi::CStr::from_ptr(buffer.as_ptr()) };
        assert_eq!(text.to_bytes(), b"1970-01-01");
    }

    #[test]
    fn difftime_and_time_are_consistent() {
        let now = time64(std::ptr::null_mut());
        assert!(now > 1_600_000_000);
        assert!((difftime64(now, now - 60) - 60.0).abs() < 1e-9);
    }
}
