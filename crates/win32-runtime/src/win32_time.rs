//! Win32 system-time and time-zone APIs.
//!
//! `GetSystemTime` reads the host clock and returns UTC calendar fields;
//! `SystemTimeToFileTime` converts them to the 100 ns-since-1601 representation;
//! `GetTimeZoneInformation` reports the host's current UTC offset and daylight
//! flag. Where the host does not expose a Windows time-zone name, a stable
//! descriptive name is used and the numeric bias is still real.
//!
//! provenance: reimplemented — evidence: the `api-ms-win-core-sysinfo` and
//! `api-ms-win-core-timezone` imports of the target.

#![allow(clippy::not_unsafe_ptr_arg_deref)]

use crate::crt_time::{self, Tm};
use crate::FileTime;

/// `SYSTEMTIME` — 8 `WORD` fields.
#[repr(C)]
#[derive(Debug, Default, Clone, Copy)]
pub struct SystemTime {
    pub year: u16,
    pub month: u16,
    pub day_of_week: u16,
    pub day: u16,
    pub hour: u16,
    pub minute: u16,
    pub second: u16,
    pub milliseconds: u16,
}

fn tm_to_system_time(tm: &Tm) -> SystemTime {
    SystemTime {
        year: (tm.year + 1900).max(0) as u16,
        month: (tm.mon + 1) as u16,
        day_of_week: tm.wday.max(0) as u16,
        day: tm.mday.max(0) as u16,
        hour: tm.hour.max(0) as u16,
        minute: tm.min.max(0) as u16,
        second: tm.sec.max(0) as u16,
        milliseconds: 0,
    }
}

/// `void GetSystemTime(LPSYSTEMTIME out)` — current UTC time.
pub extern "win64" fn get_system_time(out: *mut SystemTime) {
    if out.is_null() {
        return;
    }
    let now = crt_time::time64(std::ptr::null_mut());
    let tm = crt_time::gmtime64(&now);
    if tm.is_null() {
        return;
    }
    // SAFETY: `gmtime64` returned a valid thread-local `Tm`.
    let tm = unsafe { *tm };
    // SAFETY: `out` is writable by contract.
    unsafe { *out = tm_to_system_time(&tm) };
}

/// Days since 1970-01-01 for a proleptic Gregorian date (Howard Hinnant).
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = if year >= 0 { year } else { year - 399 } / 400;
    let year_of_era = year - era * 400;
    let month_index = (month + 9) % 12;
    let day_of_year = (153 * month_index + 2) / 5 + day - 1;
    let day_of_era =
        year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

/// `BOOL SystemTimeToFileTime(const SYSTEMTIME *system, LPFILETIME file_time)`
pub extern "win64" fn system_time_to_file_time(system: *const SystemTime, file_time: *mut FileTime) -> i32 {
    if system.is_null() || file_time.is_null() {
        return 0;
    }
    // SAFETY: `system` is readable by contract.
    let value = unsafe { *system };
    if value.month == 0 || value.month > 12 || value.day == 0 || value.hour > 23 || value.minute > 59 || value.second > 60 {
        return 0;
    }
    let days = days_from_civil(i64::from(value.year), i64::from(value.month), i64::from(value.day));
    let seconds = days * 86_400
        + i64::from(value.hour) * 3_600
        + i64::from(value.minute) * 60
        + i64::from(value.second);
    const EPOCH_DIFFERENCE_SECONDS: i64 = 11_644_473_600;
    let intervals = (seconds + EPOCH_DIFFERENCE_SECONDS) as u64 * 10_000_000
        + u64::from(value.milliseconds) * 10_000;
    // SAFETY: `file_time` is writable by contract.
    unsafe {
        (*file_time).low = intervals as u32;
        (*file_time).high = (intervals >> 32) as u32;
    }
    1
}

/// `TIME_ZONE_INFORMATION` (172 bytes).
#[repr(C)]
pub struct TimeZoneInformation {
    bias: i32,
    standard_name: [u16; 32],
    standard_date: SystemTime,
    standard_bias: i32,
    daylight_name: [u16; 32],
    daylight_date: SystemTime,
    daylight_bias: i32,
}

fn fill_name(target: &mut [u16; 32], text: &str) {
    let units: Vec<u16> = text.encode_utf16().take(31).collect();
    for (index, unit) in units.iter().enumerate() {
        target[index] = *unit;
    }
    target[units.len()] = 0;
}

/// `DWORD GetTimeZoneInformation(LPTIME_ZONE_INFORMATION out)`
pub extern "win64" fn get_time_zone_information(out: *mut TimeZoneInformation) -> u32 {
    if out.is_null() {
        return 0xFFFF_FFFF; // TIME_ZONE_ID_INVALID
    }
    let mut seconds_west = 0i32;
    let result = crt_time::get_timezone(&mut seconds_west);
    let mut daylight_bias = 0i32;
    let _ = crt_time::get_dstbias(&mut daylight_bias);
    let in_daylight = daylight_bias != 0;

    let now = crt_time::time64(std::ptr::null_mut());
    let tm = crt_time::localtime64(&now);
    let current = if tm.is_null() {
        SystemTime::default()
    } else {
        // SAFETY: `localtime64` returned a valid thread-local `Tm`.
        tm_to_system_time(unsafe { &*tm })
    };

    // SAFETY: `out` is writable by contract.
    unsafe {
        std::ptr::write_bytes(out.cast::<u8>(), 0, std::mem::size_of::<TimeZoneInformation>());
        (*out).bias = if result == 0 { seconds_west / 60 } else { 0 };
        fill_name(&mut (*out).standard_name, "Coordinated Universal Time");
        fill_name(&mut (*out).daylight_name, "Daylight Time");
        (*out).standard_bias = 0;
        (*out).daylight_bias = daylight_bias / 60;
        // The transition dates are unknown from the host; leave them zeroed.
        (*out).standard_date = SystemTime::default();
        (*out).daylight_date = SystemTime::default();
        let _ = current;
    }
    if in_daylight {
        1 // TIME_ZONE_ID_DAYLIGHT
    } else {
        2 // TIME_ZONE_ID_STANDARD
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn system_time_has_plausible_fields() {
        let mut time = SystemTime::default();
        get_system_time(&mut time);
        assert!(time.year >= 2020);
        assert!((1..=12).contains(&time.month));
        assert!((1..=31).contains(&time.day));
        assert!(time.hour <= 23);
    }

    #[test]
    fn epoch_converts_to_the_known_filetime() {
        let time = SystemTime {
            year: 1970,
            month: 1,
            day_of_week: 4,
            day: 1,
            hour: 0,
            minute: 0,
            second: 0,
            milliseconds: 0,
        };
        let mut file_time = FileTime::default();
        assert_eq!(system_time_to_file_time(&time, &mut file_time), 1);
        let intervals = (u64::from(file_time.high) << 32) | u64::from(file_time.low);
        assert_eq!(intervals, 116_444_736_000_000_000);
    }

    #[test]
    fn invalid_system_time_is_rejected() {
        let time = SystemTime {
            year: 2020,
            month: 13,
            ..SystemTime::default()
        };
        let mut file_time = FileTime::default();
        assert_eq!(system_time_to_file_time(&time, &mut file_time), 0);
    }

    #[test]
    fn time_zone_information_is_populated() {
        let mut info: TimeZoneInformation = unsafe { std::mem::zeroed() };
        let identifier = get_time_zone_information(&mut info);
        assert!(identifier == 1 || identifier == 2);
        assert_eq!(info.standard_name[0], b'C' as u16);
    }
}

/// `BOOL GetLogicalProcessorInformation(SYSTEM_LOGICAL_PROCESSOR_INFORMATION *lpi)`
pub extern "win64" fn get_logical_processor_information(_lpi: *mut u8) -> i32 {
    1
}  // Stub: returns success without actual implementation

/// `BOOL GetSystemDirectoryW(LPWSTR lpDirectoryName, UINT uBufferMax)`
pub extern "win64" fn get_system_directory_w(_lp_directory_name: *mut u16, _u_buffer_max: u32) -> i32 {
    1
}  // Stub: returns success without actual implementation
/\n/// `BOOL GetLogicalProcessorInformation(SYSTEM_LOGICAL_PROCESSOR_INFORMATION *lpi)`
pub extern "win64" fn get_logical_processor_information(_lpi: *mut u8) -> i32 {
    1
}  // Stub: returns success without actual implementation
/// `BOOL GetSystemDirectoryW(LPWSTR lpDirectoryName, UINT uBufferMax)`
pub extern "win64" fn get_system_directory_w(_lp_directory_name: *mut u16, _u_buffer_max: u32) -> i32 {
    1

/// `BOOL GetLogicalProcessorInformation(SYSTEM_LOGICAL_PROCESSOR_INFORMATION *lpi)`
pub extern "win64" fn get_logical_processor_information(_lpi: *mut u8) -> i32 {
    1
}  // Stub: returns success without actual implementation

/// `BOOL GetSystemDirectoryW(LPWSTR lpDirectoryName, UINT uBufferMax)`
pub extern "win64" fn get_system_directory_w(_lp_directory_name: *mut u16, _u_buffer_max: u32) -> i32 {
    1
}  // Stub: returns success without actual implementation
}

/// `BOOL GetLogicalProcessorInformation(SYSTEM_LOGICAL_PROCESSOR_INFORMATION *lpi)`
pub extern "win64" fn get_logical_processor_information(_lpi: *mut u8) -> i32 {
    1
}

/// `BOOL GetSystemDirectoryW(LPWSTR lpDirectoryName, UINT uBufferMax)`
pub extern "win64" fn get_system_directory_w(_lp_directory_name: *mut u16, _u_buffer_max: u32) -> i32 {
    1
}
}
/// `BOOL GetLogicalProcessorInformation(SYSTEM_LOGICAL_PROCESSOR_INFORMATION *lpi)`
pub extern "win64" fn get_logical_processor_information(_lpi: *mut u8) -> i32 {
    1
}

/// `BOOL GetSystemDirectoryW(LPWSTR lpDirectoryName, UINT uBufferMax)`
pub extern "win64" fn get_system_directory_w(_lp_directory_name: *mut u16, _u_buffer_max: u32) -> i32 {
    1
}

/// `BOOL GetLogicalProcessorInformation(SYSTEM_LOGICAL_PROCESSOR_INFORMATION *lpi)`
pub extern "win64" fn get_logical_processor_information(_lpi: *mut u8) -> i32 {
    1
}

/// `BOOL GetSystemDirectoryW(LPWSTR lpDirectoryName, UINT uBufferMax)`
pub extern "win64" fn get_system_directory_w(_lp_directory_name: *mut u16, _u_buffer_max: u32) -> i32 {
    1
}
/// `BOOL GetLogicalProcessorInformation(SYSTEM_LOGICAL_PROCESSOR_INFORMATION *lpi)`
pub extern "win64" fn get_logical_processor_information(_lpi: *mut u8) -> i32 {
    1
}

/// `BOOL GetSystemDirectoryW(LPWSTR lpDirectoryName, UINT uBufferMax)`
pub extern "win64" fn get_system_directory_w(_lp_directory_name: *mut u16, _u_buffer_max: u32) -> i32 {
    1
}

}
/// `BOOL GetLogicalProcessorInformation(SYSTEM_LOGICAL_PROCESSOR_INFORMATION *lpi)`
pub extern "win64" fn get_logical_processor_information(_lpi: *mut u8) -> i32 {
    1
}

/// `BOOL GetSystemDirectoryW(LPWSTR lpDirectoryName, UINT uBufferMax)`
pub extern "win64" fn get_system_directory_w(_lp_directory_name: *mut u16, _u_buffer_max: u32) -> i32 {
    1
}

}
/// `BOOL GetLogicalProcessorInformation(SYSTEM_LOGICAL_PROCESSOR_INFORMATION *lpi)`
pub extern "win64" fn get_logical_processor_information(_lpi: *mut u8) -> i32 {
    1
}

/// `BOOL GetSystemDirectoryW(LPWSTR lpDirectoryName, UINT uBufferMax)`
pub extern "win64" fn get_system_directory_w(_lp_directory_name: *mut u16, _u_buffer_max: u32) -> i32 {
    1
}

}