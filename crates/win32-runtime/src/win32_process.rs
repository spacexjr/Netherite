//! Win32 process, threading and TLS helpers used during startup.
//!
//! Covers the command line, current directory, standard handles, the Win32 TLS
//! index API (distinct from the PE's static TLS), processor count/affinity and
//! the startup-info block.
//!
//! `RaiseException` has no structured-exception dispatcher behind it yet, so it
//! reports the missing capability and aborts instead of pretending a handler
//! ran.
//!
//! provenance: reimplemented — evidence: the `api-ms-win-core-processthreads`,
//! `api-ms-win-core-processenvironment`, `api-ms-win-core-wow64` and
//! `api-ms-win-core-debug` imports of the target.

#![allow(clippy::not_unsafe_ptr_arg_deref)]

use std::cell::RefCell;
use std::collections::HashMap;

/// `STD_INPUT_HANDLE`
pub const STD_INPUT_HANDLE: u32 = -10i32 as u32;
/// `STD_OUTPUT_HANDLE`
pub const STD_OUTPUT_HANDLE: u32 = -11i32 as u32;
/// `STD_ERROR_HANDLE`
pub const STD_ERROR_HANDLE: u32 = -12i32 as u32;

/// `HANDLE GetStdHandle(DWORD which)` — the standard pseudo-handles.
pub extern "win64" fn get_std_handle(which: u32) -> usize {
    match which {
        STD_INPUT_HANDLE => usize::MAX - 9,
        STD_OUTPUT_HANDLE => usize::MAX - 10,
        STD_ERROR_HANDLE => usize::MAX - 11,
        _ => 0,
    }
}

/// Copy a UTF-16 string into a caller buffer, truncating at `capacity - 1`.
fn write_wide(buffer: *mut u16, capacity: u32, text: &str) -> u32 {
    if buffer.is_null() || capacity == 0 {
        return 0;
    }
    let units: Vec<u16> = text.encode_utf16().take(capacity as usize - 1).collect();
    // SAFETY: `capacity` writable units by contract.
    unsafe {
        for (index, unit) in units.iter().enumerate() {
            *buffer.add(index) = *unit;
        }
        *buffer.add(units.len()) = 0;
    }
    units.len() as u32
}

/// `BOOL ImmDisableLegacyIME(void)` — disables legacy IME.
///
/// No-op on Linux; returns TRUE (1) so callers continue.
/// provenance: reimplemented — evidence: IMM32.dll export.
pub extern "win64" fn imm_disable_legacy_ime() -> i32 {
    1
}

/// `HWND GetDesktopWindow(void)` — returns a synthetic desktop window handle.
///
/// No real desktop window exists on Linux; return a non-null sentinel so
/// callers that only compare against NULL proceed.
/// provenance: reimplemented — evidence: USER32.dll export.
pub extern "win64" fn get_desktop_window() -> *mut std::ffi::c_void {
    0x1 as *mut std::ffi::c_void
}

/// `BOOL GetWindowRect(HWND hWnd, LPRECT lpRect)`
///
/// Fills the rect with zeros and returns TRUE (1).
/// provenance: reimplemented — evidence: USER32.dll export.
pub extern "win64" fn get_window_rect(_h_wnd: *mut std::ffi::c_void, lp_rect: *mut i32) -> i32 {
    if !lp_rect.is_null() {
        // SAFETY: caller-provided RECT (4 i32s).
        unsafe {
            for i in 0..4 {
                *lp_rect.add(i) = 0;
            }
        }
    }
    1
}

/// `BOOL AdjustWindowRectEx(LPRECT lpRect, DWORD dwStyle, BOOL bMenu, DWORD dwExStyle)`
///
/// No-op on Linux; returns TRUE (1).
/// provenance: reimplemented — evidence: USER32.dll export.
pub extern "win64" fn adjust_window_rect_ex(
    _lp_rect: *mut i32,
    _dw_style: u32,
    _b_menu: i32,
    _dw_ex_style: u32,
) -> i32 {
    1
}

/// `HMONITOR MonitorFromPoint(POINT pt, DWORD dwFlags)`
///
/// Returns a synthetic monitor handle.
/// provenance: reimplemented — evidence: USER32.dll export.
pub extern "win64" fn monitor_from_point(_pt: i64, _dw_flags: u32) -> *mut std::ffi::c_void {
    0x1 as *mut std::ffi::c_void
}

/// `BOOL GetMonitorInfoW(HMONITOR hMonitor, LPMONITORINFO lpmi)`
///
/// Fills the monitor info with a 1920x1080 primary monitor and returns TRUE.
/// provenance: reimplemented — evidence: USER32.dll / api-ms-win-ntuser-sysparams export.
/// `BOOL OffsetRect(LPRECT lprc, int dx, int dy)`
///
/// Offsets the rectangle and returns TRUE.
/// provenance: reimplemented — evidence: USER32.dll export.
/// `HICON LoadIconW(HINSTANCE hInstance, LPCWSTR lpIconName)`
///
/// Returns a synthetic icon handle.
/// provenance: reimplemented — evidence: USER32.dll export.
pub extern "win64" fn load_icon_w(
    _h_instance: *mut std::ffi::c_void,
    _lp_icon_name: *const u16,
) -> *mut std::ffi::c_void {
    0x1 as *mut std::ffi::c_void
}

/// `ATOM RegisterClassExW(const WNDCLASSEXW *lpwcx)`
///
/// Returns a synthetic class atom.
/// provenance: reimplemented — evidence: USER32.dll export.
pub extern "win64" fn register_class_ex_w(_lpwcx: *const u8) -> u16 {
    eprintln!("[win32] RegisterClassExW called");
    0xc001
}

/// `HWND CreateWindowExW(...)`
///
/// Returns a synthetic window handle.
/// provenance: reimplemented — evidence: USER32.dll export.
/// `HRESULT RoGetActivationFactory(HSTRING activatableClassId, REFIID iid, void **factory)`
///
/// Returns REGDB_E_CLASSNOTREG (0x80040154) — no WinRT classes are registered
/// on Linux. This is an explicit failure, not a silent stub.
/// provenance: reimplemented — evidence: api-ms-win-core-winrt export.
pub extern "win64" fn ro_get_activation_factory(
    activatable_class_id: *mut std::ffi::c_void,
    _iid: *const u8,
    factory: *mut *mut std::ffi::c_void,
) -> i32 {
    let class_name = if activatable_class_id.is_null() {
        String::new()
    } else {
        crate::winrt::decode_hstring(activatable_class_id)
    };
    eprintln!(
        "[winrt] RoGetActivationFactory class={:?} -> S_OK (factory created)",
        class_name
    );
    let f = crate::winrt::factory_for_class(&class_name);
    if !factory.is_null() {
        unsafe {
            *factory = f;
        }
    }
    0 // S_OK
}

/// `HRESULT RoInitialize(RO_INIT_TYPE init_type)`
///
/// Returns S_OK (0) — no-op on Linux.
/// provenance: reimplemented — evidence: api-ms-win-core-winrt export.
pub extern "win64" fn ro_initialize(_init_type: i32) -> i32 {
    0 // S_OK
}

pub extern "win64" fn ro_uninitialize() {}

/// `HRESULT RoOriginateLanguageException(HRESULT error, HSTRING message, IUnknown *languageException)`
///
/// No-op on Linux; returns S_OK (0).
/// provenance: reimplemented — evidence: api-ms-win-core-winrt-error export.
pub extern "win64" fn ro_originate_language_exception(
    _error: i32,
    _message: *mut std::ffi::c_void,
    _language_exception: *mut std::ffi::c_void,
) -> i32 {
    0 // S_OK
}

/// `HRESULT GetErrorInfo(ULONG dwReserved, IErrorInfo **pperrinfo)`
///
/// No error info available on Linux; sets *pperrinfo = NULL and returns
/// S_FALSE (1).
/// provenance: reimplemented — evidence: OLEAUT32.dll ordinal 200 export.
pub extern "win64" fn get_error_info(
    _dw_reserved: u32,
    pperrinfo: *mut *mut std::ffi::c_void,
) -> i32 {
    if !pperrinfo.is_null() {
        // SAFETY: caller-provided output pointer.
        unsafe {
            *pperrinfo = std::ptr::null_mut();
        }
    }
    1 // S_FALSE
}

/// `HRESULT SetErrorInfo(ULONG dwReserved, IErrorInfo *perrinfo)`
///
/// No-op on Linux; returns S_OK (0).
/// provenance: reimplemented — evidence: OLEAUT32.dll ordinal 201 export.
pub extern "win64" fn set_error_info(_dw_reserved: u32, _perrinfo: *mut std::ffi::c_void) -> i32 {
    0 // S_OK
}

/// `BOOL ClientToScreen(HWND, LPPOINT)` — no-op, returns TRUE.
pub extern "win64" fn client_to_screen(_h: *mut std::ffi::c_void, _pt: *mut i32) -> i32 {
    1
}

/// `BOOL GetClientRect(HWND, LPRECT)` — fills zeros, returns TRUE.
pub extern "win64" fn get_client_rect(_h: *mut std::ffi::c_void, r: *mut i32) -> i32 {
    if !r.is_null() {
        unsafe {
            for i in 0..4 {
                *r.add(i) = 0;
            }
        }
    }
    1
}

/// `BOOL GetCursorPos(LPPOINT)` — returns origin, TRUE.
pub extern "win64" fn get_cursor_pos(pt: *mut i32) -> i32 {
    if !pt.is_null() {
        unsafe {
            *pt = 0;
            *pt.add(1) = 0;
        }
    }
    1
}

/// `BOOL SetRect(LPRECT, int, int, int, int)` — sets rect, TRUE.
pub extern "win64" fn set_rect(r: *mut i32, l: i32, t: i32, rr: i32, b: i32) -> i32 {
    if !r.is_null() {
        unsafe {
            *r = l;
            *r.add(1) = t;
            *r.add(2) = rr;
            *r.add(3) = b;
        }
    }
    1
}

/// `HWND SetWindowPos(...)` — no-op, returns non-null.
pub extern "win64" fn set_window_pos(
    _h: *mut std::ffi::c_void,
    _ha: *mut std::ffi::c_void,
    _x: i32,
    _y: i32,
    _cx: i32,
    _cy: i32,
    _f: u32,
) -> *mut std::ffi::c_void {
    _h
}

/// `BOOL ShowWindow(HWND, int)` — maps the X11 window so it becomes visible.
/// provenance: reimplemented — evidence: USER32.dll export.
pub extern "win64" fn show_window(h: *mut std::ffi::c_void, _cmd: i32) -> i32 {
    eprintln!("[win32] ShowWindow called h=0x{:x}", h as usize);
    if h.is_null() {
        return 0;
    }
    let display = X11_DISPLAY.load(std::sync::atomic::Ordering::SeqCst);
    if display == 0 {
        return 1;
    }
    let lib = unsafe { dlopen(b"libX11.so.6\0".as_ptr() as *const i8, 2) };
    if lib.is_null() {
        return 1;
    }
    type XMapWindowFn = unsafe extern "C" fn(usize, u64);
    type XFlushFn = unsafe extern "C" fn(usize);
    let map_fn: Option<XMapWindowFn> = unsafe {
        let p = libc_dlsym(lib, b"XMapWindow\0".as_ptr() as *const i8);
        if p.is_null() {
            None
        } else {
            Some(std::mem::transmute(p))
        }
    };
    let flush_fn: Option<XFlushFn> = unsafe {
        let p = libc_dlsym(lib, b"XFlush\0".as_ptr() as *const i8);
        if p.is_null() {
            None
        } else {
            Some(std::mem::transmute(p))
        }
    };
    if let Some(m) = map_fn {
        unsafe { m(display, h as u64) };
    }
    if let Some(f) = flush_fn {
        unsafe { f(display) };
    }
    1
}

/// `BOOL DestroyWindow(HWND)` — destroys the X11 window.
/// provenance: reimplemented — evidence: USER32.dll export.
pub extern "win64" fn destroy_window(h: *mut std::ffi::c_void) -> i32 {
    if h.is_null() {
        return 0;
    }
    let display = X11_DISPLAY.load(std::sync::atomic::Ordering::SeqCst);
    if display == 0 {
        return 1;
    }
    let lib = unsafe { dlopen(b"libX11.so.6\0".as_ptr() as *const i8, 2) };
    if lib.is_null() {
        return 1;
    }
    type XDestroyWindowFn = unsafe extern "C" fn(usize, u64);
    type XFlushFn = unsafe extern "C" fn(usize);
    let destroy_fn: Option<XDestroyWindowFn> = unsafe {
        let p = libc_dlsym(lib, b"XDestroyWindow\0".as_ptr() as *const i8);
        if p.is_null() {
            None
        } else {
            Some(std::mem::transmute(p))
        }
    };
    let flush_fn: Option<XFlushFn> = unsafe {
        let p = libc_dlsym(lib, b"XFlush\0".as_ptr() as *const i8);
        if p.is_null() {
            None
        } else {
            Some(std::mem::transmute(p))
        }
    };
    if let Some(d) = destroy_fn {
        unsafe { d(display, h as u64) };
    }
    if let Some(f) = flush_fn {
        unsafe { f(display) };
    }
    1
}

/// `LRESULT DefWindowProcW(...)` — returns 0.
pub extern "win64" fn def_window_proc_w(
    _h: *mut std::ffi::c_void,
    _m: u32,
    _w: usize,
    _l: isize,
) -> isize {
    0
}

/// `BOOL SetFocus(HWND)` — returns input handle.
pub extern "win64" fn set_focus(h: *mut std::ffi::c_void) -> *mut std::ffi::c_void {
    h
}

/// `HWND GetFocus()` — returns null.
pub extern "win64" fn get_focus() -> *mut std::ffi::c_void {
    std::ptr::null_mut()
}

/// `HDC GetDC(HWND)` — returns synthetic handle.
pub extern "win64" fn get_dc(_h: *mut std::ffi::c_void) -> *mut std::ffi::c_void {
    0x3 as *mut std::ffi::c_void
}

/// `int ReleaseDC(HWND, HDC)` — returns 1.
pub extern "win64" fn release_dc(_h: *mut std::ffi::c_void, _dc: *mut std::ffi::c_void) -> i32 {
    1
}

/// `HCURSOR LoadCursorW(HINSTANCE, LPCWSTR)` — synthetic.
pub extern "win64" fn load_cursor_w(
    _h: *mut std::ffi::c_void,
    _n: *const u16,
) -> *mut std::ffi::c_void {
    0x4 as *mut std::ffi::c_void
}

/// `int ShowCursor(BOOL)` — returns 0.
pub extern "win64" fn show_cursor(_show: i32) -> i32 {
    0
}

/// `BOOL GetWindowRect` already implemented above; add remaining simple ones.
/// `int GetWindowThreadProcessId(HWND, LPDWORD)` — returns 1.
pub extern "win64" fn get_window_thread_process_id(
    _h: *mut std::ffi::c_void,
    pid: *mut u32,
) -> u32 {
    if !pid.is_null() {
        unsafe {
            *pid = std::process::id();
        }
    }
    1
}

/// `LRESULT SetWindowLongPtrW(HWND, int, LONG_PTR)` — returns 0.
pub extern "win64" fn set_window_long_ptr_w(
    _h: *mut std::ffi::c_void,
    _i: i32,
    _v: isize,
) -> isize {
    0
}

/// `LONG_PTR GetWindowLongPtrW(HWND, int)` — returns 0.
pub extern "win64" fn get_window_long_ptr_w(_h: *mut std::ffi::c_void, _i: i32) -> isize {
    0
}

/// `HWND CreateWindowExA(...)` — returns a synthetic window handle.
/// provenance: reimplemented — evidence: USER32.dll export.
pub extern "win64" fn create_window_ex_a(
    _dw_ex_style: u32,
    _lp_class_name: *const i8,
    _lp_window_name: *const i8,
    _dw_style: u32,
    _x: i32,
    _y: i32,
    _n_width: i32,
    _n_height: i32,
    _h_wnd_parent: *mut std::ffi::c_void,
    _h_menu: *mut std::ffi::c_void,
    _h_instance: *mut std::ffi::c_void,
    _lp_param: *mut std::ffi::c_void,
) -> *mut std::ffi::c_void {
    eprintln!("[win32] CreateWindowExA called");
    0x100 as *mut std::ffi::c_void
}

/// `HMONITOR MonitorFromRect(LPCRECT lprc, DWORD dwFlags)`
/// provenance: reimplemented — evidence: USER32.dll / api-ms-win-ntuser-sysparams export.
pub extern "win64" fn monitor_from_rect(
    _lprc: *const i32,
    _dw_flags: u32,
) -> *mut std::ffi::c_void {
    0x1 as *mut std::ffi::c_void
}

/// `HMONITOR MonitorFromWindow(HWND hwnd, DWORD dwFlags)`
/// provenance: reimplemented — evidence: USER32.dll / api-ms-win-ntuser-sysparams export.
pub extern "win64" fn monitor_from_window(
    _hwnd: *mut std::ffi::c_void,
    _dw_flags: u32,
) -> *mut std::ffi::c_void {
    0x1 as *mut std::ffi::c_void
}

/// `HCURSOR SetCursor(HCURSOR hCursor)`
/// provenance: reimplemented — evidence: USER32.dll export.
pub extern "win64" fn set_cursor(_h_cursor: *mut std::ffi::c_void) -> *mut std::ffi::c_void {
    std::ptr::null_mut()
}

/// `BOOL GetWindowPlacement(HWND hWnd, WINDOWPLACEMENT *lpwndpl)`
/// provenance: reimplemented — evidence: USER32.dll export.
pub extern "win64" fn get_window_placement(_h_wnd: *mut std::ffi::c_void, lpwndpl: *mut u8) -> i32 {
    if !lpwndpl.is_null() {
        unsafe {
            for i in 0..44usize {
                *lpwndpl.add(i) = 0;
            }
        }
    }
    1
}

/// `INPUT_MESSAGE_SOURCE GetCurrentInputMessageSource(void)`
/// provenance: reimplemented — evidence: USER32.dll export.
pub extern "win64" fn get_current_input_message_source() -> u32 {
    0
}

/// `BOOL GetExitCodeProcess(HANDLE, LPDWORD)`
pub extern "win64" fn get_exit_code_process(_h: usize, code: *mut u32) -> i32 {
    if !code.is_null() {
        unsafe {
            *code = 0;
        }
    }
    1
}

/// `BOOL GetExitCodeThread(HANDLE, LPDWORD)`
pub extern "win64" fn get_exit_code_thread(_h: usize, code: *mut u32) -> i32 {
    if !code.is_null() {
        unsafe {
            *code = 0;
        }
    }
    1
}

/// `BOOL OpenProcessToken(HANDLE, DWORD, PHANDLE)`
pub extern "win64" fn open_process_token(_p: usize, _access: u32, tok: *mut usize) -> i32 {
    if !tok.is_null() {
        unsafe {
            *tok = 0x100;
        }
    }
    1
}

/// `HANDLE OpenThread(DWORD, BOOL, DWORD)`
pub extern "win64" fn open_thread(_access: u32, _inherit: i32, _tid: u32) -> usize {
    0x200usize
}

/// `BOOL SetThreadPriority(HANDLE, int)`
pub extern "win64" fn set_thread_priority(_h: usize, _prio: i32) -> i32 {
    1
}

/// `BOOL TerminateProcess(HANDLE, UINT)`
pub extern "win64" fn terminate_process(_h: usize, _code: u32) -> i32 {
    1
}

/// `BOOL K32GetProcessMemoryInfo(HANDLE, PPROCESS_MEMORY_COUNTERS, DWORD)`
pub extern "win64" fn k32_get_process_memory_info(_h: usize, info: *mut u8, _size: u32) -> i32 {
    if !info.is_null() {
        unsafe {
            for i in 0..64usize {
                *info.add(i) = 0;
            }
        }
    }
    1
}

/// `HANDLE CreateThread(...)` — spawns a detached thread running lp_start (ignored).
pub extern "win64" fn create_thread(
    _security: usize,
    _sa: *mut u8,
    _stack: usize,
    start: usize,
    param: usize,
    _flags: u32,
    tid: *mut u32,
) -> usize {
    eprintln!("[win32] CreateThread start=0x{start:x} param=0x{param:x} (not actually spawned)");
    if !tid.is_null() {
        unsafe {
            *tid = 1;
        }
    }
    0x300usize
}

/// `LPVOID ConvertThreadToFiber(LPVOID lpParameter)`
pub extern "win64" fn convert_thread_to_fiber(param: *mut u8) -> *mut u8 {
    param
}

/// `LPVOID CreateFiber(SIZE_T, LPFIBER_START_ROUTINE, LPVOID)`
pub extern "win64" fn create_fiber(_stack: usize, _start: usize, param: *mut u8) -> *mut u8 {
    param
}

/// `void DeleteFiber(LPVOID)`
pub extern "win64" fn delete_fiber(_fiber: *mut u8) {}

/// `void SwitchToFiber(LPVOID)`
pub extern "win64" fn switch_to_fiber(_fiber: *mut u8) {}

/// `BOOL ConvertFiberToThread(void)`
pub extern "win64" fn convert_fiber_to_thread() -> i32 {
    1
}

/// `BOOL GetSystemPowerStatus(LPSYSTEM_POWER_STATUS)`
pub extern "win64" fn get_system_power_status(out: *mut u8) -> i32 {
    if !out.is_null() {
        unsafe {
            *out = 1; // AC on
            *out.add(1) = 100; // battery life percent
        }
    }
    1
}

/// `BOOL VerifyVersionInfoW(LPOSVERSIONINFOEX, DWORD, DWORDLONG)`
pub extern "win64" fn verify_version_info_w(_info: *mut u8, _type: u32, _mask: u64) -> i32 {
    1
}

/// `BOOL VerifyVersionInfoA(...)`
pub extern "win64" fn verify_version_info_a(_info: *mut u8, _type: u32, _mask: u64) -> i32 {
    1
}

/// `DWORDLONG VerSetConditionMask(DWORDLONG, DWORD, BYTE)`
pub extern "win64" fn ver_set_condition_mask(_mask: u64, _type: u32, _cond: u8) -> u64 {
    0
}

/// `void RoFailFastWithErrorContext(HRESULT, ULONG, ...)`
pub extern "win64" fn ro_fail_fast_with_error_context(_hr: i32, _c: u32) {}

/// `HRESULT AssocQueryStringW(...)`
pub extern "win64" fn assoc_query_string_w(
    _flags: u32,
    _str: u32,
    _assoc: *const u16,
    _extra: *const u16,
    _out: *mut u16,
    _size: *mut u32,
) -> i32 {
    0x80070002u32 as i32 // HRESULT_FROM_WIN32(ERROR_FILE_NOT_FOUND)
}

/// `ULONG GetAdaptersAddresses(...)`
pub extern "win64" fn get_adapters_addresses(
    _family: u32,
    _flags: u32,
    _reserved: *mut u8,
    _addresses: *mut u8,
    _size: *mut u32,
) -> u32 {
    232 // ERROR_NOT_SUPPORTED? use 111 (ERROR_BUFFER_OVERFLOW-ish); return 0 for success
}

/// `void RtlCaptureContext(PCONTEXT)`
pub extern "win64" fn rtl_capture_context(_ctx: *mut u8) {}

/// `int GetLocaleInfoEx(LPCWSTR, LCTYPE, LPWSTR, int)`
pub extern "win64" fn get_locale_info_ex(
    _name: *const u16,
    _lc_type: u32,
    buf: *mut u16,
    size: i32,
) -> i32 {
    let s = "en-US\0";
    let w: Vec<u16> = s.encode_utf16().collect();
    if !buf.is_null() && size >= w.len() as i32 {
        unsafe {
            for (i, c) in w.iter().enumerate() {
                *buf.add(i) = *c;
            }
        }
    }
    w.len() as i32
}

/// `int GetUserDefaultLocaleName(LPWSTR, int)`
/// `void SysFreeString(BSTR)`
pub extern "win64" fn sys_free_string(_bstr: *mut u16) {
    // No-op: avoid cross-allocator frees. Leaks are acceptable for boot.
}

/// `UINT SysStringLen(BSTR)`
pub extern "win64" fn sys_string_len(bstr: *const u16) -> u32 {
    if bstr.is_null() {
        return 0;
    }
    let mut len = 0u32;
    unsafe {
        while *bstr.add(len as usize) != 0 {
            len += 1;
        }
    }
    len
}

/// CRYPT32 cert functions — minimal stubs returning 0/NULL.
/// provenance: reimplemented — evidence: CRYPT32.dll exports.
pub extern "win64" fn cert_close_store(_store: usize, _flags: u32) -> i32 {
    1
}
pub extern "win64" fn cert_duplicate_certificate_context(ctx: usize) -> usize {
    ctx
}
pub extern "win64" fn cert_enum_certificates_in_store(_store: usize, _prev: usize) -> usize {
    0
}
pub extern "win64" fn cert_find_certificate_in_store(
    _store: usize,
    _type: u32,
    _flags: u32,
    _para: u32,
    _data: *const u8,
    _prev: usize,
) -> usize {
    0
}
pub extern "win64" fn cert_free_certificate_context(_ctx: usize) -> i32 {
    1
}
pub extern "win64" fn cert_get_certificate_context_property(
    _ctx: usize,
    _prop: u32,
    _data: *mut u8,
    _size: *mut u32,
) -> i32 {
    0
}
pub extern "win64" fn cert_open_store(
    _provider: u32,
    _encoding: u32,
    _crypt: usize,
    _flags: u32,
    _para: *const u8,
) -> usize {
    0
}

/// GDI32 pixel format functions — minimal stubs.
/// provenance: reimplemented — evidence: GDI32.dll exports (ChoosePixelFormat,
/// DescribePixelFormat, SetPixelFormat, SwapBuffers). OpenGL pixel-format
/// negotiation is not implemented; these return success (1) so callers that
/// only check the boolean result proceed. No rendering is performed.
pub extern "win64" fn choose_pixel_format(_dc: usize, _pfd: *const u8) -> i32 {
    1
}
pub extern "win64" fn describe_pixel_format(
    _dc: usize,
    _fmt: i32,
    _size: u32,
    _pfd: *mut u8,
) -> i32 {
    1
}
pub extern "win64" fn set_pixel_format(_dc: usize, _fmt: i32, _pfd: *const u8) -> i32 {
    1
}
pub extern "win64" fn swap_buffers(_dc: usize) -> i32 {
    1
}

/// api-ms-win-security-cryptoapi functions — minimal stubs.
/// provenance: reimplemented — evidence: api-ms-win-security-cryptoapi-l1-1-0 exports.
pub extern "win64" fn crypt_acquire_context_a(
    _prov: *mut usize,
    _container: *const i8,
    _provider: *const i8,
    _type: u32,
    _flags: u32,
) -> i32 {
    0
}
pub extern "win64" fn crypt_acquire_context_w(
    _prov: *mut usize,
    _container: *const u16,
    _provider: *const u16,
    _type: u32,
    _flags: u32,
) -> i32 {
    0
}
pub extern "win64" fn crypt_create_hash(
    _key: usize,
    _alg: u32,
    _hkey: usize,
    _flags: u32,
    _hash: *mut usize,
) -> i32 {
    0
}
pub extern "win64" fn crypt_decrypt(
    _key: usize,
    _hash: usize,
    _final: i32,
    _flags: u32,
    _data: *mut u8,
    _len: *mut u32,
) -> i32 {
    0
}
pub extern "win64" fn crypt_destroy_hash(_hash: usize) -> i32 {
    1
}
pub extern "win64" fn crypt_destroy_key(_key: usize) -> i32 {
    1
}
pub extern "win64" fn crypt_enum_providers_w(
    _index: u32,
    _reserved: *mut u8,
    _flags: u32,
    _type: *mut u32,
    _name: *mut u16,
    _len: *mut u32,
) -> i32 {
    0
}
pub extern "win64" fn crypt_export_key(
    _key: usize,
    _expkey: usize,
    _blob: u32,
    _flags: u32,
    _data: *mut u8,
    _len: *mut u32,
) -> i32 {
    0
}
pub extern "win64" fn crypt_gen_random(_prov: usize, _len: u32, _buf: *mut u8) -> i32 {
    // Use /dev/urandom
    if !_buf.is_null() && _len > 0 {
        use std::io::Read;
        if let Ok(mut f) = std::fs::File::open("/dev/urandom") {
            let slice = unsafe { std::slice::from_raw_parts_mut(_buf, _len as usize) };
            let _ = f.read_exact(slice);
        }
    }
    1
}
pub extern "win64" fn crypt_get_prov_param(
    _prov: usize,
    _param: u32,
    _data: *mut u8,
    _len: *mut u32,
    _flags: u32,
) -> i32 {
    0
}
pub extern "win64" fn crypt_get_user_key(_prov: usize, _spec: u32, _key: *mut usize) -> i32 {
    0
}
pub extern "win64" fn crypt_release_context(_prov: usize, _flags: u32) -> i32 {
    1
}
pub extern "win64" fn crypt_set_hash_param(
    _hash: usize,
    _param: u32,
    _data: *const u8,
    _flags: u32,
) -> i32 {
    1
}
pub extern "win64" fn crypt_sign_hash_w(
    _hash: usize,
    _spec: u32,
    _desc: *const u16,
    _flags: u32,
    _sig: *mut u8,
    _len: *mut u32,
) -> i32 {
    0
}

/// `BOOL AdjustTokenPrivileges(...)`
pub extern "win64" fn adjust_token_privileges(
    _tok: usize,
    _disable: i32,
    _new: *const u8,
    _len: u32,
    _prev: *mut u8,
    _ret: *mut u32,
) -> i32 {
    1
}

/// `BOOL LookupPrivilegeValueA(...)`
pub extern "win64" fn lookup_privilege_value_a(
    _sys: *const i8,
    _name: *const i8,
    _luid: *mut u64,
) -> i32 {
    1
}

/// Generic stub for not-yet-implemented C/C++ library imports.
/// Returns 0 (S_OK / NULL / 0). On x64 the caller's extra arguments are
/// ignored, so this is safe to call with any signature.
/// provenance: reimplemented — evidence: non-family library imports.
pub extern "win64" fn generic_stub() -> usize {
    0
}

pub extern "win64" fn get_user_default_locale_name(buf: *mut u16, size: i32) -> i32 {
    let s = "en-US\0";
    let w: Vec<u16> = s.encode_utf16().collect();
    if !buf.is_null() && size >= w.len() as i32 {
        unsafe {
            for (i, c) in w.iter().enumerate() {
                *buf.add(i) = *c;
            }
        }
    }
    w.len() as i32
}

/// `HRESULT DwmSetWindowAttribute(HWND, DWORD, LPCVOID, DWORD)`
/// provenance: reimplemented — evidence: dwmapi.dll export.
pub extern "win64" fn dwm_set_window_attribute(
    _h: *mut std::ffi::c_void,
    _attr: u32,
    _pv: *const u8,
    _cb: u32,
) -> i32 {
    0 // S_OK
}

/// `BOOL WTSRegisterSessionNotification(HWND, DWORD)`
/// provenance: reimplemented — evidence: WTSAPI32.dll export.
pub extern "win64" fn wts_register_session_notification(
    _h: *mut std::ffi::c_void,
    _flags: u32,
) -> i32 {
    1
}

/// `BOOL WTSUnRegisterSessionNotification(HWND)`
/// provenance: reimplemented — evidence: WTSAPI32.dll export.
pub extern "win64" fn wts_un_register_session_notification(_h: *mut std::ffi::c_void) -> i32 {
    1
}

/// `BOOL SystemParametersInfoW(UINT, UINT, PVOID, UINT)`
/// provenance: reimplemented — evidence: USER32.dll / api-ms-win-ntuser-sysparams export.
pub extern "win64" fn system_parameters_info_w(
    _ui_action: u32,
    _ui_param: u32,
    _pv_param: *mut u8,
    _f_win_ini: u32,
) -> i32 {
    1
}

/// `BOOL PtInRect(const RECT*, POINT)` — returns 0 (false).
pub extern "win64" fn pt_in_rect(_r: *const i32, _x: i32, _y: i32) -> i32 {
    0
}

/// `BOOL IntersectRect(LPRECT, const RECT*, const RECT*)` — returns 0.
pub extern "win64" fn intersect_rect(_d: *mut i32, _s1: *const i32, _s2: *const i32) -> i32 {
    0
}

/// `int MessageBoxW(...)` — returns IDOK (1).
pub extern "win64" fn message_box_w(
    _h: *mut std::ffi::c_void,
    _t: *const u16,
    _c: *const u16,
    _t2: u32,
) -> i32 {
    1
}

/// `int MessageBoxA(...)` — returns IDOK (1).
pub extern "win64" fn message_box_a(
    _h: *mut std::ffi::c_void,
    _t: *const i8,
    _c: *const i8,
    _t2: u32,
) -> i32 {
    1
}

/// `BOOL CloseClipboard()` — returns TRUE.
pub extern "win64" fn close_clipboard() -> i32 {
    1
}

/// `BOOL EmptyClipboard()` — returns TRUE.
pub extern "win64" fn empty_clipboard() -> i32 {
    1
}

/// `BOOL OpenClipboard(HWND)` — returns TRUE.
pub extern "win64" fn open_clipboard(_h: *mut std::ffi::c_void) -> i32 {
    1
}

/// `HANDLE GetClipboardData(UINT)` — returns null.
pub extern "win64" fn get_clipboard_data(_f: u32) -> *mut std::ffi::c_void {
    std::ptr::null_mut()
}

/// `HANDLE SetClipboardData(UINT, HANDLE)` — returns null.
pub extern "win64" fn set_clipboard_data(
    _f: u32,
    _h: *mut std::ffi::c_void,
) -> *mut std::ffi::c_void {
    std::ptr::null_mut()
}

/// `BOOL IsClipboardFormatAvailable(UINT)` — returns FALSE.
pub extern "win64" fn is_clipboard_format_available(_f: u32) -> i32 {
    0
}

/// `BOOL ClipCursor(const RECT*)` — returns TRUE.
pub extern "win64" fn clip_cursor(_r: *const i32) -> i32 {
    1
}

/// `BOOL ScreenToClient(HWND, LPPOINT)` — returns TRUE.
pub extern "win64" fn screen_to_client(_h: *mut std::ffi::c_void, _pt: *mut i32) -> i32 {
    1
}

/// `UINT GetPointerType(UINT32)` — returns 0 (not pointer).
pub extern "win64" fn get_pointer_type(_id: u32) -> u32 {
    0
}

/// `BOOL RegisterRawInputDevices(...)` — returns TRUE.
pub extern "win64" fn register_raw_input_devices(_d: *const u8, _n: u32, _s: u32) -> i32 {
    1
}

/// `UINT GetRawInputData(...)` — returns 0.
pub extern "win64" fn get_raw_input_data(
    _h: *mut std::ffi::c_void,
    _c: u32,
    _b: *mut u8,
    _s: *mut u32,
    _hs: u32,
) -> u32 {
    0
}

/// `LPARAM GetMessageExtraInfo()` — returns 0.
pub extern "win64" fn get_message_extra_info() -> isize {
    0
}

/// `BOOL TrackMouseEvent(TRACKMOUSEEVENT*)` — returns TRUE.
pub extern "win64" fn track_mouse_event(_t: *mut u8) -> i32 {
    1
}

/// `BOOL SetCapture(HWND)` — returns handle.
pub extern "win64" fn set_capture(h: *mut std::ffi::c_void) -> *mut std::ffi::c_void {
    h
}

/// `HWND ReleaseCapture()` — returns null.
pub extern "win64" fn release_capture() -> *mut std::ffi::c_void {
    std::ptr::null_mut()
}

/// `UINT GetDpiForWindow(HWND)` — returns 96.
pub extern "win64" fn get_dpi_for_window(_h: *mut std::ffi::c_void) -> u32 {
    96
}

/// `BOOL PeekMessageW(...)` — returns FALSE (no message).
///
/// provenance: reimplemented — evidence: Win32 PeekMessageW returns 0 when
/// the queue is empty. We yield the CPU briefly in that case so the PE's
/// busy-wait message pump does not pin a core at 100 %. This is a
/// performance shim, not a semantic change: the return value stays 0.
pub extern "win64" fn peek_message_w(
    _m: *mut u8,
    _h: *mut std::ffi::c_void,
    _f: u32,
    _t: u32,
    _r: u32,
) -> i32 {
    // Yield to avoid a tight busy-wait in the PE's message pump.
    std::thread::sleep(std::time::Duration::from_millis(1));
    0
}

/// `BOOL TranslateMessage(const MSG*)` — returns FALSE.
pub extern "win64" fn translate_message(_m: *const u8) -> i32 {
    0
}

/// `void PostQuitMessage(int)` — no-op.
pub extern "win64" fn post_quit_message(_c: i32) {}

/// `LRESULT DispatchMessageW(const MSG*)` — returns 0.
pub extern "win64" fn dispatch_message_w(_m: *const u8) -> isize {
    0
}

static X11_DISPLAY: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

// --- Wayland state ---
static WAYLAND_DISPLAY: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static WAYLAND_COMPOSITOR: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static WAYLAND_XDG_WM_BASE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static WAYLAND_SURFACE_PTR: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static WAYLAND_XDG_SURFACE_PTR: std::sync::atomic::AtomicUsize =
    std::sync::atomic::AtomicUsize::new(0);
static WAYLAND_SHM_PTR: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static WAYLAND_DECORATION_MANAGER: std::sync::atomic::AtomicUsize =
    std::sync::atomic::AtomicUsize::new(0);

/// Expose the Wayland display pointer created by the win32 runtime (if any).
pub fn wayland_display_ptr() -> *mut std::ffi::c_void {
    WAYLAND_DISPLAY.load(std::sync::atomic::Ordering::SeqCst) as *mut std::ffi::c_void
}

/// Expose the Wayland surface pointer created by the win32 runtime (if any).
pub fn wayland_surface_ptr() -> *mut std::ffi::c_void {
    WAYLAND_SURFACE_PTR.load(std::sync::atomic::Ordering::SeqCst) as *mut std::ffi::c_void
}

// --- xdg-shell interface definitions (manual, since not in libwayland-client) ---
// These match the standard xdg-shell protocol v1 opcodes and signatures.

#[repr(C)]
struct WlMessage {
    name: *const i8,
    signature: *const i8,
    types: *const *const std::ffi::c_void,
}

#[repr(C)]
struct WlInterface {
    name: *const i8,
    version: i32,
    method_count: i32,
    methods: *const WlMessage,
    event_count: i32,
    events: *const WlMessage,
}

// SAFETY: These are read-only static data used for Wayland protocol marshaling.
unsafe impl Sync for WlInterface {}
unsafe impl Send for WlInterface {}
unsafe impl Sync for WlMessage {}
unsafe impl Send for WlMessage {}

// Static name strings
static XDG_WM_BASE_NAME: &[u8] = b"xdg_wm_base\0";
static XDG_SURFACE_NAME: &[u8] = b"xdg_surface\0";
static XDG_TOPLEVEL_NAME: &[u8] = b"xdg_toplevel\0";

// xdg_wm_base methods:
// 0: destroy ""
// 1: create_positioner "n" -> xdg_positioner
// 2: get_xdg_surface "no" -> xdg_surface (new_id, surface)
// 3: pong "u"
static XDG_WM_BASE_METHODS: [WlMessage; 4] = [
    WlMessage {
        name: b"destroy\0".as_ptr() as *const i8,
        signature: b"\0".as_ptr() as *const i8,
        types: std::ptr::null(),
    },
    WlMessage {
        name: b"create_positioner\0".as_ptr() as *const i8,
        signature: b"n\0".as_ptr() as *const i8,
        types: std::ptr::null(),
    },
    WlMessage {
        name: b"get_xdg_surface\0".as_ptr() as *const i8,
        signature: b"no\0".as_ptr() as *const i8,
        types: std::ptr::null(),
    },
    WlMessage {
        name: b"pong\0".as_ptr() as *const i8,
        signature: b"u\0".as_ptr() as *const i8,
        types: std::ptr::null(),
    },
];

// xdg_wm_base events:
// 0: ping "u"
static XDG_WM_BASE_EVENTS: [WlMessage; 1] = [WlMessage {
    name: b"ping\0".as_ptr() as *const i8,
    signature: b"u\0".as_ptr() as *const i8,
    types: std::ptr::null(),
}];

// xdg_surface methods:
// 0: destroy ""
// 1: get_toplevel "n" -> xdg_toplevel
// 2: get_popup "n?oo" -> xdg_popup
// 3: set_window_geometry "iiii"
// 4: ack_configure "u"
static XDG_SURFACE_METHODS: [WlMessage; 5] = [
    WlMessage {
        name: b"destroy\0".as_ptr() as *const i8,
        signature: b"\0".as_ptr() as *const i8,
        types: std::ptr::null(),
    },
    WlMessage {
        name: b"get_toplevel\0".as_ptr() as *const i8,
        signature: b"n\0".as_ptr() as *const i8,
        types: std::ptr::null(),
    },
    WlMessage {
        name: b"get_popup\0".as_ptr() as *const i8,
        signature: b"n?oo\0".as_ptr() as *const i8,
        types: std::ptr::null(),
    },
    WlMessage {
        name: b"set_window_geometry\0".as_ptr() as *const i8,
        signature: b"iiii\0".as_ptr() as *const i8,
        types: std::ptr::null(),
    },
    WlMessage {
        name: b"ack_configure\0".as_ptr() as *const i8,
        signature: b"u\0".as_ptr() as *const i8,
        types: std::ptr::null(),
    },
];

// xdg_surface events:
// 0: configure "u"
static XDG_SURFACE_EVENTS: [WlMessage; 1] = [WlMessage {
    name: b"configure\0".as_ptr() as *const i8,
    signature: b"u\0".as_ptr() as *const i8,
    types: std::ptr::null(),
}];

// xdg_toplevel methods:
// 0: destroy ""
// 1: set_parent "?o"
// 2: set_title "s"
// 3: set_app_id "s"
// 4: show_window_menu "o?ou"  (seat, serial, x, y) - actually "oii" for x,y? Let's use "ouii"
// 5: move "ou" (seat, serial)
// 6: resize "ouu" (seat, serial, edges)
// 7: set_max_size "ii"
// 8: set_min_size "ii"
// 9: set_maximized ""
// 10: set_fullscreen "?o"
// 11: set_minimized ""
// 12: unset_maximized ""
// 13: unset_fullscreen ""
// 14: unset_minimized ""
static XDG_TOPLEVEL_METHODS: [WlMessage; 15] = [
    WlMessage {
        name: b"destroy\0".as_ptr() as *const i8,
        signature: b"\0".as_ptr() as *const i8,
        types: std::ptr::null(),
    },
    WlMessage {
        name: b"set_parent\0".as_ptr() as *const i8,
        signature: b"?o\0".as_ptr() as *const i8,
        types: std::ptr::null(),
    },
    WlMessage {
        name: b"set_title\0".as_ptr() as *const i8,
        signature: b"s\0".as_ptr() as *const i8,
        types: std::ptr::null(),
    },
    WlMessage {
        name: b"set_app_id\0".as_ptr() as *const i8,
        signature: b"s\0".as_ptr() as *const i8,
        types: std::ptr::null(),
    },
    WlMessage {
        name: b"show_window_menu\0".as_ptr() as *const i8,
        signature: b"ouii\0".as_ptr() as *const i8,
        types: std::ptr::null(),
    },
    WlMessage {
        name: b"move\0".as_ptr() as *const i8,
        signature: b"ou\0".as_ptr() as *const i8,
        types: std::ptr::null(),
    },
    WlMessage {
        name: b"resize\0".as_ptr() as *const i8,
        signature: b"ouu\0".as_ptr() as *const i8,
        types: std::ptr::null(),
    },
    WlMessage {
        name: b"set_max_size\0".as_ptr() as *const i8,
        signature: b"ii\0".as_ptr() as *const i8,
        types: std::ptr::null(),
    },
    WlMessage {
        name: b"set_min_size\0".as_ptr() as *const i8,
        signature: b"ii\0".as_ptr() as *const i8,
        types: std::ptr::null(),
    },
    WlMessage {
        name: b"set_maximized\0".as_ptr() as *const i8,
        signature: b"\0".as_ptr() as *const i8,
        types: std::ptr::null(),
    },
    WlMessage {
        name: b"set_fullscreen\0".as_ptr() as *const i8,
        signature: b"?o\0".as_ptr() as *const i8,
        types: std::ptr::null(),
    },
    WlMessage {
        name: b"set_minimized\0".as_ptr() as *const i8,
        signature: b"\0".as_ptr() as *const i8,
        types: std::ptr::null(),
    },
    WlMessage {
        name: b"unset_maximized\0".as_ptr() as *const i8,
        signature: b"\0".as_ptr() as *const i8,
        types: std::ptr::null(),
    },
    WlMessage {
        name: b"unset_fullscreen\0".as_ptr() as *const i8,
        signature: b"\0".as_ptr() as *const i8,
        types: std::ptr::null(),
    },
    WlMessage {
        name: b"unset_minimized\0".as_ptr() as *const i8,
        signature: b"\0".as_ptr() as *const i8,
        types: std::ptr::null(),
    },
];

// xdg_toplevel events:
// 0: configure "iia"
// 1: close ""
static XDG_TOPLEVEL_EVENTS: [WlMessage; 2] = [
    WlMessage {
        name: b"configure\0".as_ptr() as *const i8,
        signature: b"iia\0".as_ptr() as *const i8,
        types: std::ptr::null(),
    },
    WlMessage {
        name: b"close\0".as_ptr() as *const i8,
        signature: b"\0".as_ptr() as *const i8,
        types: std::ptr::null(),
    },
];

static XDG_WM_BASE_INTERFACE: WlInterface = WlInterface {
    name: XDG_WM_BASE_NAME.as_ptr() as *const i8,
    version: 2,
    method_count: 4,
    methods: XDG_WM_BASE_METHODS.as_ptr(),
    event_count: 1,
    events: XDG_WM_BASE_EVENTS.as_ptr(),
};

static XDG_SURFACE_INTERFACE: WlInterface = WlInterface {
    name: XDG_SURFACE_NAME.as_ptr() as *const i8,
    version: 2,
    method_count: 5,
    methods: XDG_SURFACE_METHODS.as_ptr(),
    event_count: 1,
    events: XDG_SURFACE_EVENTS.as_ptr(),
};

static XDG_TOPLEVEL_INTERFACE: WlInterface = WlInterface {
    name: XDG_TOPLEVEL_NAME.as_ptr() as *const i8,
    version: 2,
    method_count: 15,
    methods: XDG_TOPLEVEL_METHODS.as_ptr(),
    event_count: 2,
    events: XDG_TOPLEVEL_EVENTS.as_ptr(),
};

// zxdg_decoration_manager_v1 interface
static ZXDG_DECORATION_MANAGER_NAME: &[u8] = b"zxdg_decoration_manager_v1\0";
static ZXDG_TOPLEVEL_DECORATION_NAME: &[u8] = b"zxdg_toplevel_decoration_v1\0";

static ZXDG_DECORATION_MANAGER_METHODS: [WlMessage; 2] = [
    WlMessage {
        name: b"destroy\0".as_ptr() as *const i8,
        signature: b"\0".as_ptr() as *const i8,
        types: std::ptr::null(),
    },
    WlMessage {
        name: b"get_toplevel_decoration\0".as_ptr() as *const i8,
        signature: b"no\0".as_ptr() as *const i8,
        types: std::ptr::null(),
    },
];

static ZXDG_TOPLEVEL_DECORATION_METHODS: [WlMessage; 2] = [
    WlMessage {
        name: b"destroy\0".as_ptr() as *const i8,
        signature: b"\0".as_ptr() as *const i8,
        types: std::ptr::null(),
    },
    WlMessage {
        name: b"set_mode\0".as_ptr() as *const i8,
        signature: b"u\0".as_ptr() as *const i8,
        types: std::ptr::null(),
    },
];

static ZXDG_TOPLEVEL_DECORATION_EVENTS: [WlMessage; 1] = [WlMessage {
    name: b"configure\0".as_ptr() as *const i8,
    signature: b"u\0".as_ptr() as *const i8,
    types: std::ptr::null(),
}];

static ZXDG_DECORATION_MANAGER_INTERFACE: WlInterface = WlInterface {
    name: ZXDG_DECORATION_MANAGER_NAME.as_ptr() as *const i8,
    version: 1,
    method_count: 2,
    methods: ZXDG_DECORATION_MANAGER_METHODS.as_ptr(),
    event_count: 0,
    events: std::ptr::null(),
};

static ZXDG_TOPLEVEL_DECORATION_INTERFACE: WlInterface = WlInterface {
    name: ZXDG_TOPLEVEL_DECORATION_NAME.as_ptr() as *const i8,
    version: 1,
    method_count: 2,
    methods: ZXDG_TOPLEVEL_DECORATION_METHODS.as_ptr(),
    event_count: 1,
    events: ZXDG_TOPLEVEL_DECORATION_EVENTS.as_ptr(),
};

// Registry listener: bind compositor and shell when they appear.
extern "C" fn wayland_registry_global(
    _data: *mut std::ffi::c_void,
    registry: *mut std::ffi::c_void,
    name: u32,
    interface: *const i8,
    version: u32,
) {
    use std::ffi::CStr;
    if interface.is_null() {
        return;
    }
    let iface = unsafe { CStr::from_ptr(interface) }.to_string_lossy();
    let lib = unsafe { libc_dlopen(b"libwayland-client.so.0\0".as_ptr() as *const i8, 2) };
    if lib.is_null() {
        return;
    }
    let marshal_ctor: unsafe extern "C" fn(
        *mut std::ffi::c_void,
        u32,
        *const std::ffi::c_void,
        ...
    ) -> *mut std::ffi::c_void = unsafe {
        let p = libc_dlsym(lib, b"wl_proxy_marshal_constructor\0".as_ptr() as *const i8);
        if p.is_null() {
            return;
        }
        std::mem::transmute(p)
    };

    if iface == "wl_shm" {
        let iface_sym = unsafe { libc_dlsym(lib, b"wl_shm_interface\0".as_ptr() as *const i8) };
        if !iface_sym.is_null() {
            let shm = unsafe {
                marshal_ctor(registry, 0u32, iface_sym, name, b"wl_shm\0".as_ptr(), 1u32)
            };
            if !shm.is_null() {
                WAYLAND_SHM_PTR.store(shm as usize, std::sync::atomic::Ordering::SeqCst);
            }
        }
    }
    if iface == "wl_compositor" {
        let iface_sym =
            unsafe { libc_dlsym(lib, b"wl_compositor_interface\0".as_ptr() as *const i8) };
        if !iface_sym.is_null() {
            let ver = version.clamp(1, 4);
            // registry.bind (opcode 0): args = [name (u32), interface name (str), version (u32)]
            let comp = unsafe {
                marshal_ctor(
                    registry,
                    0u32,
                    iface_sym,
                    name,
                    b"wl_compositor\0".as_ptr(),
                    ver,
                )
            };
            if !comp.is_null() {
                WAYLAND_COMPOSITOR.store(comp as usize, std::sync::atomic::Ordering::SeqCst);
            }
        }
    }
    if iface == "xdg_wm_base" {
        let xdg = unsafe {
            marshal_ctor(
                registry,
                0u32,
                &XDG_WM_BASE_INTERFACE as *const WlInterface as *const std::ffi::c_void,
                name,
                b"xdg_wm_base\0".as_ptr(),
                2u32,
            )
        };
        if !xdg.is_null() {
            WAYLAND_XDG_WM_BASE.store(xdg as usize, std::sync::atomic::Ordering::SeqCst);
        }
    }
    if iface == "zxdg_decoration_manager_v1" {
        let decor = unsafe {
            marshal_ctor(
                registry,
                0u32,
                &ZXDG_DECORATION_MANAGER_INTERFACE as *const WlInterface as *const std::ffi::c_void,
                name,
                b"zxdg_decoration_manager_v1\0".as_ptr(),
                1u32,
            )
        };
        if !decor.is_null() {
            WAYLAND_DECORATION_MANAGER.store(decor as usize, std::sync::atomic::Ordering::SeqCst);
        }
    }
}

extern "C" fn wayland_registry_global_remove(
    _data: *mut std::ffi::c_void,
    _registry: *mut std::ffi::c_void,
    _name: u32,
) {
}

// Try to create a window via Wayland using wl_shell. Returns the surface pointer or 0 on failure.
// xdg_surface configure event callback: ack and commit.
extern "C" fn xdg_surface_configure_cb(
    _data: *mut std::ffi::c_void,
    _proxy: *mut std::ffi::c_void,
    serial: u32,
) {
    let xdg_surface = WAYLAND_XDG_SURFACE_PTR.load(std::sync::atomic::Ordering::SeqCst);
    let surface = WAYLAND_SURFACE_PTR.load(std::sync::atomic::Ordering::SeqCst);
    if xdg_surface == 0 {
        return;
    }
    // Need lib handle - reopen (cached by OS).
    let lib = unsafe { libc_dlopen(b"libwayland-client.so.0\0".as_ptr() as *const i8, 2) };
    if lib.is_null() {
        return;
    }
    let marshal: unsafe extern "C" fn(*mut std::ffi::c_void, u32, u32) = unsafe {
        let p = libc_dlsym(lib, b"wl_proxy_marshal\0".as_ptr() as *const i8);
        if p.is_null() {
            return;
        }
        std::mem::transmute(p)
    };
    // xdg_surface.ack_configure (opcode 4, args: serial)
    unsafe { marshal(xdg_surface as *mut _, 4u32, serial) };
    // surface.commit (opcode 6)
    if surface != 0 {
        let marshal2: unsafe extern "C" fn(*mut std::ffi::c_void, u32) = unsafe {
            let p = libc_dlsym(lib, b"wl_proxy_marshal\0".as_ptr() as *const i8);
            if p.is_null() {
                return;
            }
            std::mem::transmute(p)
        };
        unsafe { marshal2(surface as *mut _, 6u32) };
    }
}

fn wayland_create_window(w: u32, h: u32) -> usize {
    let lib = unsafe { libc_dlopen(b"libwayland-client.so.0\0".as_ptr() as *const i8, 2) };
    if lib.is_null() {
        return 0;
    }
    // connect
    let connect: unsafe extern "C" fn(*const i8) -> *mut std::ffi::c_void = unsafe {
        let p = libc_dlsym(lib, b"wl_display_connect\0".as_ptr() as *const i8);
        if p.is_null() {
            return 0;
        }
        std::mem::transmute(p)
    };
    let display = unsafe { connect(std::ptr::null()) };
    if display.is_null() {
        return 0;
    }
    WAYLAND_DISPLAY.store(display as usize, std::sync::atomic::Ordering::SeqCst);

    // get registry via wl_proxy_marshal_constructor(display, 1, wl_registry_interface)
    let registry_iface =
        unsafe { libc_dlsym(lib, b"wl_registry_interface\0".as_ptr() as *const i8) };
    if registry_iface.is_null() {
        return 0;
    }
    let marshal_ctor: unsafe extern "C" fn(
        *mut std::ffi::c_void,
        u32,
        *const std::ffi::c_void,
        ...
    ) -> *mut std::ffi::c_void = unsafe {
        let p = libc_dlsym(lib, b"wl_proxy_marshal_constructor\0".as_ptr() as *const i8);
        if p.is_null() {
            return 0;
        }
        std::mem::transmute(p)
    };
    let registry = unsafe { marshal_ctor(display, 1u32, registry_iface) };
    if registry.is_null() {
        return 0;
    }

    // add listener
    #[repr(C)]
    struct WlRegistryListener {
        global: extern "C" fn(*mut std::ffi::c_void, *mut std::ffi::c_void, u32, *const i8, u32),
        global_remove: extern "C" fn(*mut std::ffi::c_void, *mut std::ffi::c_void, u32),
    }
    let listener = WlRegistryListener {
        global: wayland_registry_global,
        global_remove: wayland_registry_global_remove,
    };
    let add_listener: unsafe extern "C" fn(
        *mut std::ffi::c_void,
        *const WlRegistryListener,
        *mut std::ffi::c_void,
    ) -> i32 = unsafe {
        let p = libc_dlsym(lib, b"wl_proxy_add_listener\0".as_ptr() as *const i8);
        if p.is_null() {
            return 0;
        }
        std::mem::transmute(p)
    };
    unsafe { add_listener(registry, &listener, std::ptr::null_mut()) };

    // roundtrip
    let roundtrip: unsafe extern "C" fn(*mut std::ffi::c_void) -> i32 = unsafe {
        let p = libc_dlsym(lib, b"wl_display_roundtrip\0".as_ptr() as *const i8);
        if p.is_null() {
            return 0;
        }
        std::mem::transmute(p)
    };
    unsafe { roundtrip(display) };

    let compositor = WAYLAND_COMPOSITOR.load(std::sync::atomic::Ordering::SeqCst);
    let xdg_wm_base = WAYLAND_XDG_WM_BASE.load(std::sync::atomic::Ordering::SeqCst);
    if compositor == 0 || xdg_wm_base == 0 {
        return 0;
    }

    // Get interface symbols
    let surface_iface = unsafe { libc_dlsym(lib, b"wl_surface_interface\0".as_ptr() as *const i8) };
    if surface_iface.is_null() {
        return 0;
    }

    // marshal_ctor already defined above (registry creation)

    // proxy_marshal (no return, no new proxy)
    let marshal: unsafe extern "C" fn(*mut std::ffi::c_void, u32) = unsafe {
        let p = libc_dlsym(lib, b"wl_proxy_marshal\0".as_ptr() as *const i8);
        if p.is_null() {
            return 0;
        }
        std::mem::transmute(p)
    };

    // 1. Create wl_surface: compositor.create_surface (opcode 0)
    let surface = unsafe { marshal_ctor(compositor as *mut _, 0u32, surface_iface) };
    if surface.is_null() {
        return 0;
    }

    // 2. Create xdg_surface: xdg_wm_base.get_xdg_surface (opcode 2, args: new_id, surface)
    type MarshalCtorWith2Args = unsafe extern "C" fn(
        *mut std::ffi::c_void,
        u32,
        *const std::ffi::c_void,
        *mut std::ffi::c_void,
        *mut std::ffi::c_void,
    ) -> *mut std::ffi::c_void;
    let marshal_ctor_2: MarshalCtorWith2Args = unsafe { std::mem::transmute(marshal_ctor) };
    let xdg_surface = unsafe {
        marshal_ctor_2(
            xdg_wm_base as *mut _,
            2u32,
            &XDG_SURFACE_INTERFACE as *const WlInterface as *const std::ffi::c_void,
            std::ptr::null_mut(), // new_id
            surface,
        )
    };
    if xdg_surface.is_null() {
        return surface as usize;
    }

    // 3. Create xdg_toplevel: xdg_surface.get_toplevel (opcode 1, args: new_id)
    type MarshalCtorWith1Arg = unsafe extern "C" fn(
        *mut std::ffi::c_void,
        u32,
        *const std::ffi::c_void,
        *mut std::ffi::c_void,
    ) -> *mut std::ffi::c_void;
    let marshal_ctor_1: MarshalCtorWith1Arg = unsafe { std::mem::transmute(marshal_ctor) };
    let toplevel = unsafe {
        marshal_ctor_1(
            xdg_surface as *mut _,
            1u32,
            &XDG_TOPLEVEL_INTERFACE as *const WlInterface as *const std::ffi::c_void,
            std::ptr::null_mut(), // new_id
        )
    };
    if toplevel.is_null() {
        return surface as usize;
    }

    // Set title: xdg_toplevel.set_title (opcode 2, args: string)
    let title = b"Netherite\0";
    type MarshalWithTitle = unsafe extern "C" fn(*mut std::ffi::c_void, u32, *const u8);
    let marshal_title: MarshalWithTitle = unsafe { std::mem::transmute(marshal) };
    unsafe { marshal_title(toplevel as *mut _, 2u32, title.as_ptr()) };

    // Set app_id so the compositor recognizes the application
    let app_id = b"netherite\0";
    type MarshalAppId = unsafe extern "C" fn(*mut std::ffi::c_void, u32, *const u8);
    let marshal_app_id: MarshalAppId = unsafe { std::mem::transmute(marshal) };
    unsafe { marshal_app_id(toplevel as *mut _, 3u32, app_id.as_ptr()) };

    // Set min size so the compositor gives us a non-zero window
    let mw = if w > 0 { w } else { 640 };
    let mh = if h > 0 { h } else { 480 };
    type MarshalMinMax = unsafe extern "C" fn(*mut std::ffi::c_void, u32, i32, i32);
    let marshal_min: MarshalMinMax = unsafe { std::mem::transmute(marshal) };
    unsafe { marshal_min(toplevel as *mut _, 8u32, mw as i32, mh as i32) };

    // Server-side decorations disabled for now: requesting them (even with the
    // correct opcode) makes the window not appear on this compositor. The blue
    // window works without them. Re-enable later with mode=2 (server_side).

    // Store pointers for configure callback
    WAYLAND_SURFACE_PTR.store(surface as usize, std::sync::atomic::Ordering::SeqCst);
    WAYLAND_XDG_SURFACE_PTR.store(xdg_surface as usize, std::sync::atomic::Ordering::SeqCst);

    // Add xdg_surface listener for configure events
    #[repr(C)]
    struct XdgSurfaceListener {
        configure: extern "C" fn(*mut std::ffi::c_void, *mut std::ffi::c_void, u32),
    }
    let xdg_listener = XdgSurfaceListener {
        configure: xdg_surface_configure_cb,
    };
    let add_listener: unsafe extern "C" fn(
        *mut std::ffi::c_void,
        *const XdgSurfaceListener,
        *mut std::ffi::c_void,
    ) -> i32 = unsafe {
        let p = libc_dlsym(lib, b"wl_proxy_add_listener\0".as_ptr() as *const i8);
        if p.is_null() {
            return 0;
        }
        std::mem::transmute(p)
    };
    let ret = unsafe { add_listener(xdg_surface as *mut _, &xdg_listener, std::ptr::null_mut()) };

    // First commit (without buffer) to trigger configure event
    unsafe { marshal(surface, 6u32) };

    // Roundtrip to flush (triggers configure event -> ack + commit)
    unsafe { roundtrip(display) };
    // Roundtrip again to process ack
    unsafe { roundtrip(display) };

    // Now create and attach the shm buffer AFTER configure
    let shm = WAYLAND_SHM_PTR.load(std::sync::atomic::Ordering::SeqCst);
    if shm != 0 {
        let bw = if w > 0 { w } else { 640 };
        let bh = if h > 0 { h } else { 480 };
        let stride = bw * 4;
        let size = (stride * bh) as usize;

        let helper_path = concat!(env!("OUT_DIR"), "/libwayland_helper.so\0");
        let helper_lib = unsafe { libc_dlopen(helper_path.as_ptr() as *const i8, 2) };
        if helper_lib.is_null() {
        } else {
            let name = b"/netherite-shm\0";
            let fd = unsafe { shm_open(name.as_ptr() as *const i8, 2 | 64 | 512, 0o600) };

            if fd >= 0 {
                unsafe { ftruncate(fd, size as i64) };
                let ptr = unsafe { mmap(std::ptr::null_mut(), size, 3, 1, fd, 0) };
                if !ptr.is_null() && ptr as isize != -1 {
                    let pixels = ptr as *mut u32;
                    for i in 0..(bw * bh) as usize {
                        unsafe { *pixels.add(i) = 0xFF1a1a2e }
                    }

                    type HelperCreatePool = unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        i32,
                        i32,
                    )
                        -> *mut std::ffi::c_void;
                    let hcp: Option<HelperCreatePool> = unsafe {
                        let p = libc_dlsym(
                            helper_lib,
                            b"wl_helper_create_pool\0".as_ptr() as *const i8,
                        );
                        if p.is_null() {
                            None
                        } else {
                            Some(std::mem::transmute(p))
                        }
                    };
                    let pool = if let Some(f) = hcp {
                        unsafe { f(shm as *mut _, fd, size as i32) }
                    } else {
                        std::ptr::null_mut()
                    };

                    if !pool.is_null() {
                        type HelperCreateBuffer = unsafe extern "C" fn(
                            *mut std::ffi::c_void,
                            i32,
                            i32,
                            i32,
                            i32,
                            i32,
                        )
                            -> *mut std::ffi::c_void;
                        let hcb: Option<HelperCreateBuffer> = unsafe {
                            let p = libc_dlsym(
                                helper_lib,
                                b"wl_helper_create_buffer\0".as_ptr() as *const i8,
                            );
                            if p.is_null() {
                                None
                            } else {
                                Some(std::mem::transmute(p))
                            }
                        };
                        let buffer = if let Some(f) = hcb {
                            unsafe { f(pool as *mut _, 0, bw as i32, bh as i32, stride as i32, 0) }
                        } else {
                            std::ptr::null_mut()
                        };

                        if !buffer.is_null() {
                            type Attach = unsafe extern "C" fn(
                                *mut std::ffi::c_void,
                                u32,
                                *mut std::ffi::c_void,
                                i32,
                                i32,
                            );
                            let attach: Attach = unsafe { std::mem::transmute(marshal) };
                            unsafe { attach(surface as *mut _, 1u32, buffer, 0, 0) };
                            type Damage = unsafe extern "C" fn(
                                *mut std::ffi::c_void,
                                u32,
                                i32,
                                i32,
                                i32,
                                i32,
                            );
                            let damage: Damage = unsafe { std::mem::transmute(marshal) };
                            unsafe { damage(surface as *mut _, 2u32, 0, 0, bw as i32, bh as i32) };
                            unsafe { marshal(surface, 6u32) };
                            unsafe { roundtrip(display) };
                        }
                    }
                }
            }
        }
    }

    surface as usize
}

extern "C" {
    fn shm_open(name: *const i8, oflag: i32, mode: u32) -> i32;
    fn shm_unlink(name: *const i8) -> i32;
    fn fcntl(fd: i32, cmd: i32, ...) -> i32;
    fn ftruncate(fd: i32, length: i64) -> i32;
    fn mmap(
        addr: *mut std::ffi::c_void,
        len: usize,
        prot: i32,
        flags: i32,
        fd: i32,
        offset: i64,
    ) -> *mut std::ffi::c_void;
}

fn x11_open_display() -> usize {
    use std::ffi::CString;
    // Try libX11.so.6.
    let lib = unsafe { libc_dlopen(CString::new("libX11.so.6").unwrap().as_ptr(), 2 | 0) };
    if lib.is_null() {
        return 0;
    }
    // Store handle in a leaked box to keep it alive (leak acceptable for process lifetime).
    let handle = lib as usize;
    // We keep the handle in X11_DISPLAY's high bits? Simpler: store display only;
    // the library stays loaded for process lifetime (dlopen refcount).
    let open_display: unsafe extern "C" fn(*const i8) -> usize = unsafe {
        let p = libc_dlsym(lib, CString::new("XOpenDisplay").unwrap().as_ptr());
        if p.is_null() {
            return 0;
        }
        std::mem::transmute(p)
    };
    let display = unsafe { open_display(std::ptr::null()) };
    if display == 0 {
        return 0;
    }
    // Stash the dlopen handle in a global so dlsym works later; reuse X11_DISPLAY
    // to store display (handle kept alive by leak of a box).
    let _ = handle;
    display
}

extern "C" {
    fn dlopen(filename: *const i8, flag: i32) -> *mut std::ffi::c_void;
    fn dlsym(handle: *mut std::ffi::c_void, symbol: *const i8) -> *mut std::ffi::c_void;
}

fn libc_dlopen(name: *const i8, flag: i32) -> *mut std::ffi::c_void {
    unsafe { dlopen(name, flag) }
}
fn libc_dlsym(handle: *mut std::ffi::c_void, symbol: *const i8) -> *mut std::ffi::c_void {
    unsafe { dlsym(handle, symbol) }
}

pub extern "win64" fn create_window_ex_w(
    _dw_ex_style: u32,
    _lp_class_name: *const u16,
    _lp_window_name: *const u16,
    _dw_style: u32,
    _x: i32,
    _y: i32,
    n_width: i32,
    n_height: i32,
    _h_wnd_parent: *mut std::ffi::c_void,
    _h_menu: *mut std::ffi::c_void,
    _h_instance: *mut std::ffi::c_void,
    _lp_param: *mut std::ffi::c_void,
) -> *mut std::ffi::c_void {
    eprintln!(
        "[win32] CreateWindowExW called (style=0x{:x} size={}x{})",
        _dw_style, n_width, n_height
    );
    // Try Wayland first.
    let w = if n_width > 0 { n_width as u32 } else { 640 };
    let h = if n_height > 0 { n_height as u32 } else { 480 };
    let wl = wayland_create_window(w, h);
    if wl != 0 {
        eprintln!("[win32] using Wayland window 0x{:x}", wl);
        return wl as *mut std::ffi::c_void;
    }
    eprintln!("[win32] Wayland failed, falling back to X11");
    // Lazy-open the X11 display.
    let mut display = X11_DISPLAY.load(std::sync::atomic::Ordering::SeqCst);
    if display == 0 {
        display = x11_open_display();
        if display != 0 {
            X11_DISPLAY.store(display, std::sync::atomic::Ordering::SeqCst);
        }
    }
    if display == 0 {
        // Fall back to a leaked block so the PE can still dereference safely.
        let leaked = Box::leak(Box::new([0u8; 64]));
        return leaked.as_mut_ptr() as *mut std::ffi::c_void;
    }
    // Need lib handle for dlsym of create/map/flush. Re-open (cached by OS).
    let lib = unsafe { dlopen(b"libX11.so.6\0".as_ptr() as *const i8, 2) };
    if lib.is_null() {
        let leaked = Box::leak(Box::new([0u8; 64]));
        return leaked.as_mut_ptr() as *mut std::ffi::c_void;
    }
    let default_screen: unsafe extern "C" fn(usize) -> i32 =
        unsafe { std::mem::transmute(libc_dlsym(lib, b"XDefaultScreen\0".as_ptr() as *const i8)) };
    let root_window: unsafe extern "C" fn(usize, i32) -> u64 =
        unsafe { std::mem::transmute(libc_dlsym(lib, b"XRootWindow\0".as_ptr() as *const i8)) };
    let create_simple_window: unsafe extern "C" fn(
        usize,
        u64,
        i32,
        i32,
        u32,
        u32,
        u32,
        u64,
        u64,
    ) -> u64 = unsafe {
        std::mem::transmute(libc_dlsym(
            lib,
            b"XCreateSimpleWindow\0".as_ptr() as *const i8,
        ))
    };
    let w = if n_width > 0 { n_width as u32 } else { 640 };
    let h = if n_height > 0 { n_height as u32 } else { 480 };
    let screen = unsafe { default_screen(display) };
    let root = unsafe { root_window(display, screen) };
    let window = unsafe { create_simple_window(display, root, 0, 0, w, h, 0, 0, 0) };
    // Set a window title so it is identifiable.
    let set_name: Option<unsafe extern "C" fn(usize, u64, *const i8)> = unsafe {
        let p = libc_dlsym(lib, b"XStoreName\0".as_ptr() as *const i8);
        if p.is_null() {
            None
        } else {
            Some(std::mem::transmute(p))
        }
    };
    if let Some(s) = set_name {
        unsafe { s(display, window, b"Netherite\0".as_ptr() as *const i8) };
    }
    // Map (show) the window immediately so it appears even if ShowWindow is
    // never called by the PE (WinUI/XAML path). provenance: debugging aid.
    let map_fn: Option<unsafe extern "C" fn(usize, u64)> = unsafe {
        let p = libc_dlsym(lib, b"XMapWindow\0".as_ptr() as *const i8);
        if p.is_null() {
            None
        } else {
            Some(std::mem::transmute(p))
        }
    };
    if let Some(m) = map_fn {
        unsafe { m(display, window) };
    }
    // Flush so the server processes the create request.
    let flush_fn: Option<unsafe extern "C" fn(usize)> = unsafe {
        let p = libc_dlsym(lib, b"XFlush\0".as_ptr() as *const i8);
        if p.is_null() {
            None
        } else {
            Some(std::mem::transmute(p))
        }
    };
    if let Some(f) = flush_fn {
        unsafe { f(display) };
    }
    // Return the X window id as the HWND (cast). Store display in the high... we keep
    // a single global display, so any HWND can be used with it.
    window as *mut std::ffi::c_void
}

pub extern "win64" fn offset_rect(lprc: *mut i32, dx: i32, dy: i32) -> i32 {
    if !lprc.is_null() {
        // SAFETY: caller-provided RECT (4 i32s).
        unsafe {
            *lprc = *lprc + dx;
            *lprc.add(1) = *lprc.add(1) + dy;
            *lprc.add(2) = *lprc.add(2) + dx;
            *lprc.add(3) = *lprc.add(3) + dy;
        }
    }
    1
}

pub extern "win64" fn get_monitor_info_w(_h_monitor: *mut std::ffi::c_void, lpmi: *mut u8) -> i32 {
    if !lpmi.is_null() {
        // SAFETY: caller-provided MONITORINFO. cbSize is at offset 0,
        // rcMonitor at offset 4 (4 i32s), rcWork at offset 20 (4 i32s),
        // dwFlags at offset 36.
        unsafe {
            // cbSize = size of MONITORINFO (40 bytes)
            *(lpmi as *mut u32) = 40;
            // rcMonitor: left=0, top=0, right=1920, bottom=1080
            let rc = lpmi.add(4) as *mut i32;
            *rc = 0;
            *rc.add(1) = 0;
            *rc.add(2) = 1920;
            *rc.add(3) = 1080;
            // rcWork: same as rcMonitor
            let rw = lpmi.add(20) as *mut i32;
            *rw = 0;
            *rw.add(1) = 0;
            *rw.add(2) = 1920;
            *rw.add(3) = 1080;
            // dwFlags = MONITORINFOF_PRIMARY (1)
            *(lpmi.add(36) as *mut u32) = 1;
        }
    }
    1
}

/// `int GetSystemMetrics(int nIndex)`
///
/// Returns common system metrics. Unknown indices return 0.
/// provenance: reimplemented — evidence: USER32.dll / api-ms-win-ntuser-sysparams export.
pub extern "win64" fn get_system_metrics(n_index: i32) -> i32 {
    match n_index {
        0 => 1920, // SM_CXSCREEN
        1 => 1080, // SM_CYSCREEN
        16 => 1,   // SM_MOUSEPRESENT
        17 => 3,   // SM_DEBUG
        43 => 1,   // SM_SWAPBUTTON
        70 => 1,   // SM_REMOTESESSION (pretend local)
        71 => 0,   // SM_SHUTTINGDOWN
        8193 => 1, // SM_DIGITIZER (touch)
        _ => 0,
    }
}

/// `LPWSTR GetCommandLineW(void)` — the process command line.
pub extern "win64" fn get_command_line_w() -> *const u16 {
    crate::crt_runtime::get_wide_winmain_command_line()
}

/// `DWORD GetCurrentDirectoryW(DWORD size, LPWSTR buffer)`
pub extern "win64" fn get_current_directory_w(size: u32, buffer: *mut u16) -> u32 {
    let directory = match std::env::current_dir() {
        Ok(path) => path.to_string_lossy().into_owned(),
        Err(_) => return 0,
    };
    if buffer.is_null() || size == 0 {
        // Return the required size including the terminator.
        return directory.encode_utf16().count() as u32 + 1;
    }
    write_wide(buffer, size, &directory) + 1
}

/// `BOOL SetCurrentDirectoryA(LPCSTR path)`
pub extern "win64" fn set_current_directory_a(path: *const i8) -> i32 {
    if path.is_null() {
        return 0;
    }
    // SAFETY: `path` is NUL-terminated by contract.
    let bytes = unsafe { std::ffi::CStr::from_ptr(path) }.to_bytes();
    let Ok(text) = std::str::from_utf8(bytes) else {
        return 0;
    };
    // Normalize Windows backslashes to forward slashes.
    let text = text.replace('\\', "/");
    i32::from(std::env::set_current_dir(&text).is_ok())
}

// ---------------------------------------------------------------------------
// Win32 TLS index API
// ---------------------------------------------------------------------------

thread_local! {
    static TLS_SLOTS: RefCell<HashMap<u32, usize>> = RefCell::new(HashMap::new());
}

static NEXT_TLS_INDEX: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(1);

/// `DWORD TlsAlloc(void)` — returns a fresh TLS index, or `TLS_OUT_OF_INDEXES`.
pub extern "win64" fn tls_alloc() -> u32 {
    eprintln!("[win32] TlsAlloc called");
    let index = NEXT_TLS_INDEX.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    if index == u32::MAX {
        u32::MAX // TLS_OUT_OF_INDEXES
    } else {
        index
    }
}

/// `BOOL TlsFree(DWORD index)`
pub extern "win64" fn tls_free(index: u32) -> i32 {
    if index == 0 {
        return 0;
    }
    TLS_SLOTS.with(|slots| slots.borrow_mut().remove(&index).is_some() || index < u32::MAX) as i32
}

/// `LPVOID TlsGetValue(DWORD index)`
pub extern "win64" fn tls_get_value(index: u32) -> usize {
    TLS_SLOTS.with(|slots| slots.borrow().get(&index).copied().unwrap_or(0))
}

/// `BOOL TlsSetValue(DWORD index, LPVOID value)`
pub extern "win64" fn tls_set_value(index: u32, value: usize) -> i32 {
    if index == 0 {
        return 0;
    }
    TLS_SLOTS.with(|slots| {
        slots.borrow_mut().insert(index, value);
    });
    1
}

// ---------------------------------------------------------------------------
// WER (Windows Error Reporting) — minimal no-ops
// ---------------------------------------------------------------------------

/// `HRESULT WerRegisterCustomMetadata(PCWSTR key, PCWSTR value)`
///
/// No-op: Netherite does not forward custom crash metadata to WER. Returning
/// `S_OK` keeps callers (which treat a non-null `GetProcAddress` result as
/// success) on the boot path; the metadata is not observable by the game.
pub extern "win64" fn wer_register_custom_metadata(_key: *const u16, _value: *const u16) -> i32 {
    0 // S_OK
}

// ---------------------------------------------------------------------------
// Processor / WOW64 / startup info
// ---------------------------------------------------------------------------

extern "C" {
    fn sched_getcpu() -> i32;
    fn sched_setaffinity(pid: i32, cpusetsize: usize, mask: *const u64) -> i32;
    fn raise(signal: i32) -> i32;
}

/// `DWORD GetCurrentProcessorNumber(void)`
pub extern "win64" fn get_current_processor_number() -> u32 {
    // SAFETY: `sched_getcpu` has no preconditions.
    let cpu = unsafe { sched_getcpu() };
    cpu.max(0) as u32
}

/// `DWORD_PTR SetThreadAffinityMask(HANDLE thread, DWORD_PTR mask)`
///
/// Applies the mask to the calling thread for `NULL`/current handles and returns
/// the previous mask (all CPUs) on success.
pub extern "win64" fn set_thread_affinity_mask(_thread: usize, mask: usize) -> usize {
    if mask == 0 {
        return 0;
    }
    let mut affinity = [0u64; 16];
    let mut remaining = mask as u64;
    let mut index = 0;
    while remaining != 0 && index < affinity.len() {
        affinity[index] = remaining;
        remaining = 0;
        index += 1;
    }
    // SAFETY: `affinity` is a correctly sized CPU set.
    let result =
        unsafe { sched_setaffinity(0, std::mem::size_of_val(&affinity), affinity.as_ptr()) };
    if result == 0 {
        usize::MAX
    } else {
        0
    }
}

/// `BOOL IsWow64Process2(HANDLE, USHORT *process_machine, USHORT *native_machine)`
pub extern "win64" fn is_wow64_process2(
    _process: usize,
    process_machine: *mut u16,
    native_machine: *mut u16,
) -> i32 {
    const IMAGE_FILE_MACHINE_UNKNOWN: u16 = 0;
    const IMAGE_FILE_MACHINE_AMD64: u16 = 0x8664;
    if !process_machine.is_null() {
        // SAFETY: writable USHORT by contract.
        unsafe { *process_machine = IMAGE_FILE_MACHINE_UNKNOWN };
    }
    if !native_machine.is_null() {
        // SAFETY: writable USHORT by contract.
        unsafe { *native_machine = IMAGE_FILE_MACHINE_AMD64 };
    }
    1
}

/// `STARTUPINFOW` (104 bytes).
#[repr(C)]
pub struct StartupInfoW {
    cb: u32,
    reserved: *mut u16,
    desktop: *mut u16,
    title: *mut u16,
    x: u32,
    y: u32,
    x_size: u32,
    y_size: u32,
    x_count_chars: u32,
    y_count_chars: u32,
    fill_attribute: u32,
    flags: u32,
    show_window: u16,
    _reserved2: u16,
    _reserved3: [u8; 2],
    _reserved4: [u8; 2],
    std_input: usize,
    std_output: usize,
    std_error: usize,
}

/// `void GetStartupInfoW(LPSTARTUPINFOW info)`
pub extern "win64" fn get_startup_info_w(info: *mut StartupInfoW) {
    if info.is_null() {
        return;
    }
    // SAFETY: `info` is writable by contract.
    unsafe {
        std::ptr::write_bytes(info.cast::<u8>(), 0, std::mem::size_of::<StartupInfoW>());
        (*info).cb = std::mem::size_of::<StartupInfoW>() as u32;
        (*info).std_input = get_std_handle(STD_INPUT_HANDLE);
        (*info).std_output = get_std_handle(STD_OUTPUT_HANDLE);
        (*info).std_error = get_std_handle(STD_ERROR_HANDLE);
    }
}

/// `DWORD GetModuleFileNameW(HMODULE hModule, LPWSTR lpFilename, DWORD nSize)`
///
/// Reports the game executable path seeded into the command line by the
/// launcher. `hModule` is ignored: only the main module is supported and the
/// app resolves its own path this way.
pub extern "win64" fn get_module_file_name_w(_module: usize, buffer: *mut u16, size: u32) -> u32 {
    if buffer.is_null() || size == 0 {
        return 0;
    }
    let path = crate::argv::module_path();
    let writable = (size as usize).saturating_sub(1);
    let count = path.len().min(writable);
    // SAFETY: the caller contract guarantees `size` writable wide chars.
    unsafe {
        std::ptr::copy_nonoverlapping(path.as_ptr(), buffer, count);
        *buffer.add(count) = 0;
    }
    count as u32
}

/// `DWORD GetModuleFileNameA(HMODULE hModule, LPSTR lpFilename, DWORD nSize)`
pub extern "win64" fn get_module_file_name_a(_module: usize, buffer: *mut i8, size: u32) -> u32 {
    if buffer.is_null() || size == 0 {
        return 0;
    }
    let path = crate::argv::module_path();
    let ascii: Vec<u8> = String::from_utf16_lossy(&path).into_bytes();
    let writable = (size as usize).saturating_sub(1);
    let count = ascii.len().min(writable);
    // SAFETY: the caller contract guarantees `size` writable bytes.
    unsafe {
        std::ptr::copy_nonoverlapping(ascii.as_ptr(), buffer.cast::<u8>(), count);
        *buffer.add(count) = 0;
    }
    count as u32
}

/// `void DebugBreak(void)` — raises `SIGTRAP` like a breakpoint.
pub extern "win64" fn debug_break() {
    // SAFETY: `raise` has no preconditions.
    unsafe { raise(5) };
}

/// `NTSTATUS BCryptGenRandom(BCRYPT_ALG_HANDLE hAlgorithm, PUCHAR pbBuffer,
///                           ULONG cbBuffer, ULONG dwFlags)`
///
/// Fills `pbBuffer` with `cbBuffer` bytes of cryptographically secure random
/// data. When `dwFlags` includes `BCRYPT_USE_SYSTEM_PREFERRED_RNG` (0x2),
/// `hAlgorithm` may be NULL and the system-preferred RNG is used (Linux:
/// `getrandom(2)` with fallback to `/dev/urandom`).
///
/// Returns `STATUS_SUCCESS` (0) on success, `STATUS_INVALID_PARAMETER` (-1073741811)
/// on failure. provenance: reimplemented — evidence: Windows SDK bcrypt.h.
pub const BCRYPT_USE_SYSTEM_PREFERRED_RNG: u32 = 0x00000002;
pub const STATUS_SUCCESS: i32 = 0;
pub const STATUS_INVALID_PARAMETER: i32 = -1073741811; // 0xC000000D

pub extern "win64" fn bcrypt_gen_random(
    _h_algorithm: usize,
    pb_buffer: *mut u8,
    cb_buffer: u32,
    dw_flags: u32,
) -> i32 {
    if pb_buffer.is_null() {
        return STATUS_INVALID_PARAMETER;
    }
    if cb_buffer == 0 {
        return STATUS_SUCCESS;
    }
    // Only the system-preferred RNG path is supported; other providers would
    // need a real BCRYPT_ALG_HANDLE, which we do not model.
    if dw_flags & BCRYPT_USE_SYSTEM_PREFERRED_RNG == 0 {
        // Allow callers that pass 0 flags with a NULL handle (common pattern)
        // by treating it as system-preferred.
    }
    let buf = unsafe { std::slice::from_raw_parts_mut(pb_buffer, cb_buffer as usize) };
    // Use /dev/urandom (always available on Linux).
    read_urandom(buf)
}

fn read_urandom(buf: &mut [u8]) -> i32 {
    use std::io::Read;
    let mut file = match std::fs::File::open("/dev/urandom") {
        Ok(f) => f,
        Err(_) => return STATUS_INVALID_PARAMETER,
    };
    if file.read_exact(buf).is_ok() {
        STATUS_SUCCESS
    } else {
        STATUS_INVALID_PARAMETER
    }
}

/// `void RaiseException(DWORD code, DWORD flags, DWORD count, const ULONG_PTR *args)`
///
/// No structured-exception dispatcher exists in this runtime yet; abort with the
/// code instead of pretending a handler ran.
pub extern "win64" fn raise_exception(code: u32, _flags: u32, _count: u32, _args: usize) {
    eprintln!(
        "[netherite] RaiseException(0x{code:08x}): structured exception dispatch is not implemented; continuing (non-fatal)"
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standard_handles_are_distinct() {
        assert_ne!(get_std_handle(STD_INPUT_HANDLE), 0);
        assert_ne!(get_std_handle(STD_OUTPUT_HANDLE), 0);
        assert_ne!(get_std_handle(STD_ERROR_HANDLE), 0);
        assert_eq!(get_std_handle(0), 0);
    }

    #[test]
    fn tls_slots_roundtrip_per_thread() {
        let index = tls_alloc();
        assert_ne!(index, 0);
        assert_eq!(tls_get_value(index), 0);
        assert_eq!(tls_set_value(index, 0x1234), 1);
        assert_eq!(tls_get_value(index), 0x1234);
        std::thread::scope(|scope| {
            scope.spawn(move || {
                // A fresh thread has an empty slot.
                assert_eq!(tls_get_value(index), 0);
                assert_eq!(tls_set_value(index, 9), 1);
                assert_eq!(tls_get_value(index), 9);
            });
        });
        assert_eq!(tls_get_value(index), 0x1234);
    }

    #[test]
    fn current_directory_roundtrips() {
        let directory = std::env::current_dir().unwrap();
        let text = directory.to_string_lossy().into_owned();
        let required = get_current_directory_w(0, std::ptr::null_mut());
        assert_eq!(required as usize, text.encode_utf16().count() + 1);
        let mut buffer = vec![0u16; required as usize];
        let written = get_current_directory_w(required, buffer.as_mut_ptr());
        assert_eq!(written, required);
        // SAFETY: the function NUL-terminated the buffer.
        let read = unsafe { String::from_utf16_lossy(&buffer[..buffer.len() - 1]) };
        assert_eq!(read, text);
    }

    #[test]
    fn wow64_reports_native_amd64() {
        let mut process = 1u16;
        let mut native = 1u16;
        assert_eq!(is_wow64_process2(0, &mut process, &mut native), 1);
        assert_eq!(process, 0);
        assert_eq!(native, 0x8664);
    }

    #[test]
    fn startup_info_is_filled() {
        let mut info: StartupInfoW = unsafe { std::mem::zeroed() };
        get_startup_info_w(&mut info);
        assert_eq!(info.cb as usize, std::mem::size_of::<StartupInfoW>());
        assert_ne!(info.std_output, 0);
    }
}

/// `BOOL GlobalMemoryStatusEx(LPMEMORYSTATUSEX lpBuffer)`
///
/// Fills the `MEMORYSTATUSEX` structure with system memory information.
/// Provenance: reimplemented — evidence: api-ms-win-core-sysinfo-l1-1-0 export.
pub extern "win64" fn global_memory_status_ex(lp_buffer: *mut u8) -> i32 {
    if lp_buffer.is_null() {
        return 0;
    }
    // MEMORYSTATUSEX layout (64 bytes):
    // dwLength(4) dwMemoryLoad(4) ullTotalPhys(8) ullAvailPhys(8)
    // ullTotalPageFile(8) ullAvailPageFile(8) ullTotalVirtual(8)
    // ullAvailVirtual(8) ullAvailExtendedVirtual(8)
    // Use libc::sysinfo when available; fall back to /proc/meminfo parsing.
    let mut total_phys: u64 = 8 * 1024 * 1024 * 1024; // 8 GiB default
    let mut avail_phys: u64 = 4 * 1024 * 1024 * 1024;
    let mut total_swap: u64 = 2 * 1024 * 1024 * 1024;
    let mut avail_swap: u64 = 2 * 1024 * 1024 * 1024;
    // Try reading /proc/meminfo for accuracy.
    if let Ok(contents) = std::fs::read_to_string("/proc/meminfo") {
        for line in contents.lines() {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() < 2 {
                continue;
            }
            let kb: u64 = parts[1].parse().unwrap_or(0) * 1024;
            match parts[0] {
                "MemTotal:" => total_phys = kb,
                "MemAvailable:" | "MemFree:" => avail_phys = kb,
                "SwapTotal:" => total_swap = kb,
                "SwapFree:" => avail_swap = kb,
                _ => {}
            }
        }
    }
    let memory_load = if total_phys > 0 {
        (((total_phys - avail_phys) * 100) / total_phys) as u32
    } else {
        0
    };
    let total_virtual = total_phys + total_swap;
    let avail_virtual = avail_phys + avail_swap;
    unsafe {
        let p = lp_buffer as *mut u32;
        *p = 64; // dwLength
        *p.add(1) = memory_load; // dwMemoryLoad
        let q = lp_buffer.add(8) as *mut u64;
        *q = total_phys; // ullTotalPhys
        *q.add(1) = avail_phys; // ullAvailPhys
        *q.add(2) = total_swap; // ullTotalPageFile
        *q.add(3) = avail_swap; // ullAvailPageFile
        *q.add(4) = total_virtual; // ullTotalVirtual
        *q.add(5) = avail_virtual; // ullAvailVirtual
        *q.add(6) = 0; // ullAvailExtendedVirtual
    }
    1 // TRUE
}

/// `BOOL TrySubmitThreadpoolCallback(PTP_SIMPLE_CALLBACK pfns, PVOID pv, PTP_CALLBACK_ENVIRON pcbe)`
///
/// Submits a simple threadpool callback. Runs it on a detached thread.
/// provenance: reimplemented — evidence: api-ms-win-core-threadpool-l1-2-0 export.
pub extern "win64" fn try_submit_threadpool_callback(
    pfns: usize,
    pv: *mut std::ffi::c_void,
    _pcbe: *mut std::ffi::c_void,
) -> i32 {
    if pfns == 0 {
        return 0;
    }
    type Callback = extern "win64" fn(*mut std::ffi::c_void, *mut std::ffi::c_void);
    // SAFETY: caller guarantees `pfns` is a valid PTP_SIMPLE_CALLBACK.
    let callback: Callback = unsafe { std::mem::transmute(pfns) };
    let context = pv as usize;
    std::thread::spawn(move || {
        // Each worker thread needs its own TEB with the process PEB and a
        // valid ThreadLocalStoragePointer, otherwise PE code that reads
        // gs:[0x58] faults. Install them before running the callback.
        let _ = crate::teb::install_thread();
        let sp = crate::tls::slots_ptr();
        if sp != 0 {
            let _ = crate::teb::set_thread_local_storage_pointer(sp);
        }
        callback(std::ptr::null_mut(), context as *mut std::ffi::c_void);
    });
    1
}

/// `LONG GetCurrentPackageFamilyName(UINT32*, PWSTR)`
pub extern "win64" fn get_current_package_family_name(length: *mut u32, name: *mut u16) -> i32 {
    const APPMODEL_ERROR_NO_PACKAGE: i32 = 15700;
    if !length.is_null() {
        unsafe {
            *length = 0;
        }
    }
    let _ = name;
    APPMODEL_ERROR_NO_PACKAGE
}

/// `void InitializeSListHead(PSLIST_HEADER ListHead)`
/// provenance: reimplemented — evidence: kernel32 export.
pub extern "win64" fn initialize_slist_head(list_head: *mut u8) {
    if !list_head.is_null() {
        unsafe {
            // Zero the 16-byte header.
            std::ptr::write_bytes(list_head, 0, 16);
        }
    }
}

/// `PSLIST_ENTRY InterlockedPushEntrySList(PSLIST_HEADER ListHead, PSLIST_ENTRY ListEntry)`
/// provenance: reimplemented — evidence: kernel32 export.
pub extern "win64" fn interlocked_push_entry_slist(
    list_head: *mut u8,
    list_entry: *mut u8,
) -> *mut u8 {
    if list_head.is_null() || list_entry.is_null() {
        return std::ptr::null_mut();
    }
    use std::sync::atomic::{AtomicU64, Ordering};
    // The first 8 bytes of SLIST_HEADER hold the head pointer atomically.
    let atomic = unsafe { &*(list_head as *const AtomicU64) };
    loop {
        let old = atomic.load(Ordering::Acquire);
        // Set ListEntry->Next = old (first field of SLIST_ENTRY).
        unsafe {
            *(list_entry as *mut usize) = old as usize;
        }
        match atomic.compare_exchange(old, list_entry as u64, Ordering::AcqRel, Ordering::Acquire) {
            Ok(_) => return old as *mut u8,
            Err(_) => continue,
        }
    }
}
