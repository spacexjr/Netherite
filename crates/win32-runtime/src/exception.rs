//! Structured-exception (SEH) and C++ exception dispatch.
//!
//! `RaiseException` enters through the naked stub in `x64_eh`, which captures
//! a full `CONTEXT` and calls [`dispatch_raise_entry`]. That entry builds an
//! `EXCEPTION_RECORD`, runs a first-pass search over the registered unwind
//! tables (calling the language-specific handlers stored in each
//! `UNWIND_INFO`), and on a handler that asks to execute it calls
//! `RtlUnwindEx` to run the cleanup pass before resuming at the catch
//! address. When no handler accepts the exception the process is terminated
//! explicitly — never silently.
//!
//! The VCRUNTIME language handlers (`__C_specific_handler`,
//! `__CxxFrameHandler3/4`) and `_CxxThrowException` live here so the
//! reconstructed C++ runtime can throw and unwind instead of aborting.
//!
//! provenance: reconstructed — evidence: Microsoft x64 exception handling
//! documentation, `winnt.h` (`EXCEPTION_RECORD`, `DISPATCHER_CONTEXT`),
//! `crates/win32-runtime/src/unwind.rs`, `crates/win32-runtime/src/x64_eh.rs`.

#![allow(clippy::not_unsafe_ptr_arg_deref)]

use crate::x64_eh::{
    self, CatchableType, CatchableTypeArray, Context, CppExceptionParameters, DispatcherContext,
    ExceptionRecord, FuncInfo3, HandlerType3, IpToStateMapEntry, ThrowInfo, TryBlockMapEntry3,
    TypeDescriptor, UnwindMapEntry3, EH_EXCEPTION_NUMBER, EH_MAGIC_NUMBER1, EH_MAGIC_NUMBER2,
    EH_MAGIC_NUMBER3, EXCEPTION_CONTINUE_SEARCH, EXCEPTION_EXECUTE_HANDLER, EXCEPTION_UNWINDING,
};
use std::cell::Cell;
use std::ffi::c_void;

thread_local! {
    /// The exception currently being dispatched on this thread, or null.
    static CURRENT_EXCEPTION: Cell<*mut ExceptionRecord> = const { Cell::new(std::ptr::null_mut()) };
    /// The CONTEXT captured for the in-flight exception on this thread, or null.
    static CURRENT_CONTEXT: Cell<*mut Context> = const { Cell::new(std::ptr::null_mut()) };
}

/// Return the exception record currently in flight on this thread, if any.
pub fn current_exception() -> *mut ExceptionRecord {
    CURRENT_EXCEPTION.with(Cell::get)
}

/// Return the CONTEXT captured for the in-flight exception on this thread.
pub fn current_context() -> *mut Context {
    CURRENT_CONTEXT.with(Cell::get)
}

fn set_current_exception(record: *mut ExceptionRecord) {
    CURRENT_EXCEPTION.with(|slot| slot.set(record));
}

/// Win32 `EXCEPTION_POINTERS` storage for the in-flight exception.
#[repr(C)]
pub struct ExceptionPointers {
    pub exception_record: *mut ExceptionRecord,
    pub context_record: *mut Context,
}

/// Entry point called by the naked `RaiseException` stub. Builds the record
/// and dispatches; never returns on a successful handle or continue-execution,
/// and aborts explicitly when no handler accepts the exception.
pub extern "win64" fn dispatch_raise_entry(
    context: *mut Context,
    arguments: *const x64_eh::RaiseArguments,
) -> ! {
    eprintln!(
        "[exc] dispatch_raise_entry context=0x{:x} args=0x{:x}",
        context as usize, arguments as usize
    );
    if context.is_null() || arguments.is_null() {
        eprintln!("[netherite] RaiseException: null capture frame; aborting");
        std::process::abort();
    }
    // SAFETY: the naked stub owns these pointers for the duration of the call.
    let args = unsafe { &*arguments };
    let code = args.code;
    let flags = args.flags;
    let count = args.count.min(15) as usize;
    let params = if args.args.is_null() {
        [0usize; 15]
    } else {
        let mut out = [0usize; 15];
        for (index, slot) in out.iter_mut().enumerate().take(count) {
            // SAFETY: the caller supplied `count` ULONG_PTR values.
            *slot = unsafe { *args.args.add(index) };
        }
        out
    };

    let mut record = ExceptionRecord {
        exception_code: code,
        exception_flags: flags,
        exception_record: std::ptr::null_mut(),
        exception_address: unsafe { (*context).rip as *mut c_void },
        number_parameters: count as u32,
        unused_alignment: 0,
        exception_information: params,
    };

    set_current_exception(&mut record);
    CURRENT_CONTEXT.with(|slot| slot.set(context));

    // Thread-naming exception (0x406D1388) is raised by MSVC code to tag a
    // thread for debuggers. No debugger is attached here, so the exception is
    // benign: swallow it and resume execution at the captured context (RIP
    // already points past the RaiseException call).
    if code == 0x406D1388 {
        eprintln!("[exc] thread-naming exception 0x406D1388 swallowed; resuming");
        CURRENT_CONTEXT.with(|slot| slot.set(std::ptr::null_mut()));
        set_current_exception(std::ptr::null_mut());
        // SAFETY: context is the captured CONTEXT from the naked stub.
        crate::x64_eh::resume_context(context);
    }

    let handled = crate::unwind::dispatch_exception(&mut record, context);

    CURRENT_CONTEXT.with(|slot| slot.set(std::ptr::null_mut()));
    set_current_exception(std::ptr::null_mut());

    if !handled {
        eprintln!(
            "[netherite] RaiseException(0x{code:08x}): no handler accepted the exception; aborting"
        );
        eprintln!("[netherite]   RIP=0x{:x} RSP=0x{:x}", unsafe { (*context).rip }, unsafe { (*context).rsp });
        eprintln!("[netherite]   params ({}): {:?}", count, &params[..count]);
        // Dump first 8 stack words for diagnosis.
        let rsp = unsafe { (*context).rsp };
        for i in 0..8usize {
            let addr = rsp + (i as u64) * 8;
            let val = unsafe { (addr as *const u64).read_unaligned() };
            eprintln!("[netherite]   stack[{}] @0x{:x} = 0x{:x}", i, addr, val);
        }
        std::process::abort();
    }
    // dispatch_exception returns only when it did not handle (and did not
    // resume); reaching here is unreachable.
    std::process::abort();
}

// ---------------------------------------------------------------------------
// VCRUNTIME language handlers
// ---------------------------------------------------------------------------

/// `__C_specific_handler` — structured (C) exception handler.
///
/// Search pass: evaluates `__except` filters for scope records covering the
/// current control PC and, on a filter returning 1, sets `dispatcher.target_ip`
/// to the corresponding jump target and returns `EXCEPTION_EXECUTE_HANDLER`.
/// Unwind pass: invokes the `__finally` funclets (scope records whose jump
/// target is 0) for the function being unwound.
pub extern "win64" fn c_specific_handler(
    record: *mut ExceptionRecord,
    establisher: u64,
    context: *mut Context,
    dispatcher: *mut DispatcherContext,
) -> i32 {
    if record.is_null() || dispatcher.is_null() {
        return EXCEPTION_CONTINUE_SEARCH;
    }
    // SAFETY: caller-owned pointers.
    let (image_base, handler_data, control_pc) = unsafe {
        (
            (*dispatcher).image_base,
            (*dispatcher).handler_data,
            (*dispatcher).control_pc,
        )
    };
    if handler_data.is_null() {
        return EXCEPTION_CONTINUE_SEARCH;
    }
    // The handler data points at the scope table.
    // SAFETY: handler_data is the language-specific data (scope table).
    let scope_count = unsafe { *(handler_data as *const u32) } as usize;
    let records = unsafe { handler_data.add(4) as *const SehScopeRecord };

    let unwinding = unsafe { (*record).exception_flags & EXCEPTION_UNWINDING != 0 };

    if unwinding {
        // Invoke __finally funclets (jump_target == 0).
        for i in 0..scope_count {
            // SAFETY: records has scope_count entries.
            let rec = unsafe { &*records.add(i) };
            if rec.jump_target == 0 && rec.handler_address != 0 {
                let func = image_base.saturating_add(rec.handler_address as u64);
                // SAFETY: func is a code address in the image.
                let f: unsafe extern "win64" fn(u64) = unsafe { std::mem::transmute(func) };
                unsafe { f(establisher) };
            }
        }
        let _ = (context, control_pc);
        return EXCEPTION_CONTINUE_SEARCH;
    }

    // Search pass: evaluate __except filters.
    for i in 0..scope_count {
        // SAFETY: records has scope_count entries.
        let rec = unsafe { &*records.add(i) };
        let begin = image_base.saturating_add(rec.begin_address as u64);
        let end = image_base.saturating_add(rec.end_address as u64);
        if control_pc < begin || control_pc >= end {
            continue;
        }
        if rec.handler_address == 0 {
            continue;
        }
        // If jump_target != 0, this is an __except with a filter.
        if rec.jump_target != 0 {
            let filter = image_base.saturating_add(rec.handler_address as u64);
            // Build EXCEPTION_POINTERS on the stack.
            let mut ep = ExceptionPointers {
                exception_record: record,
                context_record: context,
            };
            // SAFETY: filter is a code address; MSVC filter funclets expect
            // PEXCEPTION_POINTERS in RCX.
            let f: unsafe extern "win64" fn(*mut ExceptionPointers) -> i32 =
                unsafe { std::mem::transmute(filter) };
            let result = unsafe { f(&mut ep) };
            if result == EXCEPTION_EXECUTE_HANDLER {
                let target = image_base.saturating_add(rec.jump_target as u64);
                if !dispatcher.is_null() {
                    unsafe { (*dispatcher).target_ip = target };
                }
                return EXCEPTION_EXECUTE_HANDLER;
            }
            if result == crate::x64_eh::EXCEPTION_CONTINUE_EXECUTION {
                return crate::x64_eh::EXCEPTION_CONTINUE_EXECUTION;
            }
        }
    }

    EXCEPTION_CONTINUE_SEARCH
}

/// SEH scope table record (x64).
#[repr(C)]
#[derive(Debug, Clone, Copy)]
struct SehScopeRecord {
    pub begin_address: u32,
    pub end_address: u32,
    pub handler_address: u32,
    pub jump_target: u32,
}

/// `__CxxFrameHandler3` — C++ exception handler (relative-type-info form).
///
/// During the unwind pass this walks the function's `UnwindMap` from the
/// current state down to -1 and invokes each destructor action, so stack
/// objects are destroyed as frames are unwound. During the search pass it
/// does not attempt type matching (no catchable-type metadata is available
/// for the reconstructed types), so C++ `catch` blocks are not entered by
/// this implementation; the exception continues to propagate.
pub extern "win64" fn cxx_frame_handler3(
    record: *mut ExceptionRecord,
    establisher: u64,
    context: *mut Context,
    dispatcher: *mut DispatcherContext,
) -> i32 {
    if record.is_null() || context.is_null() || dispatcher.is_null() {
        return EXCEPTION_CONTINUE_SEARCH;
    }
    // SAFETY: caller-owned pointers.
    let (image_base, handler_data, control_pc) = unsafe {
        (
            (*dispatcher).image_base,
            (*dispatcher).handler_data,
            (*dispatcher).control_pc,
        )
    };
    let func_info = handler_data as *const FuncInfo3;
    if func_info.is_null() {
        return EXCEPTION_CONTINUE_SEARCH;
    }
    // SAFETY: handler_data points at a FuncInfo3 in mapped memory.
    let fi = unsafe { &*func_info };
    let func_entry = unsafe { (*dispatcher).function_entry };
    let func_begin = if func_entry.is_null() {
        0u64
    } else {
        image_base.saturating_add(u64::from(unsafe { (*func_entry).begin_address }))
    };

    // Determine the current state from the ip-to-state map.
    let state = ip_to_state(fi, image_base, func_begin, control_pc);

    // SAFETY: read the exception flags.
    let unwinding = unsafe { (*record).exception_flags & EXCEPTION_UNWINDING != 0 };

    if unwinding {
        // Walk the unwind map from `state` down to -1, invoking actions.
        if fi.disp_unwind_map != 0 {
            let base = func_info as usize;
            let map_ptr = (base as isize + fi.disp_unwind_map as isize) as *const UnwindMapEntry3;
            let mut current = state;
            while current >= 0 {
                // SAFETY: map_ptr points at unwind map entries.
                let entry = unsafe { &*map_ptr.offset(current as isize) };
                if entry.action != 0 {
                    let action = image_base.saturating_add(entry.action as u64);
                    // SAFETY: action is a code address in the image; MSVC unwind
                    // funclets expect the establisher frame in RCX.
                    let func: unsafe extern "win64" fn(u64) =
                        unsafe { std::mem::transmute(action) };
                    unsafe { func(establisher) };
                }
                if entry.to_state < 0 {
                    break;
                }
                current = entry.to_state;
                if current == state {
                    break;
                }
            }
        }
        let _ = establisher;
        return EXCEPTION_CONTINUE_SEARCH;
    }

    // Search pass: try-block + catch type matching.
    let _ = func_begin;
    let throw_params = {
        // SAFETY: record is non-null (checked at entry).
        let rec = unsafe { &*record };
        CppExceptionParameters {
            magic_number: rec.exception_information[0] as u32,
            padding: 0,
            p_exception_object: rec.exception_information[1] as u64,
            p_throw_info: rec.exception_information[2] as u64,
            p_throw_image_base: rec.exception_information[3] as u64,
        }
    };

    if throw_params.magic_number != EH_MAGIC_NUMBER1 {
        return EXCEPTION_CONTINUE_SEARCH;
    }
    if fi.n_try_blocks == 0 || fi.disp_try_block_map == 0 {
        return EXCEPTION_CONTINUE_SEARCH;
    }

    let base = func_info as usize;
    let try_map_ptr = (base as isize + fi.disp_try_block_map as isize) as *const TryBlockMapEntry3;

    // Resolve the thrown exception's catchable TypeDescriptors.
    let throw_image_base = throw_params.p_throw_image_base;
    let throw_info_ptr = throw_params.p_throw_info as *const ThrowInfo;
    let mut thrown_type_names: Vec<*const i8> = Vec::new();
    if !throw_info_ptr.is_null() && throw_image_base != 0 {
        // SAFETY: throw_info_ptr points at a ThrowInfo in mapped memory.
        let ti = unsafe { &*throw_info_ptr };
        if ti.p_catchable_type_array != 0 {
            let array_addr = throw_image_base as usize + ti.p_catchable_type_array as usize;
            // SAFETY: array_addr points at a CatchableTypeArray.
            let n =
                unsafe { (*(array_addr as *const CatchableTypeArray)).n_catchable_types } as usize;
            let offsets = array_addr + core::mem::size_of::<CatchableTypeArray>();
            for i in 0..n {
                // SAFETY: offsets array has n 32-bit RVAs.
                let rva = unsafe { *(offsets as *const i32).add(i) };
                if rva == 0 {
                    continue;
                }
                let ct_addr = throw_image_base as usize + rva as usize;
                // SAFETY: ct_addr points at a CatchableType.
                let ct = unsafe { &*(ct_addr as *const CatchableType) };
                if ct.p_type != 0 {
                    let td_addr = throw_image_base as usize + ct.p_type as usize;
                    let name =
                        crate::vcruntime::type_descriptor_name(td_addr as *const TypeDescriptor);
                    thrown_type_names.push(name);
                }
            }
        }
    }

    for t in 0..fi.n_try_blocks {
        // SAFETY: try_map_ptr points at n_try_blocks entries.
        let try_entry = unsafe { &*try_map_ptr.add(t as usize) };
        if state < try_entry.try_low || state > try_entry.try_high {
            continue;
        }
        if try_entry.n_catches <= 0 || try_entry.disp_handler_array == 0 {
            continue;
        }
        let handlers_ptr =
            (base as isize + try_entry.disp_handler_array as isize) as *const HandlerType3;
        for c in 0..try_entry.n_catches {
            // SAFETY: handlers_ptr points at n_catches entries.
            let ht = unsafe { &*handlers_ptr.add(c as usize) };
            let is_ellipsis = ht.disp_type == 0;
            let matches = if is_ellipsis {
                true
            } else {
                let catch_name = crate::vcruntime::type_descriptor_name(
                    (image_base as usize + ht.disp_type as usize) as *const TypeDescriptor,
                );
                if catch_name.is_null() {
                    false
                } else {
                    thrown_type_names.iter().any(|&thrown_name| {
                        if thrown_name.is_null() {
                            return false;
                        }
                        // Compare NUL-terminated decorated names.
                        let mut i = 0usize;
                        loop {
                            let a = unsafe { *thrown_name.add(i) };
                            let b = unsafe { *catch_name.add(i) };
                            if a != b {
                                return false;
                            }
                            if a == 0 {
                                return true;
                            }
                            i += 1;
                        }
                    })
                }
            };
            if matches {
                let target = image_base.saturating_add(ht.disp_of_handler as u64);
                if !dispatcher.is_null() {
                    // SAFETY: dispatcher is caller-owned and non-null.
                    unsafe { (*dispatcher).target_ip = target };
                }
                return EXCEPTION_EXECUTE_HANDLER;
            }
        }
    }

    EXCEPTION_CONTINUE_SEARCH
}

/// `__CxxFrameHandler4` — newer C++ handler.
///
/// Detects FH3-style metadata (magic number present) and delegates only in
/// that case. True FH4 metadata (compressed FuncInfo4) is not fully parsed
/// yet; this path validates the header and returns `EXCEPTION_CONTINUE_SEARCH`
/// explicitly rather than pretending to handle the exception.
pub extern "win64" fn cxx_frame_handler4(
    record: *mut ExceptionRecord,
    establisher: u64,
    context: *mut Context,
    dispatcher: *mut DispatcherContext,
) -> i32 {
    eprintln!(
        "[EH4] entry record={:p} establisher={:#x} context={:p} dispatcher={:p}",
        record, establisher, context, dispatcher
    );
    if record.is_null() || dispatcher.is_null() {
        eprintln!("[EH4] null record/dispatcher");
        return EXCEPTION_CONTINUE_SEARCH;
    }
    // SAFETY: caller-owned pointers.
    let (image_base, handler_data, control_pc) = unsafe {
        (
            (*dispatcher).image_base,
            (*dispatcher).handler_data,
            (*dispatcher).control_pc,
        )
    };
    if handler_data.is_null() {
        eprintln!("[EH4] null handler_data");
        return EXCEPTION_CONTINUE_SEARCH;
    }
    eprintln!(
        "[EH4] image_base={:#x} handler_data={:#x} control_pc={:#x}",
        image_base, handler_data as usize, control_pc
    );
    // SAFETY: read the first 4 bytes.
    let first = unsafe { *(handler_data as *const u32) };
    if first == EH_MAGIC_NUMBER1 || first == EH_MAGIC_NUMBER2 || first == EH_MAGIC_NUMBER3 {
        // FH3-compatible metadata reached through the FH4 entry point.
        return cxx_frame_handler3(record, establisher, context, dispatcher);
    }

    // True FH4 metadata (compressed). Parse it.
    // SAFETY: handler_data points at a FuncInfo4 in mapped memory.
    let mut p = handler_data as *const u8;
    let header = unsafe { *p };
    p = unsafe { p.add(1) };
    let is_catch = header & 0x01 != 0;
    let is_separated = header & 0x02 != 0;
    let bbt = header & 0x04 != 0;
    let has_unwind = header & 0x08 != 0;
    let has_try = header & 0x10 != 0;
    let _ehs = header & 0x20 != 0;
    let _no_except = header & 0x40 != 0;

    let mut bbt_flags = 0u32;
    if bbt {
        bbt_flags = read_compressed(&mut p);
    }
    let mut disp_unwind_map = 0i32;
    if has_unwind {
        disp_unwind_map = read_i32(&mut p);
    }
    let mut disp_try_block_map = 0i32;
    if has_try {
        disp_try_block_map = read_i32(&mut p);
    }
    let disp_ip_to_state_map = read_i32(&mut p);
    let mut disp_frame = 0u32;
    if is_catch {
        disp_frame = read_compressed(&mut p);
    }
    let _ = (bbt_flags, disp_frame);

    let func_entry = unsafe { (*dispatcher).function_entry };
    let func_begin = if func_entry.is_null() {
        0u64
    } else {
        image_base.saturating_add(u64::from(unsafe { (*func_entry).begin_address }))
    };

    // Resolve current state from the ip-to-state map.
    let state = ip_to_state_fh4(
        image_base,
        disp_ip_to_state_map,
        is_separated,
        func_begin,
        control_pc,
    );

    // Throw type names (same as FH3).
    let throw_params = {
        // SAFETY: record non-null.
        let rec = unsafe { &*record };
        eprintln!(
            "[EH4] record exception_information[0..4] = {:#x} {:#x} {:#x} {:#x}",
            rec.exception_information[0],
            rec.exception_information[1],
            rec.exception_information[2],
            rec.exception_information[3]
        );
        crate::x64_eh::CppExceptionParameters {
            magic_number: rec.exception_information[0] as u32,
            padding: 0,
            p_exception_object: rec.exception_information[1] as u64,
            p_throw_info: rec.exception_information[2] as u64,
            p_throw_image_base: rec.exception_information[3] as u64,
        }
    };
    let mut thrown_type_names: Vec<*const i8> = Vec::new();
    if throw_params.magic_number == EH_MAGIC_NUMBER1 {
        let throw_image_base = throw_params.p_throw_image_base;
        let throw_info_ptr = throw_params.p_throw_info as *const crate::x64_eh::ThrowInfo;
        if !throw_info_ptr.is_null() && throw_image_base != 0 {
            // SAFETY: throw_info_ptr points at a ThrowInfo.
            let ti = unsafe { &*throw_info_ptr };
            if ti.p_catchable_type_array != 0 {
                let array_addr = throw_image_base as usize + ti.p_catchable_type_array as usize;
                // SAFETY: array_addr points at CatchableTypeArray.
                let n = unsafe {
                    (*(array_addr as *const crate::x64_eh::CatchableTypeArray)).n_catchable_types
                } as usize;
                let offsets =
                    array_addr + core::mem::size_of::<crate::x64_eh::CatchableTypeArray>();
                for i in 0..n {
                    // SAFETY: offsets array has n entries.
                    let rva = unsafe { *(offsets as *const i32).add(i) };
                    if rva == 0 {
                        continue;
                    }
                    let ct_addr = throw_image_base as usize + rva as usize;
                    // SAFETY: ct_addr points at CatchableType.
                    let ct = unsafe { &*(ct_addr as *const crate::x64_eh::CatchableType) };
                    if ct.p_type != 0 {
                        let td_addr = throw_image_base as usize + ct.p_type as usize;
                        let name = crate::vcruntime::type_descriptor_name(
                            td_addr as *const crate::x64_eh::TypeDescriptor,
                        );
                        thrown_type_names.push(name);
                    }
                }
            }
        }
    }

    let unwinding = unsafe { (*record).exception_flags & EXCEPTION_UNWINDING != 0 };

    if unwinding {
        // Walk the unwind map from `state` down to 0.
        if disp_unwind_map != 0 {
            let map_ptr = image_base.saturating_add(disp_unwind_map as u64) as *const u8;
            // parse count
            let mut q = map_ptr;
            let count = read_compressed(&mut q) as usize;
            // parse entries into a vec
            let mut entries: Vec<(u8, i32, u32)> = Vec::with_capacity(count);
            for _ in 0..count {
                let first = read_compressed(&mut q);
                let typ = (first & 0b11) as u8;
                let _next_offset = first >> 2;
                let mut action = 0i32;
                let mut object = 0u32;
                match typ {
                    1 | 2 => {
                        action = read_i32(&mut q);
                        object = read_compressed(&mut q);
                    }
                    3 => {
                        action = read_i32(&mut q);
                    }
                    _ => {}
                }
                entries.push((typ, action, object));
            }
            let mut cur = state;
            while cur >= 0 && (cur as usize) < entries.len() {
                let (typ, action, object) = entries[cur as usize];
                if action != 0 {
                    let func = image_base.saturating_add(action as u64);
                    match typ {
                        1 => {
                            // DtorWithObj: object is a frame offset to the object.
                            let obj = establisher.wrapping_add(object as u64);
                            // SAFETY: func is a code address; MSVC dtor funclet
                            // expects (frame, object) in RCX/RDX.
                            let f: unsafe extern "win64" fn(u64, u64) =
                                unsafe { std::mem::transmute(func) };
                            unsafe { f(establisher, obj) };
                        }
                        2 => {
                            // DtorWithPtrToObj: object is a frame offset to a
                            // pointer to the object.
                            let ptr_slot = establisher.wrapping_add(object as u64);
                            let obj = unsafe { *(ptr_slot as *const u64) };
                            let f: unsafe extern "win64" fn(u64, u64) =
                                unsafe { std::mem::transmute(func) };
                            unsafe { f(establisher, obj) };
                        }
                        3 => {
                            // RVA type: action knows where the object is.
                            let f: unsafe extern "win64" fn(u64) =
                                unsafe { std::mem::transmute(func) };
                            unsafe { f(establisher) };
                        }
                        _ => {}
                    }
                }
                cur -= 1;
            }
        }
        let _ = context;
        return EXCEPTION_CONTINUE_SEARCH;
    }

    // Search pass.
    if has_try && disp_try_block_map != 0 {
        let map_ptr = image_base.saturating_add(disp_try_block_map as u64) as *const u8;
        let mut q = map_ptr;
        let n_try = read_compressed(&mut q) as usize;
        for _ in 0..n_try {
            let try_low = read_compressed(&mut q) as i32;
            let try_high = read_compressed(&mut q) as i32;
            let _catch_high = read_compressed(&mut q);
            let disp_handler_array = read_i32(&mut q);
            if state < try_low || state > try_high {
                continue;
            }
            if disp_handler_array == 0 {
                continue;
            }
            let harr_ptr = image_base.saturating_add(disp_handler_array as u64) as *const u8;
            let mut hq = harr_ptr;
            let n_handlers = read_compressed(&mut hq) as usize;
            for _ in 0..n_handlers {
                let hh = unsafe { *hq };
                hq = unsafe { hq.add(1) };
                let adj = hh & 0x01 != 0;
                let disp_type_present = hh & 0x02 != 0;
                let disp_catch_obj_present = hh & 0x04 != 0;
                let cont_is_rva = hh & 0x08 != 0;
                let cont_addr = (hh >> 4) & 0x03;
                let mut adjectives = 0u32;
                if adj {
                    adjectives = read_compressed(&mut hq);
                }
                let mut catch_disp_type = 0i32;
                if disp_type_present {
                    catch_disp_type = read_i32(&mut hq);
                }
                let mut _disp_catch_obj = 0u32;
                if disp_catch_obj_present {
                    _disp_catch_obj = read_compressed(&mut hq);
                }
                let disp_of_handler = read_i32(&mut hq);
                // continuation addresses
                for _ in 0..cont_addr {
                    if cont_is_rva {
                        let _ = read_i32(&mut hq);
                    } else {
                        let _ = read_compressed(&mut hq);
                    }
                }
                let _ = (adjectives, _disp_catch_obj);

                let is_ellipsis = !disp_type_present; // no type descriptor
                let matches = if is_ellipsis {
                    true
                } else {
                    let catch_name = crate::vcruntime::type_descriptor_name(
                        image_base.saturating_add(catch_disp_type as u64)
                            as *const crate::x64_eh::TypeDescriptor,
                    );
                    if catch_name.is_null() {
                        false
                    } else {
                        thrown_type_names.iter().any(|&thrown_name| {
                            if thrown_name.is_null() {
                                return false;
                            }
                            let mut i = 0usize;
                            loop {
                                let a = unsafe { *thrown_name.add(i) };
                                let b = unsafe { *catch_name.add(i) };
                                if a != b {
                                    return false;
                                }
                                if a == 0 {
                                    return true;
                                }
                                i += 1;
                            }
                        })
                    }
                };
                if matches {
                    let target = image_base.saturating_add(disp_of_handler as u64);
                    if !dispatcher.is_null() {
                        unsafe { (*dispatcher).target_ip = target };
                    }
                    return EXCEPTION_EXECUTE_HANDLER;
                }
            }
        }
    }

    let _ = (establisher, context, disp_ip_to_state_map);
    EXCEPTION_CONTINUE_SEARCH
}

fn read_compressed(p: &mut *const u8) -> u32 {
    // .NET compressed integer scheme used by FH4.
    const NEG: [i8; 16] = [
        -1, -2, -1, -3, -1, -2, -1, -4, -1, -2, -1, -3, -1, -2, -1, -5,
    ];
    const SHIFT: [u32; 16] = [
        32 - 7,
        32 - 14,
        32 - 7,
        32 - 21,
        32 - 7,
        32 - 14,
        32 - 7,
        32 - 28,
        32 - 7,
        32 - 14,
        32 - 7,
        32 - 21,
        32 - 7,
        32 - 14,
        32 - 7,
        0,
    ];
    // SAFETY: caller ensures readable memory.
    let length_bits = unsafe { **p } & 0x0F;
    let neg = NEG[length_bits as usize] as isize;
    let shift = SHIFT[length_bits as usize];
    // read u32 at p - neg - 4
    let addr = unsafe { p.offset(-neg - 4) } as *const u32;
    let result = unsafe { addr.read_unaligned() };
    let result = result >> shift;
    // advance p by -neg (neg is negative, so subtract neg = add |neg|)
    unsafe { *p = p.offset(-neg) };
    result
}

fn read_i32(p: &mut *const u8) -> i32 {
    // SAFETY: caller ensures readable memory.
    let v = unsafe { (*p as *const i32).read_unaligned() };
    unsafe { *p = p.add(4) };
    v
}

fn ip_to_state_fh4(
    image_base: u64,
    disp_ip_to_state_map: i32,
    is_separated: bool,
    func_begin: u64,
    control_pc: u64,
) -> i32 {
    if disp_ip_to_state_map == 0 {
        return -1;
    }
    if !is_separated {
        let map_ptr = image_base.saturating_add(disp_ip_to_state_map as u64) as *const u8;
        let mut q = map_ptr;
        let count = read_compressed(&mut q) as usize;
        let mut prev_ip = 0u32;
        let relative_pc = control_pc.saturating_sub(func_begin);
        let relative_pc = u32::try_from(relative_pc).unwrap_or(u32::MAX);
        let mut best_state: i32 = -1;
        let mut best_ip: u32 = 0;
        let mut matched = false;
        for _ in 0..count {
            let ip_delta = read_compressed(&mut q);
            let state_enc = read_compressed(&mut q);
            let ip = prev_ip + ip_delta;
            prev_ip = ip;
            let state = state_enc as i32 - 1;
            if ip <= relative_pc && (!matched || ip >= best_ip) {
                best_ip = ip;
                best_state = state;
                matched = true;
            }
        }
        if !matched {
            -1
        } else {
            best_state
        }
    } else {
        // Separated: parse SepIPtoStateMap, find segment, then parse its ip map.
        let sep_ptr = image_base.saturating_add(disp_ip_to_state_map as u64) as *const u8;
        let mut q = sep_ptr;
        let count = read_compressed(&mut q) as usize;
        // collect segments
        let mut segs: Vec<(u32, i32)> = Vec::with_capacity(count);
        for _ in 0..count {
            let addr_start = read_i32(&mut q) as u32; // RVA
            let disp_map = read_i32(&mut q);
            segs.push((addr_start, disp_map));
        }
        // find segment containing control_pc
        let pc_rva = control_pc.saturating_sub(image_base) as u32;
        let mut chosen: Option<(u32, i32)> = None;
        for (i, (addr, disp)) in segs.iter().enumerate() {
            let next_start = segs.get(i + 1).map(|s| s.0).unwrap_or(u32::MAX);
            if pc_rva >= *addr && pc_rva < next_start {
                chosen = Some((*addr, *disp));
                break;
            }
        }
        if chosen.is_none() && !segs.is_empty() {
            chosen = Some(*segs.last().unwrap());
        }
        let (addr_start, disp_map) = match chosen {
            Some(v) => v,
            None => return -1,
        };
        let func_start = image_base.saturating_add(addr_start as u64);
        let map_ptr = image_base.saturating_add(disp_map as u64) as *const u8;
        let mut q = map_ptr;
        let count = read_compressed(&mut q) as usize;
        let mut prev_ip = 0u32;
        let relative_pc = control_pc.saturating_sub(func_start);
        let relative_pc = u32::try_from(relative_pc).unwrap_or(u32::MAX);
        let mut best_state: i32 = -1;
        let mut best_ip: u32 = 0;
        let mut matched = false;
        for _ in 0..count {
            let ip_delta = read_compressed(&mut q);
            let state_enc = read_compressed(&mut q);
            let ip = prev_ip + ip_delta;
            prev_ip = ip;
            let state = state_enc as i32 - 1;
            if ip <= relative_pc && (!matched || ip >= best_ip) {
                best_ip = ip;
                best_state = state;
                matched = true;
            }
        }
        if !matched {
            -1
        } else {
            best_state
        }
    }
}

fn ip_to_state(fi: &FuncInfo3, _image_base: u64, func_begin: u64, control_pc: u64) -> i32 {
    if fi.n_ip_map_entries == 0 || fi.disp_ip_to_state_map == 0 {
        return -1;
    }
    let base = (fi as *const FuncInfo3) as usize;
    let map_ptr = (base as isize + fi.disp_ip_to_state_map as isize) as *const IpToStateMapEntry;
    // The `ip` field in each entry is relative to the start of the function
    // (func_begin), not an absolute VA. Convert the control PC accordingly.
    let relative_pc = control_pc.saturating_sub(func_begin);
    let relative_pc = u32::try_from(relative_pc).unwrap_or(u32::MAX);
    let mut best: i32 = -1;
    let mut best_ip: u32 = 0;
    let mut matched = false;
    for i in 0..fi.n_ip_map_entries {
        // SAFETY: map_ptr points at n_ip_map_entries entries.
        let entry = unsafe { &*map_ptr.add(i as usize) };
        if entry.ip <= relative_pc && (!matched || entry.ip >= best_ip) {
            best_ip = entry.ip;
            best = entry.state;
            matched = true;
        }
    }
    if !matched {
        -1
    } else {
        best
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::x64_eh::{FuncInfo3, IpToStateMapEntry};

    #[repr(C)]
    struct MapBuf {
        fi: FuncInfo3,
        map: [IpToStateMapEntry; 2],
    }

    #[test]
    fn ip_to_state_uses_relative_pc() {
        let mut buf = MapBuf {
            fi: FuncInfo3::default(),
            map: [
                IpToStateMapEntry { ip: 0, state: -1 },
                IpToStateMapEntry { ip: 0x10, state: 2 },
            ],
        };
        buf.fi.n_ip_map_entries = 2;
        buf.fi.disp_ip_to_state_map = core::mem::size_of::<FuncInfo3>() as i32;
        let func_begin = 0x1000u64;
        // control PC 0x1005 -> relative 5 -> state -1
        assert_eq!(ip_to_state(&buf.fi, 0, func_begin, func_begin + 5), -1);
        // control PC 0x1015 -> relative 21 -> state 2
        assert_eq!(ip_to_state(&buf.fi, 0, func_begin, func_begin + 0x15), 2);
    }
}

// ---------------------------------------------------------------------------
// _CxxThrowException
// ---------------------------------------------------------------------------

/// `_CxxThrowException(void *pExceptionObject, _ThrowInfo *pThrowInfo)`.
///
/// Naked entry: capture the caller's return address (third argument slot) so
/// the in-flight exception record can carry the image base of the module that
/// actually threw, then delegate to the implementation.
#[unsafe(naked)]
pub extern "win64" fn cxx_throw_exception(_object: *mut c_void, _throw_info: *const c_void) -> ! {
    core::arch::naked_asm!(
        "mov r8, [rsp]",
        "jmp {}",
        sym cxx_throw_exception_impl,
    )
}

/// Implementation of `_CxxThrowException`. `return_address` is the caller's
/// return address, used to recover the throwing module's image base.
pub extern "win64" fn cxx_throw_exception_impl(
    object: *mut c_void,
    throw_info: *const c_void,
    return_address: *const c_void,
) -> ! {
    let mut image_base: u64 = 0;
    // SAFETY: rtl_lookup_function_entry writes the resolved image base.
    let _ = crate::unwind::rtl_lookup_function_entry(
        return_address as u64,
        &mut image_base,
        std::ptr::null_mut(),
    );
    eprintln!(
        "[netherite] CxxThrowException: return_address=0x{:x} \
         image_base=0x{image_base:x} rva=0x{:x}",
        return_address as usize,
        (return_address as u64).wrapping_sub(image_base)
    );
    let params = [
        EH_MAGIC_NUMBER1 as usize,
        object as usize,
        throw_info as usize,
        image_base as usize,
    ];
    x64_eh::raise_exception(EH_EXCEPTION_NUMBER, 0, 4, params.as_ptr())
}
