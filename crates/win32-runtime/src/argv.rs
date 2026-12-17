//! CRT `argv` state for `_configure_wide_argv`.
//!
//! The game is a GUI process with no extra arguments, but `_configure_wide_argv`
//! still has to build `__argc`/`__wargv` from the process command line. This
//! module parses a Win32 command line with the documented quote/backslash rules
//! (`CommandLineToArgvW` semantics) and keeps the resulting wide strings alive
//! for the lifetime of the process, the same way the CRT does.
//!
//! `_crt_argv_no_arguments` (0) leaves `argc` at 0; the other modes build the
//! argument vector. Wildcard expansion (mode 2) is a no-op here because the
//! loader passes no argument that could contain a wildcard; the parsed vector
//! is therefore complete.
//!
//! provenance: reimplemented — evidence: Win32 command-line parsing rules and
//! the `_configure_wide_argv` import used by the CRT startup.

use std::sync::atomic::{AtomicI32, AtomicPtr, Ordering};
use std::sync::Mutex;

const SPACE: u16 = b' ' as u16;
const TAB: u16 = b'\t' as u16;
const QUOTE: u16 = b'"' as u16;
const BACKSLASH: u16 = b'\\' as u16;

/// Command line as wide characters (no terminator), set before execution.
static COMMAND_LINE: Mutex<Vec<u16>> = Mutex::new(Vec::new());
static ARGC: AtomicI32 = AtomicI32::new(0);
static WIDE_ARGV: AtomicPtr<*mut u16> = AtomicPtr::new(std::ptr::null_mut());

/// `_crt_argv_no_arguments`.
pub const ARGV_NO_ARGUMENTS: i32 = 0;

/// Replace the process command line. Must be called before `_configure_wide_argv`.
pub fn set_command_line(command_line: &str) {
    let wide: Vec<u16> = command_line.encode_utf16().collect();
    *COMMAND_LINE
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner()) = wide;
    ARGC.store(0, Ordering::Relaxed);
    WIDE_ARGV.store(std::ptr::null_mut(), Ordering::Relaxed);
}

/// The module path (first argument of the command line), as wide characters.
///
/// Used by `GetModuleFileNameW` to report the executable location. The command
/// line is seeded by the launcher with the real game executable path.
pub fn module_path() -> Vec<u16> {
    let line = COMMAND_LINE
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clone();
    parse(&line).into_iter().next().unwrap_or_default()
}

/// Parse a Win32 command line into arguments.
pub fn parse(command_line: &[u16]) -> Vec<Vec<u16>> {
    let chars: Vec<u16> = command_line
        .iter()
        .copied()
        .take_while(|&c| c != 0)
        .collect();
    let mut args = Vec::new();
    let mut current: Vec<u16> = Vec::new();
    let mut in_quotes = false;
    let mut has_token = false;
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == BACKSLASH {
            let mut backslashes = 0;
            while i < chars.len() && chars[i] == BACKSLASH {
                backslashes += 1;
                i += 1;
            }
            if i < chars.len() && chars[i] == QUOTE {
                current.extend(std::iter::repeat(BACKSLASH).take(backslashes / 2));
                if backslashes % 2 == 0 {
                    in_quotes = !in_quotes;
                } else {
                    current.push(QUOTE);
                }
                i += 1;
            } else {
                current.extend(std::iter::repeat(BACKSLASH).take(backslashes));
            }
            has_token = true;
        } else if c == QUOTE {
            in_quotes = !in_quotes;
            has_token = true;
            i += 1;
        } else if !in_quotes && (c == SPACE || c == TAB) {
            if has_token {
                args.push(std::mem::take(&mut current));
                has_token = false;
            }
            i += 1;
        } else {
            current.push(c);
            has_token = true;
            i += 1;
        }
    }
    if has_token {
        args.push(current);
    }
    args
}

/// `_configure_wide_argv(mode)`.
pub fn configure_wide(mode: i32) -> i32 {
    if !WIDE_ARGV.load(Ordering::Relaxed).is_null() {
        return 0;
    }
    if mode == ARGV_NO_ARGUMENTS {
        ARGC.store(0, Ordering::Relaxed);
        return 0;
    }

    let command_line = COMMAND_LINE
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clone();
    let arguments = parse(&command_line);

    let mut pointers: Vec<*mut u16> = Vec::with_capacity(arguments.len() + 1);
    for mut argument in arguments {
        argument.push(0);
        // Leaked on purpose: `__wargv` must stay valid for the process lifetime.
        let buffer: &'static mut [u16] = Box::leak(argument.into_boxed_slice());
        pointers.push(buffer.as_mut_ptr());
    }
    pointers.push(std::ptr::null_mut());

    let count = (pointers.len() - 1) as i32;
    let array: &'static mut [*mut u16] = Box::leak(pointers.into_boxed_slice());
    WIDE_ARGV.store(array.as_mut_ptr(), Ordering::Relaxed);
    ARGC.store(count, Ordering::Relaxed);
    0
}

/// Current `__argc`.
pub fn argc() -> i32 {
    ARGC.load(Ordering::Relaxed)
}

/// `LPWSTR *CommandLineToArgvW(LPCWSTR lpCmdLine, int *pNumArgs)`
///
/// Parses a Win32 command line into an argument vector, allocating both the
/// pointer array and each null-terminated wide string with `LocalAlloc`
/// (`LMEM_FIXED | LMEM_ZEROINIT`). The caller frees the result with
/// `LocalFree`.
///
/// Returns null when `lpCmdLine` is null; otherwise returns a pointer to a
/// null-terminated array of wide-string pointers and writes the argument
/// count to `*pNumArgs`.
///
/// provenance: reimplemented — evidence: Win32 CommandLineToArgvW semantics
/// and the existing `parse()` in this module.
pub extern "win64" fn command_line_to_argv_w(
    lp_cmd_line: *const u16,
    p_num_args: *mut i32,
) -> *mut *mut u16 {
    if lp_cmd_line.is_null() {
        if !p_num_args.is_null() {
            // SAFETY: caller-provided output pointer.
            unsafe {
                *p_num_args = 0;
            }
        }
        return std::ptr::null_mut();
    }

    // Read the wide string up to the null terminator.
    let mut len = 0usize;
    // SAFETY: lp_cmd_line points to a null-terminated wide string by contract.
    unsafe {
        while *lp_cmd_line.add(len) != 0 {
            len += 1;
        }
    }
    let slice = unsafe { std::slice::from_raw_parts(lp_cmd_line, len) };
    let args = parse(slice);

    let argc = args.len() as i32;
    if !p_num_args.is_null() {
        // SAFETY: caller-provided output pointer.
        unsafe {
            *p_num_args = argc;
        }
    }

    if argc == 0 {
        // Allocate an array with just the null terminator.
        let array_size = std::mem::size_of::<*mut u16>();
        let array = crate::heap::local_alloc(crate::heap::MEM_ZEROINIT, array_size);
        return array as *mut *mut u16;
    }

    // Allocate the pointer array (argc + 1 entries, last is null).
    let array_size = (argc as usize + 1) * std::mem::size_of::<*mut u16>();
    let array = crate::heap::local_alloc(crate::heap::MEM_ZEROINIT, array_size);
    if array.is_null() {
        if !p_num_args.is_null() {
            // SAFETY: caller-provided output pointer.
            unsafe {
                *p_num_args = 0;
            }
        }
        return std::ptr::null_mut();
    }
    let array = array as *mut *mut u16;

    for (i, arg) in args.iter().enumerate() {
        // Allocate null-terminated wide string: (len + 1) * 2 bytes.
        let str_size = (arg.len() + 1) * std::mem::size_of::<u16>();
        let str_buf = crate::heap::local_alloc(crate::heap::MEM_ZEROINIT, str_size);
        if str_buf.is_null() {
            // Free already allocated strings and the array.
            for j in 0..i {
                // SAFETY: array[j] was allocated by local_alloc.
                unsafe {
                    crate::heap::local_free(*array.add(j) as *mut u8);
                }
            }
            crate::heap::local_free(array as *mut u8);
            if !p_num_args.is_null() {
                // SAFETY: caller-provided output pointer.
                unsafe {
                    *p_num_args = 0;
                }
            }
            return std::ptr::null_mut();
        }
        let str_buf = str_buf as *mut u16;
        // Copy wide chars.
        // SAFETY: str_buf has room for arg.len() + 1 u16s.
        unsafe {
            for (k, &ch) in arg.iter().enumerate() {
                *str_buf.add(k) = ch;
            }
            *str_buf.add(arg.len()) = 0;
            *array.add(i) = str_buf;
        }
    }
    // Last entry is already null (zero-initialized).

    array
}

/// Current `__wargv` (null when not configured).
pub fn wide_argv() -> *mut *mut u16 {
    WIDE_ARGV.load(Ordering::Relaxed)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(value: &str) -> Vec<u16> {
        value.encode_utf16().collect()
    }

    fn joined(args: &[Vec<u16>]) -> Vec<String> {
        args.iter()
            .map(|arg| String::from_utf16_lossy(arg))
            .collect()
    }

    #[test]
    fn splits_plain_and_quoted_arguments() {
        let parsed = parse(&s(
            r#"C:\game\Minecraft.Windows.exe -width 1920 "two words""#,
        ));
        assert_eq!(
            joined(&parsed),
            vec![
                r"C:\game\Minecraft.Windows.exe",
                "-width",
                "1920",
                "two words"
            ]
        );
    }

    #[test]
    fn handles_backslashes_before_quotes() {
        // `a\"b` -> a"b ; `a\\"b` -> a\ + toggle quote (so b joins)
        assert_eq!(joined(&parse(&s(r#"a\"b"#))), vec![r#"a"b"#]);
        assert_eq!(joined(&parse(&s(r#"x\\"#))), vec![r"x\\"]);
    }

    #[test]
    fn empty_and_whitespace_inputs_have_no_tokens() {
        assert!(parse(&[]).is_empty());
        assert!(parse(&s("   \t ")).is_empty());
    }

    #[test]
    fn configure_no_arguments_and_build_wide_argv() {
        set_command_line("game.exe");
        assert_eq!(configure_wide(ARGV_NO_ARGUMENTS), 0);
        assert_eq!(argc(), 0);
        assert!(wide_argv().is_null());

        set_command_line(r#""C:\Program Files\game.exe" -x"#);
        assert_eq!(configure_wide(1), 0);
        assert_eq!(argc(), 2);
        let argv = wide_argv();
        assert!(!argv.is_null());
        // SAFETY: `configure_wide` installed a null-terminated array of wide
        // strings, and `argv[0]` points at one of them.
        unsafe {
            let first = *argv;
            let mut length = 0;
            while *first.add(length) != 0 {
                length += 1;
            }
            let value = String::from_utf16_lossy(std::slice::from_raw_parts(first, length));
            assert_eq!(value, r"C:\Program Files\game.exe");
            assert!(!(*argv.add(1)).is_null());
            assert!((*argv.add(2)).is_null());
        }
    }
}
