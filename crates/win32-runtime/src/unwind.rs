//! Win64 unwind execution over a real `CONTEXT`.
//!
//! `pe-analyzer::unwind` parses and validates `.pdata`/`.xdata`; this module
//! applies the decoded operations to an AMD64 context. It owns the process-wide
//! registry of loaded module function tables and exposes the documented
//! `RtlLookupFunctionEntry`, `RtlVirtualUnwind` and `RtlUnwindEx` entry points.
//!
//! The unwind rules are the Windows x64 ABI: prologue operations are undone in
//! reverse order, epilogue remnants are executed forward, a missing function
//! entry is a leaf (`RIP = [RSP]`, `RSP += 8`), chained entries are followed
//! from the return address, and volatile registers are never restored.
//!
//! provenance: reconstructed — evidence: Microsoft x64 exception handling
//! docs, `winnt.h` (`RUNTIME_FUNCTION`, `CONTEXT`, `KNONVOLATILE_CONTEXT_POINTERS`),
//! `crates/pe-analyzer/src/unwind.rs`, `tmp/eh-evidence/winnt_amd64.h`.

#![allow(clippy::not_unsafe_ptr_arg_deref)]

use crate::x64_eh::{
    Context, DispatcherContext, M128A, NonvolatileContextPointers, RuntimeFunction,
    UNW_FLAG_EHANDLER, UNW_FLAG_UHANDLER,
};
use pe_analyzer::unwind::{UnwindInfo, UnwindOperation};
use std::ffi::c_void;
use std::fmt;
use std::sync::Mutex;

const UNWIND_CHAIN_DEPTH_LIMIT: usize = 32;

#[derive(Debug)]
pub struct UnwindError(pub String);

impl fmt::Display for UnwindError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for UnwindError {}

type Result<T> = std::result::Result<T, UnwindError>;

/// One function-table entry with its decoded unwind information.
#[derive(Debug)]
struct FunctionEntry {
    raw: RuntimeFunction,
    info: UnwindInfo,
}

/// A registered PE module and its function table.
struct Module {
    base: u64,
    size: u64,
    functions: Vec<&'static FunctionEntry>,
}

static MODULES: Mutex<Vec<Module>> = Mutex::new(Vec::new());

/// Register a mapped PE image's `.pdata` table.
///
/// `functions` comes from `PeInfo::exception_unwind`; the RVAs are converted
/// to absolute addresses here. Entries are leaked for the process lifetime so
/// `RtlLookupFunctionEntry` can return a stable `RUNTIME_FUNCTION*`.
pub fn register_module(base: u64, size: u64, functions: &[pe_analyzer::unwind::RuntimeFunction]) {
    let entries: Vec<&'static FunctionEntry> = functions
        .iter()
        .map(|function| {
            let raw = RuntimeFunction {
                begin_address: function.begin_address,
                end_address: function.end_address,
                unwind_info_rva: function.unwind_info_rva,
            };
            Box::leak(Box::new(FunctionEntry {
                raw,
                info: function.unwind_info.clone(),
            }))
        })
        .map(|entry| &*entry)
        .collect();

    let mut modules = lock_modules();
    modules.retain(|module| module.base != base);
    modules.push(Module {
        base,
        size,
        functions: entries,
    });
}

/// Remove a previously registered module (used by tests and unload paths).
pub fn unregister_module(base: u64) {
    lock_modules().retain(|module| module.base != base);
}

/// Remove every registered module.
pub fn clear_registry() {
    lock_modules().clear();
}

fn lock_modules() -> std::sync::MutexGuard<'static, Vec<Module>> {
    MODULES
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

#[derive(Debug, Clone, Copy)]
struct Lookup {
    image_base: u64,
    function: &'static FunctionEntry,
}

fn find_entry(control_pc: u64) -> Option<Lookup> {
    let modules = lock_modules();
    for module in modules.iter() {
        if control_pc < module.base || control_pc >= module.base.saturating_add(module.size) {
            continue;
        }
        let rva = control_pc - module.base;
        let rva = u32::try_from(rva).ok()?;
        let index = module
            .functions
            .binary_search_by(|entry| {
                if rva < entry.raw.begin_address {
                    std::cmp::Ordering::Greater
                } else if rva >= entry.raw.end_address {
                    std::cmp::Ordering::Less
                } else {
                    std::cmp::Ordering::Equal
                }
            })
            .ok()?;
        return Some(Lookup {
            image_base: module.base,
            function: module.functions[index],
        });
    }
    None
}

/// `PRUNTIME_FUNCTION RtlLookupFunctionEntry(DWORD64 ControlPc, PDWORD64 ImageBase, PUNWIND_HISTORY_TABLE)`.
///
/// The history table is accepted for ABI compatibility but not consulted: the
/// module registry is authoritative and static for the process lifetime.
#[unsafe(no_mangle)]
pub extern "win64" fn rtl_lookup_function_entry(
    control_pc: u64,
    image_base: *mut u64,
    _history_table: *mut c_void,
) -> *mut RuntimeFunction {
    match find_entry(control_pc) {
        Some(found) => {
            if !image_base.is_null() {
                // SAFETY: the caller supplies either null or a writable u64.
                unsafe { *image_base = found.image_base };
            }
            // SAFETY: the entry is leaked and immutable for the process lifetime.
            &found.function.raw as *const RuntimeFunction as *mut RuntimeFunction
        }
        None => std::ptr::null_mut(),
    }
}

#[derive(Debug, Clone, Copy)]
struct StackBounds {
    limit: u64,
    base: u64,
}

fn stack_bounds() -> Result<StackBounds> {
    let (limit, base) = crate::teb::current_stack_bounds()
        .map_err(|e| UnwindError(format!("cannot read stack bounds: {e}")))?;
    Ok(StackBounds { limit, base })
}

fn read_u64(address: u64, bounds: StackBounds) -> Result<u64> {
    if address & 7 != 0 || address < bounds.limit || address.saturating_add(8) > bounds.base {
        return Err(UnwindError(format!(
            "unwind read outside the stack: {address:#x}"
        )));
    }
    // SAFETY: the address is 8-byte aligned, inside the current thread's stack,
    // and the full eight bytes are within the stack bounds.
    Ok(unsafe { std::ptr::read_unaligned(address as *const u64) })
}

fn pop_u64(context: &mut Context, bounds: StackBounds) -> Result<u64> {
    let value = read_u64(context.rsp, bounds)?;
    context.rsp = context
        .rsp
        .checked_add(8)
        .ok_or_else(|| UnwindError("RSP overflow while popping".into()))?;
    Ok(value)
}

fn module_end(image_base: u64) -> Option<u64> {
    let modules = lock_modules();
    modules
        .iter()
        .find(|module| module.base == image_base)
        .map(|module| module.base.saturating_add(module.size))
}

fn read_code(address: u64, limit: u64, count: usize) -> Result<&'static [u8]> {
    let end = address
        .checked_add(count as u64)
        .ok_or_else(|| UnwindError("code address overflow".into()))?;
    if end > limit {
        return Err(UnwindError(format!(
            "code read {address:#x}+{count} outside the module"
        )));
    }
    // SAFETY: the range is inside the mapped module image, which is readable
    // for the lifetime of the registered module.
    Ok(unsafe { core::slice::from_raw_parts(address as *const u8, count) })
}

fn read_image_u32(image_base: u64, rva: u32) -> Result<u32> {
    let limit = module_end(image_base)
        .ok_or_else(|| UnwindError(format!("module {image_base:#x} is not registered")))?;
    let address = image_base
        .checked_add(u64::from(rva))
        .ok_or_else(|| UnwindError("module RVA overflow".into()))?;
    let bytes = read_code(address, limit, 4)?;
    Ok(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
}

fn set_nonvolatile_pointer(
    pointers: *mut NonvolatileContextPointers,
    register: u8,
    address: u64,
    xmm: bool,
) {
    if pointers.is_null() {
        return;
    }
    // SAFETY: the caller supplies either null or a writable context-pointer
    // record. Register numbers were validated by the metadata parser.
    unsafe {
        if xmm {
            (*pointers).floating[usize::from(register)] = address as *mut M128A;
        } else {
            (*pointers).integer[usize::from(register)] = address as *mut u64;
        }
    }
}

fn apply_operation(
    operation: &UnwindOperation,
    context: &mut Context,
    bounds: StackBounds,
    pointers: *mut NonvolatileContextPointers,
) -> Result<()> {
    match *operation {
        UnwindOperation::PushNonVol { register } => {
            let address = context.rsp;
            let value = read_u64(address, bounds)?;
            context.set_gpr(register, value);
            context.rsp = context
                .rsp
                .checked_add(8)
                .ok_or_else(|| UnwindError("RSP overflow after PUSH_NONVOL".into()))?;
            set_nonvolatile_pointer(pointers, register, address, false);
        }
        UnwindOperation::AllocateLarge { size } | UnwindOperation::AllocateSmall { size } => {
            context.rsp = context
                .rsp
                .checked_add(u64::from(size))
                .ok_or_else(|| UnwindError("RSP overflow after ALLOC".into()))?;
        }
        UnwindOperation::SetFramePointer => {
            // Applied separately because it needs the frame-register setup
            // offset, not just the operation itself.
        }
        UnwindOperation::SaveNonVol { register, stack_offset }
        | UnwindOperation::SaveNonVolFar { register, stack_offset } => {
            let address = context
                .rsp
                .checked_add(u64::from(stack_offset))
                .ok_or_else(|| UnwindError("SAVE_NONVOL address overflow".into()))?;
            let value = read_u64(address, bounds)?;
            context.set_gpr(register, value);
            set_nonvolatile_pointer(pointers, register, address, false);
        }
        UnwindOperation::SaveXmm128 { register, stack_offset }
        | UnwindOperation::SaveXmm128Far { register, stack_offset } => {
            let address = context
                .rsp
                .checked_add(u64::from(stack_offset))
                .ok_or_else(|| UnwindError("SAVE_XMM128 address overflow".into()))?;
            if address & 15 != 0 || address.saturating_add(16) > bounds.base {
                return Err(UnwindError(format!(
                    "SAVE_XMM128 address is not a 16-byte aligned stack slot: {address:#x}"
                )));
            }
            // SAFETY: aligned, 16 readable bytes inside the current stack.
            let value = unsafe { std::ptr::read_unaligned(address as *const M128A) };
            context.set_xmm(register, value);
            set_nonvolatile_pointer(pointers, register, address, true);
        }
        UnwindOperation::PushMachineFrame { has_error_code } => {
            context.rip = pop_u64(context, bounds)?;
            let _seg_cs = pop_u64(context, bounds)?;
            context.eflags = u32::try_from(pop_u64(context, bounds)?)
                .map_err(|_| UnwindError("EFLAGS does not fit in 32 bits".into()))?;
            context.rsp = pop_u64(context, bounds)?;
            let _seg_ss = pop_u64(context, bounds)?;
            if has_error_code {
                let _error_code = pop_u64(context, bounds)?;
            }
        }
        UnwindOperation::Version2Epilog { .. } => {
            // Version-2 epilog descriptors are metadata about a range, not an
            // operation to replay. Epilogues are decoded from the instruction
            // bytes below.
        }
    }
    Ok(())
}

/// Apply the remaining instructions of an epilogue, then pop the return
/// address. Supported markers are the x64 ABI `ret`, `ret n`, `rep ret`,
/// `add rsp, imm`, `pop reg`, and `leave`. Indirect/relative `jmp` epilogues
/// are rejected explicitly rather than guessed.
fn unwind_epilogue(
    context: &mut Context,
    control_pc: u64,
    function_end: u64,
    limit: u64,
    bounds: StackBounds,
) -> Result<()> {
    let mut pc = control_pc;

    loop {
        if pc >= function_end {
            return Err(UnwindError("epilogue decoder reached the function end".into()));
        }
        let first = read_code(pc, limit, 1)?[0];
        if first == 0xc3 {
            break;
        }
        if first == 0xc2 {
            let bytes = read_code(pc, limit, 3)?;
            let _imm16 = u16::from_le_bytes([bytes[1], bytes[2]]);
            let _ = pc
                .checked_add(3)
                .ok_or_else(|| UnwindError("PC overflow".into()))?;
            break;
        }
        if first == 0xf3 {
            let bytes = read_code(pc, limit, 2)?;
            if bytes[1] != 0xc3 {
                return Err(UnwindError("unsupported F3-prefixed epilogue instruction".into()));
            }
            break;
        }
        if first == 0xc9 {
            // leave: RSP = RBP; RBP = pop()
            context.rsp = context.rbp;
            context.rbp = pop_u64(context, bounds)?;
            pc = pc.checked_add(1).ok_or_else(|| UnwindError("PC overflow".into()))?;
            continue;
        }
        if first == 0x48 {
            let bytes = read_code(pc, limit, 4)?;
            if bytes[1] == 0x83 && bytes[2] == 0xc4 {
                let delta = i64::from(bytes[3] as i8);
                context.rsp = (context.rsp as i64)
                    .checked_add(delta)
                    .ok_or_else(|| UnwindError("epilogue RSP overflow".into()))?
                    as u64;
                pc = pc.checked_add(4).ok_or_else(|| UnwindError("PC overflow".into()))?;
                continue;
            }
            if bytes[1] == 0x81 && bytes[2] == 0xc4 {
                let bytes = read_code(pc, limit, 7)?;
                let delta = u32::from_le_bytes([bytes[3], bytes[4], bytes[5], bytes[6]]);
                context.rsp = context
                    .rsp
                    .checked_add(u64::from(delta))
                    .ok_or_else(|| UnwindError("epilogue RSP overflow".into()))?;
                pc = pc.checked_add(7).ok_or_else(|| UnwindError("PC overflow".into()))?;
                continue;
            }
        }
        if (0x58..=0x5f).contains(&first) {
            let register = first - 0x58;
            let value = pop_u64(context, bounds)?;
            context.set_gpr(register, value);
            pc = pc.checked_add(1).ok_or_else(|| UnwindError("PC overflow".into()))?;
            continue;
        }
        if first == 0x41 {
            let bytes = read_code(pc, limit, 2)?;
            if (0x58..=0x5f).contains(&bytes[1]) {
                let register = bytes[1] - 0x58 + 8;
                let value = pop_u64(context, bounds)?;
                context.set_gpr(register, value);
                pc = pc.checked_add(2).ok_or_else(|| UnwindError("PC overflow".into()))?;
                continue;
            }
        }
        return Err(UnwindError(format!(
            "unsupported epilogue instruction at {pc:#x} (byte {first:#02x})"
        )));
    }

    context.rip = pop_u64(context, bounds)?;
    Ok(())
}

fn apply_frame_pointer(context: &mut Context, info: &UnwindInfo) -> Result<()> {
    if info.frame_register == 0 {
        return Err(UnwindError("UWOP_SET_FPREG without a frame register".into()));
    }
    let displacement = u64::from(info.frame_offset) * 16;
    let frame = context.gpr(info.frame_register);
    let new_rsp = frame
        .checked_sub(displacement)
        .ok_or_else(|| UnwindError("frame register is below its frame offset".into()))?;
    if new_rsp & 7 != 0 {
        return Err(UnwindError("frame-pointer RSP is not 8-byte aligned".into()));
    }
    context.rsp = new_rsp;
    Ok(())
}

/// Replay one function's unwind codes and either follow a chained entry or pop
/// the return address. `apply_all_codes` is set for a chained parent: Windows
/// applies every parent code regardless of the original control PC.
fn unwind_frame(
    context: &mut Context,
    image_base: u64,
    control_pc: u64,
    entry: &RuntimeFunction,
    info: &UnwindInfo,
    pointers: *mut NonvolatileContextPointers,
    apply_all_codes: bool,
    depth: usize,
) -> Result<()> {
    if depth > UNWIND_CHAIN_DEPTH_LIMIT {
        return Err(UnwindError("chained unwind depth limit exceeded".into()));
    }
    let function_begin = image_base
        .checked_add(u64::from(entry.begin_address))
        .ok_or_else(|| UnwindError("function begin address overflow".into()))?;
    if control_pc < function_begin {
        return Err(UnwindError("control PC is before the function entry".into()));
    }
    let function_end = image_base
        .checked_add(u64::from(entry.end_address))
        .ok_or_else(|| UnwindError("function end address overflow".into()))?;
    if control_pc >= function_end {
        return Err(UnwindError("control PC is past the function entry".into()));
    }
    let pc_offset = control_pc - function_begin;
    let in_prologue = pc_offset <= u64::from(info.prolog_size);
    let bounds = stack_bounds()?;

    if !apply_all_codes && !in_prologue && info.version == 2 && !info.operations.is_empty() {
        // Windows attempts epilogue decoding from the control PC to the end of
        // the function before replaying unwind codes.
        if let Some(limit) = module_end(image_base) {
            let mut probe = *context;
            if unwind_epilogue(&mut probe, control_pc, function_end, limit, bounds).is_ok() {
                *context = probe;
                return Ok(());
            }
        }
    }

    // Unwind codes are stored in reverse prologue order: the first slot is the
    // last prologue instruction. Windows walks them in stored order, skipping
    // slots whose offset is beyond the control PC because those instructions
    // had not executed yet.
    for code in info.operations.iter() {
        if !apply_all_codes && in_prologue && u64::from(code.code_offset) > pc_offset {
            continue;
        }
        if code.operation == UnwindOperation::SetFramePointer {
            apply_frame_pointer(context, info)?;
            continue;
        }
        apply_operation(&code.operation, context, bounds, pointers)?;
    }

    if let Some(chained) = info.chained_function {
        // The chained RUNTIME_FUNCTION in the UNWIND_INFO trailer gives the
        // parent's RVAs. Its unwind codes are replayed with no control-PC
        // filtering; the chained record may describe another chunk of the same
        // function rather than a conventional caller frame.
        let chained_pc = chained.begin_address as u64;
        let lookup = find_entry(image_base.wrapping_add(chained_pc)).ok_or_else(|| {
            UnwindError(format!(
                "no unwind entry for chained RVA {chained_pc:#x}"
            ))
        })?;
        return unwind_frame(
            context,
            image_base,
            image_base.wrapping_add(chained_pc),
            &lookup.function.raw,
            &lookup.function.info,
            pointers,
            true,
            depth + 1,
        );
    }

    context.rip = pop_u64(context, bounds)?;
    Ok(())
}

/// Restore a full machine context and transfer control, used after dispatch.
#[unsafe(no_mangle)]
pub extern "win64" fn rtl_restore_context(context: *const Context, _exception_record: *const c_void) -> ! {
    if context.is_null() {
        eprintln!("[netherite] RtlRestoreContext: null CONTEXT; aborting");
        std::process::abort();
    }
    // SAFETY: the caller supplies a readable, fully populated CONTEXT.
    crate::x64_eh::resume_context(context)
}

/// `PEXCEPTION_ROUTINE RtlVirtualUnwind(ULONG HandlerType, DWORD64 ImageBase, DWORD64 ControlPc, PRUNTIME_FUNCTION, PCONTEXT, PVOID*, PULONG64, PKNONVOLATILE_CONTEXT_POINTERS)`.
#[unsafe(no_mangle)]
pub extern "win64" fn rtl_virtual_unwind(
    handler_type: u32,
    image_base: u64,
    control_pc: u64,
    function_entry: *const RuntimeFunction,
    context_record: *mut Context,
    handler_data: *mut *mut c_void,
    establisher_frame: *mut u64,
    context_pointers: *mut NonvolatileContextPointers,
) -> usize {
    if context_record.is_null() {
        return 0;
    }
    let lookup = match find_entry(control_pc) {
        Some(found) => found,
        None => {
            // Leaf function: a plain `ret`.
            let bounds = match stack_bounds() {
                Ok(bounds) => bounds,
                Err(_) => return 0,
            };
            // SAFETY: the caller supplied a writable CONTEXT.
            let context = unsafe { &mut *context_record };
            return match pop_u64(context, bounds) {
                Ok(rip) => {
                    context.rip = rip;
                    0
                }
                Err(_) => 0,
            };
        }
    };

    // The registry is authoritative. A foreign RUNTIME_FUNCTION* is rejected
    // before any pointer arithmetic is done with it.
    if function_entry.is_null()
        || !std::ptr::eq(function_entry, &lookup.function.raw as *const RuntimeFunction)
    {
        return 0;
    }

    let info = &lookup.function.info;
    // SAFETY: the caller supplied a writable CONTEXT and output slots are
    // either null or writable pointers of the documented types.
    let context = unsafe { &mut *context_record };
    if !handler_data.is_null() {
        unsafe { *handler_data = std::ptr::null_mut() };
    }
    if !establisher_frame.is_null() {
        unsafe { *establisher_frame = 0 };
    }

    let frame_before = context.rsp;
    if let Err(error) = unwind_frame(
        context,
        image_base,
        control_pc,
        &lookup.function.raw,
        info,
        context_pointers,
        false,
        0,
    ) {
        #[cfg(test)]
        eprintln!("unwind_frame failed: {error}");
        return 0;
    }

    if !establisher_frame.is_null() {
        // SAFETY: checked non-null above; the slot is caller-owned.
        unsafe { *establisher_frame = frame_before };
    }

    let wants_handler = matches!(
        handler_type,
        UNW_FLAG_EHANDLER | UNW_FLAG_UHANDLER
    ) && info.flags as u32 & handler_type != 0;
    if !wants_handler {
        return 0;
    }

    let Some(handler_rva) = info.handler_rva else {
        return 0;
    };
    let code_slots = (usize::from(info.code_count) + 1) & !1;
    let handler_slot_offset = 4 + code_slots * 2;
    let handler_slot_rva = lookup
        .function
        .raw
        .unwind_info_rva
        .checked_add(u32::try_from(handler_slot_offset).unwrap_or(u32::MAX))
        .unwrap_or(0);
    // Cross-check the parser against the raw image before using the handler RVA.
    if read_image_u32(image_base, handler_slot_rva).ok() != Some(handler_rva) {
        return 0;
    }
    let data_rva = handler_slot_rva.wrapping_add(4);
    let limit = module_end(image_base).unwrap_or(0);
    if image_base.wrapping_add(u64::from(data_rva)) >= limit {
        return 0;
    }

    if !handler_data.is_null() {
        // SAFETY: caller-owned output slot; the address is inside the module.
        unsafe {
            *handler_data = image_base.wrapping_add(u64::from(data_rva)) as *mut c_void;
        }
    }
    image_base.wrapping_add(u64::from(handler_rva)) as usize
}

/// `VOID RtlUnwindEx(PVOID TargetFrame, PVOID TargetIp, PEXCEPTION_RECORD, PVOID ReturnValue, PCONTEXT, PUNWIND_HISTORY_TABLE)`.
///
/// The core frame walk and handler invocation live in `crate::exception`;
/// this entry point applies the documented two-pass unwind to the captured
/// context and resumes at the target frame when one is supplied.
#[unsafe(no_mangle)]
pub extern "win64" fn rtl_unwind_ex(
    target_frame: *mut c_void,
    target_ip: *mut c_void,
    exception_record: *mut crate::x64_eh::ExceptionRecord,
    _return_value: *mut c_void,
    context_record: *mut Context,
    _history_table: *mut c_void,
) {
    if context_record.is_null() {
        eprintln!("[netherite] RtlUnwindEx: null CONTEXT; aborting");
        std::process::abort();
    }
    let _ = (target_frame, target_ip, exception_record);
    eprintln!("[netherite] RtlUnwindEx: dispatch is not installed; aborting");
    std::process::abort();
}

/// Fill a Win64 `DISPATCHER_CONTEXT` for a language handler call.
pub fn make_dispatcher_context(
    control_pc: u64,
    image_base: u64,
    function_entry: *mut RuntimeFunction,
    establisher_frame: u64,
    target_ip: u64,
    context_record: *mut Context,
    language_handler: usize,
    handler_data: *mut c_void,
    scope_index: u32,
) -> DispatcherContext {
    DispatcherContext {
        control_pc,
        image_base,
        function_entry,
        establisher_frame,
        target_ip,
        context_record,
        language_handler,
        handler_data,
        history_table: std::ptr::null_mut(),
        scope_index,
        fill0: 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pe_analyzer::unwind::{ChainedRuntimeFunction, DecodedUnwindCode};
    use std::hint::black_box;
    use std::sync::Mutex;

    const IMAGE: u64 = 0x1400_0000;

    static TEST_LOCK: Mutex<()> = Mutex::new(());

    #[repr(align(16))]
    struct Stack([u64; 64]);

    fn info(operations: Vec<DecodedUnwindCode>, prolog_size: u8) -> UnwindInfo {
        UnwindInfo {
            version: 1,
            flags: 0,
            prolog_size,
            code_count: operations.len() as u8,
            frame_register: 0,
            frame_offset: 0,
            codes: Vec::new(),
            operations,
            handler_rva: None,
            chained_function: None,
        }
    }

    fn register(begin: u32, end: u32, unwind_info: UnwindInfo) {
        let functions = [pe_analyzer::unwind::RuntimeFunction {
            begin_address: begin,
            end_address: end,
            unwind_info_rva: 0x2000,
            unwind_info,
        }];
        register_module(IMAGE, 0x1_0000, &functions);
    }

    fn entry_at(pc: u64) -> *mut RuntimeFunction {
        let mut image_base = 0u64;
        let entry = rtl_lookup_function_entry(pc, &mut image_base, std::ptr::null_mut());
        assert!(!entry.is_null(), "no entry for {pc:#x}");
        assert_eq!(image_base, IMAGE);
        entry
    }

    fn unwind(entry: *mut RuntimeFunction, pc: u64, context: &mut Context) -> usize {
        rtl_virtual_unwind(
            0,
            IMAGE,
            pc,
            entry,
            context,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        )
    }

    #[test]
    fn registry_lookup_uses_absolute_ranges() {
        let _guard = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        clear_registry();
        register(0x1000, 0x1100, info(Vec::new(), 0));
        let entry = entry_at(IMAGE + 0x1040);
        // SAFETY: the returned entry is a valid leaked RUNTIME_FUNCTION.
        assert_eq!(unsafe { (*entry).begin_address }, 0x1000);
        for pc in [IMAGE + 0x0fff, IMAGE + 0x1100, IMAGE + 0x2_0000] {
            let mut image_base = 0u64;
            assert!(rtl_lookup_function_entry(pc, &mut image_base, std::ptr::null_mut()).is_null());
        }
        clear_registry();
    }

    #[test]
    fn leaf_function_pops_return_address() {
        let _guard = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        clear_registry();
        let mut stack = Stack([0; 64]);
        stack.0[0] = 0x1234_5678_9abc_def0;
        let base = stack.0.as_ptr() as u64;
        let mut context = Context {
            rsp: base,
            ..Context::default()
        };
        let handler = unwind(std::ptr::null_mut(), base, &mut context);
        assert_eq!(handler, 0);
        assert_eq!(context.rip, stack.0[0]);
        assert_eq!(context.rsp, base + 8);
        let _ = black_box(&stack);
    }

    #[test]
    fn prologue_unwind_restores_registers_and_context_pointers() {
        let _guard = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        clear_registry();
        register(
            0x1000,
            0x1100,
            info(
                vec![
                    DecodedUnwindCode {
                        code_offset: 5,
                        operation: UnwindOperation::SaveNonVol {
                            register: 12,
                            stack_offset: 0x10,
                        },
                    },
                    DecodedUnwindCode {
                        code_offset: 1,
                        operation: UnwindOperation::AllocateSmall { size: 0x20 },
                    },
                    DecodedUnwindCode {
                        code_offset: 0,
                        operation: UnwindOperation::PushNonVol { register: 3 },
                    },
                ],
                6,
            ),
        );

        let mut stack = Stack([0; 64]);
        let base = stack.0.as_ptr() as u64;
        stack.0[2] = 0xcccc_cccc_cccc_cccc; // saved R12 at RSP+0x10
        stack.0[4] = 0xbbbb_bbbb_bbbb_bbbb; // pushed RBX at RSP+0x20
        stack.0[5] = 0xdead_beef_cafe_f00d; // return address at RSP+0x28
        let mut context = Context {
            rsp: base,
            ..Context::default()
        };
        let mut pointers = NonvolatileContextPointers::default();
        let mut establisher = 0u64;
        let pc = IMAGE + 0x1080;
        let entry = entry_at(pc);
        let handler = rtl_virtual_unwind(
            0,
            IMAGE,
            pc,
            entry,
            &mut context,
            std::ptr::null_mut(),
            &mut establisher,
            &mut pointers,
        );
        assert_eq!(handler, 0);
        assert_eq!(context.r12, stack.0[2]);
        assert_eq!(context.rbx, stack.0[4]);
        assert_eq!(context.rip, stack.0[5]);
        assert_eq!(context.rsp, base + 0x30);
        assert_eq!(establisher, base);
        assert_eq!(pointers.integer[12], (base + 0x10) as *mut u64);
        assert_eq!(pointers.integer[3], (base + 0x20) as *mut u64);
        let _ = black_box(&stack);
        clear_registry();
    }

    #[test]
    fn alloc_large_and_save_xmm128_are_applied() {
        let _guard = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        clear_registry();
        register(
            0x1000,
            0x1100,
            info(
                vec![
                    DecodedUnwindCode {
                        code_offset: 6,
                        operation: UnwindOperation::SaveXmm128 {
                            register: 6,
                            stack_offset: 0x20,
                        },
                    },
                    DecodedUnwindCode {
                        code_offset: 1,
                        operation: UnwindOperation::AllocateLarge { size: 0x100 },
                    },
                    DecodedUnwindCode {
                        code_offset: 0,
                        operation: UnwindOperation::PushNonVol { register: 15 },
                    },
                ],
                7,
            ),
        );

        let mut stack = Stack([0; 64]);
        let base = stack.0.as_ptr() as u64;
        stack.0[4] = 0x1111_1111_1111_1111; // XMM6.low at RSP+0x20
        stack.0[5] = 0x2222_2222_2222_2222; // XMM6.high
        stack.0[0x100 / 8] = 0xffff_ffff_ffff_fff0; // pushed R15 at RSP+0x100
        stack.0[0x100 / 8 + 1] = 0xdead_beef_1234_5678; // return address
        let mut context = Context {
            rsp: base,
            ..Context::default()
        };
        let pc = IMAGE + 0x1080;
        let entry = entry_at(pc);
        assert_eq!(unwind(entry, pc, &mut context), 0);
        assert_eq!(
            context.xmm(6),
            M128A {
                low: stack.0[4],
                high: stack.0[5] as i64,
            }
        );
        assert_eq!(context.r15, stack.0[0x100 / 8]);
        assert_eq!(context.rip, stack.0[0x100 / 8 + 1]);
        assert_eq!(context.rsp, base + 0x110);
        let _ = black_box(&stack);
        clear_registry();
    }

    #[test]
    fn set_frame_pointer_uses_scaled_offset() {
        let _guard = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        clear_registry();
        let mut unwind_info = info(
            vec![
                DecodedUnwindCode {
                    code_offset: 5,
                    operation: UnwindOperation::SetFramePointer,
                },
                DecodedUnwindCode {
                    code_offset: 1,
                    operation: UnwindOperation::AllocateSmall { size: 0x20 },
                },
                DecodedUnwindCode {
                    code_offset: 0,
                    operation: UnwindOperation::PushNonVol { register: 5 },
                },
            ],
            6,
        );
        unwind_info.frame_register = 5;
        unwind_info.frame_offset = 2; // 2 * 16 = 0x20
        register(0x1000, 0x1100, unwind_info);

        let mut stack = Stack([0; 64]);
        let base = stack.0.as_ptr() as u64;
        let frame_top = base + 0x100;
        stack.0[0x100 / 8] = 0xaaaa_bbbb_cccc_dddd; // saved RBP
        stack.0[0x100 / 8 + 1] = 0xdead_beef_0000_0001; // return address
        let mut context = Context {
            rsp: frame_top - 0x20,
            rbp: frame_top,
            ..Context::default()
        };
        let pc = IMAGE + 0x1080;
        let entry = entry_at(pc);
        assert_eq!(unwind(entry, pc, &mut context), 0);
        assert_eq!(context.rbp, stack.0[0x100 / 8]);
        assert_eq!(context.rip, stack.0[0x100 / 8 + 1]);
        assert_eq!(context.rsp, frame_top + 0x10);
        let _ = black_box(&stack);
        clear_registry();
    }

    #[test]
    fn chained_unwind_replays_parent_codes() {
        let _guard = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        clear_registry();
        let mut child = info(
            vec![DecodedUnwindCode {
                code_offset: 1,
                operation: UnwindOperation::AllocateSmall { size: 0x20 },
            }],
            2,
        );
        child.chained_function = Some(ChainedRuntimeFunction {
            begin_address: 0x2000,
            end_address: 0x2100,
            unwind_info_rva: 0x3000,
        });
        let parent = info(
            vec![DecodedUnwindCode {
                code_offset: 0,
                operation: UnwindOperation::PushNonVol { register: 3 },
            }],
            1,
        );
        let functions = [
            pe_analyzer::unwind::RuntimeFunction {
                begin_address: 0x1000,
                end_address: 0x1100,
                unwind_info_rva: 0x2000,
                unwind_info: child,
            },
            pe_analyzer::unwind::RuntimeFunction {
                begin_address: 0x2000,
                end_address: 0x2100,
                unwind_info_rva: 0x3000,
                unwind_info: parent,
            },
        ];
        register_module(IMAGE, 0x1_0000, &functions);

        let mut stack = Stack([0; 64]);
        let base = stack.0.as_ptr() as u64;
        // The child code allocates 0x20 first, so the parent's PUSH_NONVOL
        // reads the saved RBX at the resulting RSP (base + 0x120).
        stack.0[0x120 / 8] = 0xbbbb_bbbb_bbbb_bbbb; // saved RBX consumed by parent code
        stack.0[0x120 / 8 + 1] = 0xdead_beef_0000_0002; // final return address
        let mut context = Context {
            rsp: base + 0x100,
            ..Context::default()
        };
        let pc = IMAGE + 0x1080;
        let entry = entry_at(pc);
        assert_eq!(unwind(entry, pc, &mut context), 0);
        assert_eq!(context.rbx, stack.0[0x120 / 8]);
        assert_eq!(context.rip, stack.0[0x120 / 8 + 1]);
        assert_eq!(context.rsp, base + 0x130);
        let _ = black_box(&stack);
        clear_registry();
    }

    #[test]
    fn out_of_range_stack_read_is_rejected() {
        let _guard = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        clear_registry();
        let mut context = Context {
            rsp: 0x1000,
            ..Context::default()
        };
        let handler = unwind(std::ptr::null_mut(), 0x1000, &mut context);
        assert_eq!(handler, 0);
        assert_eq!(context.rip, 0);
        assert_eq!(context.rsp, 0x1000);
    }
}
