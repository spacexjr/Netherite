//! Win64 unwind execution over a real `CONTEXT`.
//!
//! `pe-analyzer::unwind` parses and validates `.pdata`/`.xdata`; this module
//! applies the decoded operations to an AMD64 context. It owns the process-wide
//! registry of loaded module function tables and exposes the documented
//! `RtlLookupFunctionEntry`, `RtlVirtualUnwind`, `RtlRestoreContext`,
//! `RtlUnwindEx`, `RtlAddFunctionTable` and `RtlDeleteFunctionTable` entry
//! points.
//!
//! The unwind rules are the Windows x64 ABI: prologue operations are undone in
//! reverse order, epilogue remnants are executed forward, a missing function
//! entry is a leaf (`RIP = [RSP]`, `RSP += 8`), chained entries are followed
//! from the return address, and volatile registers are never restored.
//!
//! Every `RtlVirtualUnwind` call is transactional: it works on a copy of the
//! context and of `KNONVOLATILE_CONTEXT_POINTERS`, and publishes them only
//! after the whole frame unwound successfully.
//!
//! provenance: reconstructed — evidence: Microsoft x64 exception handling
//! docs, `winnt.h` (`RUNTIME_FUNCTION`, `CONTEXT`, `UNWIND_HISTORY_TABLE`,
//! `KNONVOLATILE_CONTEXT_POINTERS`), `crates/pe-analyzer/src/unwind.rs`,
//! ReactOS `sdk/lib/rtl/amd64/unwind.c` and `except_asm.S`.

#![allow(clippy::not_unsafe_ptr_arg_deref)]

use crate::x64_eh::{
    Context, DispatcherContext, ExceptionRecord, NonvolatileContextPointers, RuntimeFunction,
    EXCEPTION_EXIT_UNWIND, EXCEPTION_UNWINDING, M128A, UNW_FLAG_CHAININFO, UNW_FLAG_EHANDLER,
    UNW_FLAG_UHANDLER,
};
use pe_analyzer::unwind::{UnwindInfo, UnwindOperation};
use std::ffi::c_void;
use std::fmt;
use std::sync::Mutex;

const UNWIND_CHAIN_DEPTH_LIMIT: usize = 32;
const UNWIND_MAX_FRAMES: usize = 4096;
const UNWIND_HISTORY_TABLE_SIZE: usize = 12;
const MAX_DYNAMIC_ENTRIES: u32 = 1_000_000;
const STATUS_LONGJUMP: u32 = 0x8000_0029;
const STATUS_UNWIND: u32 = 0xC000_0027;
const USER_CS: u16 = 0x33;

#[derive(Debug)]
pub struct UnwindError(pub String);

impl fmt::Display for UnwindError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for UnwindError {}

type Result<T> = std::result::Result<T, UnwindError>;

fn err<T>(message: impl Into<String>) -> Result<T> {
    Err(UnwindError(message.into()))
}

/// Win64 `UNWIND_HISTORY_TABLE_ENTRY`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct UnwindHistoryTableEntry {
    pub image_base: u64,
    pub function_entry: *mut RuntimeFunction,
}

/// Win64 `UNWIND_HISTORY_TABLE` (216 bytes on x64).
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct UnwindHistoryTable {
    pub count: u32,
    pub local_hint: u8,
    pub global_hint: u8,
    pub search: u8,
    pub once: u8,
    pub low_address: u64,
    pub high_address: u64,
    pub entry: [UnwindHistoryTableEntry; UNWIND_HISTORY_TABLE_SIZE],
}

impl Default for UnwindHistoryTable {
    fn default() -> Self {
        // SAFETY: null pointers and zero scalars are valid for every field.
        unsafe { core::mem::zeroed() }
    }
}

/// One function-table entry with its decoded unwind information.
#[repr(C)]
struct FunctionEntry {
    raw: RuntimeFunction,
    info: UnwindInfo,
}

/// A registered PE module or dynamic function table.
struct Module {
    base: u64,
    size: u64,
    /// Addresses of leaked `FunctionEntry` values. They stay readable after
    /// unload so a stale `RUNTIME_FUNCTION*` can never be dereferenced by the
    /// registry; lookups reject it because the module is gone.
    entries: Vec<usize>,
    dynamic_key: Option<u64>,
}

static MODULES: Mutex<Vec<Module>> = Mutex::new(Vec::new());

fn lock_modules() -> std::sync::MutexGuard<'static, Vec<Module>> {
    MODULES
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn is_nonvolatile_gpr(register: u8) -> bool {
    matches!(register, 3 | 5 | 6 | 7 | 12 | 13 | 14 | 15)
}

fn validate_unwind_info(info: &UnwindInfo) -> Result<()> {
    if !matches!(info.version, 1 | 2) {
        return err(format!("unsupported UNWIND_INFO version {}", info.version));
    }
    if info.flags & !0x07 != 0 {
        return err(format!("invalid UNWIND_INFO flags {:#x}", info.flags));
    }
    if info.flags & 0x03 == 0x03 {
        return err("EHANDLER and UHANDLER are mutually exclusive");
    }
    if info.flags & 0x04 != 0 && info.flags & 0x03 != 0 {
        return err("CHAININFO cannot be combined with a handler flag");
    }
    if info.frame_register == 0 && info.frame_offset != 0 {
        return err("frame offset without a frame register");
    }
    if info.frame_register != 0 && !is_nonvolatile_gpr(info.frame_register) {
        return err(format!(
            "frame register {} is volatile",
            info.frame_register
        ));
    }
    let mut previous = u8::MAX;
    for code in &info.operations {
        if code.code_offset > info.prolog_size {
            return err(format!(
                "unwind code offset {} exceeds prolog size {}",
                code.code_offset, info.prolog_size
            ));
        }
        if code.code_offset > previous {
            return err("unwind codes are not sorted by descending offset");
        }
        previous = code.code_offset;
        match &code.operation {
            UnwindOperation::PushNonVol { register } => {
                if !is_nonvolatile_gpr(*register) {
                    return err(format!("PUSH_NONVOL uses volatile register {register}"));
                }
            }
            UnwindOperation::AllocateLarge { size } => {
                if *size == 0 || size % 8 != 0 {
                    return err(format!("invalid ALLOC_LARGE size {size}"));
                }
            }
            UnwindOperation::AllocateSmall { size } => {
                if *size < 8 || *size > 128 || size % 8 != 0 {
                    return err(format!("invalid ALLOC_SMALL size {size}"));
                }
            }
            UnwindOperation::SetFramePointer => {
                if info.frame_register == 0 {
                    return err("SET_FPREG without a frame register");
                }
            }
            UnwindOperation::SaveNonVol {
                register,
                stack_offset,
            }
            | UnwindOperation::SaveNonVolFar {
                register,
                stack_offset,
            } => {
                if !is_nonvolatile_gpr(*register) {
                    return err(format!("SAVE_NONVOL uses volatile register {register}"));
                }
                if stack_offset % 8 != 0 {
                    return err(format!(
                        "SAVE_NONVOL offset {stack_offset} is not 8-byte aligned"
                    ));
                }
            }
            UnwindOperation::SaveXmm128 {
                register,
                stack_offset,
            }
            | UnwindOperation::SaveXmm128Far {
                register,
                stack_offset,
            } => {
                if !(6..=15).contains(register) {
                    return err(format!("SAVE_XMM128 uses volatile XMM register {register}"));
                }
                if stack_offset % 16 != 0 {
                    return err(format!(
                        "SAVE_XMM128 offset {stack_offset} is not 16-byte aligned"
                    ));
                }
            }
            UnwindOperation::PushMachineFrame { .. } => {}
            UnwindOperation::Version2Epilog { .. } => {
                if info.version != 2 {
                    return err("UWOP_EPILOG requires UNWIND_INFO version 2");
                }
            }
        }
    }
    Ok(())
}

/// Register a mapped PE image's `.pdata` table.
///
/// Entries are validated (sorted, non-overlapping, inside the module) before
/// the registry changes. `RtlLookupFunctionEntry` returns pointers into the
/// leaked entry array, so they stay stable until the module is unregistered.
pub fn register_module(
    base: u64,
    size: u64,
    functions: &[pe_analyzer::unwind::RuntimeFunction],
) -> Result<()> {
    if size == 0 {
        return err("cannot register a zero-sized module");
    }
    let mut previous_end = 0u32;
    for (index, function) in functions.iter().enumerate() {
        if function.begin_address >= function.end_address {
            return err(format!("function {index} has an empty range"));
        }
        if u64::from(function.end_address) > size {
            return err(format!("function {index} ends outside the module"));
        }
        if index != 0 && function.begin_address < previous_end {
            return err(format!("function {index} overlaps or is not sorted"));
        }
        previous_end = function.end_address;
        if function.unwind_info_rva == 0 || u64::from(function.unwind_info_rva) >= size {
            return err(format!(
                "function {index} has an unwind RVA outside the module"
            ));
        }
        validate_unwind_info(&function.unwind_info)?;
    }

    let entries: Vec<usize> = functions
        .iter()
        .map(|function| {
            let entry = FunctionEntry {
                raw: RuntimeFunction {
                    begin_address: function.begin_address,
                    end_address: function.end_address,
                    unwind_info_rva: function.unwind_info_rva,
                },
                info: function.unwind_info.clone(),
            };
            Box::into_raw(Box::new(entry)) as usize
        })
        .collect();

    let mut modules = lock_modules();
    modules.retain(|module| module.base != base);
    modules.push(Module {
        base,
        size,
        entries,
        dynamic_key: None,
    });
    Ok(())
}

/// Remove a previously registered module (used by tests and unload paths).
pub fn unregister_module(base: u64) {
    lock_modules().retain(|module| module.base != base);
}

/// Remove every registered module.
pub fn clear_registry() {
    lock_modules().clear();
}

fn module_end(image_base: u64) -> Option<u64> {
    let modules = lock_modules();
    modules
        .iter()
        .find(|module| module.base == image_base)
        .map(|module| module.base.saturating_add(module.size))
}

fn find_entry(control_pc: u64) -> Option<(u64, *const FunctionEntry)> {
    let modules = lock_modules();
    for module in modules.iter() {
        if control_pc < module.base || control_pc >= module.base.saturating_add(module.size) {
            continue;
        }
        let rva = u32::try_from(control_pc - module.base).ok()?;
        let mut low = 0usize;
        let mut high = module.entries.len();
        while low < high {
            let middle = low + (high - low) / 2;
            // SAFETY: every address in `entries` is a leaked, immutable entry.
            let entry = unsafe { &*(module.entries[middle] as *const FunctionEntry) };
            if rva < entry.raw.begin_address {
                high = middle;
            } else if rva >= entry.raw.end_address {
                low = middle + 1;
            } else {
                return Some((module.base, module.entries[middle] as *const FunctionEntry));
            }
        }
    }
    None
}

fn update_history(history: *mut UnwindHistoryTable, base: u64, entry: *const FunctionEntry) {
    if history.is_null() {
        return;
    }
    // SAFETY: the caller supplies a writable UNWIND_HISTORY_TABLE.
    unsafe {
        let table = &mut *history;
        let count = usize::try_from(table.count)
            .unwrap_or(0)
            .min(UNWIND_HISTORY_TABLE_SIZE);
        let pointer = &(*entry).raw as *const RuntimeFunction as *mut RuntimeFunction;
        let mut index = None;
        for slot in 0..count {
            if table.entry[slot].image_base == base && table.entry[slot].function_entry == pointer {
                index = Some(slot);
                break;
            }
        }
        let slot = match index {
            Some(slot) => slot,
            None => {
                if count < UNWIND_HISTORY_TABLE_SIZE {
                    count
                } else {
                    table.entry.copy_within(1..UNWIND_HISTORY_TABLE_SIZE, 0);
                    UNWIND_HISTORY_TABLE_SIZE - 1
                }
            }
        };
        table.entry[slot] = UnwindHistoryTableEntry {
            image_base: base,
            function_entry: pointer,
        };
        table.count = u32::try_from(count.saturating_add(1).min(UNWIND_HISTORY_TABLE_SIZE))
            .unwrap_or(UNWIND_HISTORY_TABLE_SIZE as u32);
        table.local_hint = slot as u8;
        table.global_hint = 0;
        table.search = 1;
        table.once = 0;
        table.low_address = base;
        table.high_address = module_end(base).unwrap_or(base);
    }
}

/// `PRUNTIME_FUNCTION RtlLookupFunctionEntry(DWORD64 ControlPc, PDWORD64 ImageBase, PUNWIND_HISTORY_TABLE)`.
///
/// The module registry is authoritative. The history table is updated with the
/// resolved entry so callers can reuse it; stale entries are never trusted
/// because every lookup revalidates against the registry.
#[unsafe(no_mangle)]
pub extern "win64" fn rtl_lookup_function_entry(
    control_pc: u64,
    image_base: *mut u64,
    history_table: *mut c_void,
) -> *mut RuntimeFunction {
    match find_entry(control_pc) {
        Some((base, entry)) => {
            if !image_base.is_null() {
                // SAFETY: the caller supplies either null or a writable u64.
                unsafe { *image_base = base };
            }
            update_history(history_table as *mut UnwindHistoryTable, base, entry);
            // SAFETY: the entry is leaked and immutable for the process lifetime.
            unsafe { &(*entry).raw as *const RuntimeFunction as *mut RuntimeFunction }
        }
        None => std::ptr::null_mut(),
    }
}

/// `BOOLEAN RtlAddFunctionTable(PRUNTIME_FUNCTION, DWORD, DWORD64)`.
///
/// The entries and their `UNWIND_INFO` records are read from mapped memory and
/// copied into the registry. Returns `TRUE` (1) on success, `FALSE` (0) on any
/// validation failure; the registry is not changed on failure.
#[unsafe(no_mangle)]
pub extern "win64" fn rtl_add_function_table(
    function_table: *const RuntimeFunction,
    entry_count: u32,
    base_address: u64,
) -> u8 {
    if function_table.is_null() || base_address == 0 || entry_count == 0 {
        return 0;
    }
    if entry_count > MAX_DYNAMIC_ENTRIES {
        return 0;
    }
    let count = entry_count as usize;
    let mut entries = Vec::with_capacity(count);
    let mut previous_end = 0u32;
    for index in 0..count {
        let address = (function_table as u64).wrapping_add((index as u64) * 12);
        let raw = match read_mem_bytes(address, 12) {
            Ok(bytes) => RuntimeFunction {
                begin_address: u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]),
                end_address: u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]),
                unwind_info_rva: u32::from_le_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]),
            },
            Err(_) => return 0,
        };
        if raw.begin_address >= raw.end_address || raw.unwind_info_rva == 0 {
            return 0;
        }
        if index != 0 && raw.begin_address < previous_end {
            return 0;
        }
        previous_end = raw.end_address;
        let info_address = match base_address.checked_add(u64::from(raw.unwind_info_rva)) {
            Some(address) => address,
            None => return 0,
        };
        let info = match decode_unwind_from_memory(info_address) {
            Ok(info) => info,
            Err(_) => return 0,
        };
        if validate_unwind_info(&info).is_err() {
            return 0;
        }
        let entry = FunctionEntry { raw, info };
        entries.push(Box::into_raw(Box::new(entry)) as usize);
    }

    let mut modules = lock_modules();
    let key = function_table as u64;
    if modules.iter().any(|module| module.dynamic_key == Some(key)) {
        return 0;
    }
    modules.push(Module {
        base: base_address,
        size: entries
            .iter()
            .map(|entry| unsafe { (*((*entry) as *const FunctionEntry)).raw.end_address as u64 })
            .max()
            .unwrap_or(0),
        entries,
        dynamic_key: Some(key),
    });
    1
}

/// `BOOLEAN RtlDeleteFunctionTable(PRUNTIME_FUNCTION)`.
#[unsafe(no_mangle)]
pub extern "win64" fn rtl_delete_function_table(function_table: *const RuntimeFunction) -> u8 {
    if function_table.is_null() {
        return 0;
    }
    let key = function_table as u64;
    let mut modules = lock_modules();
    let before = modules.len();
    modules.retain(|module| module.dynamic_key != Some(key));
    u8::from(modules.len() != before)
}

fn read_mem_bytes(address: u64, length: usize) -> Result<Vec<u8>> {
    if address == 0 {
        return err("null memory address");
    }
    let mut bytes = Vec::with_capacity(length);
    for index in 0..length {
        let current = address
            .checked_add(index as u64)
            .ok_or_else(|| UnwindError("memory address overflow".into()))?;
        // SAFETY: the caller of a dynamic-table API supplies mapped memory.
        bytes.push(unsafe { std::ptr::read_unaligned(current as *const u8) });
    }
    Ok(bytes)
}

fn decode_unwind_from_memory(address: u64) -> Result<UnwindInfo> {
    let header = read_mem_bytes(address, 4)?;
    let code_count = usize::from(header[2]);
    let aligned = (code_count + 1) & !1;
    let mut raw = read_mem_bytes(address, 4 + aligned * 2)?;
    let flags = header[0] >> 3;
    let trailer = if flags & 0x03 != 0 {
        4
    } else if flags & 0x04 != 0 {
        12
    } else {
        0
    };
    if trailer != 0 {
        let trailer_address = address
            .checked_add((4 + aligned * 2) as u64)
            .ok_or_else(|| UnwindError("UNWIND_INFO trailer overflow".into()))?;
        raw.extend(read_mem_bytes(trailer_address, trailer)?);
    }
    pe_analyzer::unwind::decode_unwind_info(&raw).map_err(UnwindError)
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

fn check_stack_pointer(rsp: u64, bounds: StackBounds) -> Result<()> {
    if rsp & 7 != 0 {
        return err(format!("stack pointer {rsp:#x} is not 8-byte aligned"));
    }
    if rsp < bounds.limit || rsp > bounds.base {
        return err(format!("stack pointer {rsp:#x} is outside the stack"));
    }
    Ok(())
}

fn read_u64(address: u64, bounds: StackBounds) -> Result<u64> {
    if address & 7 != 0 || address < bounds.limit || address.saturating_add(8) > bounds.base {
        return err(format!("unwind read outside the stack: {address:#x}"));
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

fn read_m128(address: u64, bounds: StackBounds) -> Result<M128A> {
    if address & 15 != 0 || address < bounds.limit || address.saturating_add(16) > bounds.base {
        return err(format!(
            "XMM save slot is not a valid 16-byte stack address: {address:#x}"
        ));
    }
    // SAFETY: aligned, 16 readable bytes inside the current stack.
    Ok(unsafe { std::ptr::read_unaligned(address as *const M128A) })
}

fn set_nonvolatile_pointer(
    pointers: &mut Option<NonvolatileContextPointers>,
    register: u8,
    address: u64,
    xmm: bool,
) {
    if let Some(pointers) = pointers.as_mut() {
        if xmm {
            pointers.floating[usize::from(register)] = address as *mut M128A;
        } else {
            pointers.integer[usize::from(register)] = address as *mut u64;
        }
    }
}

fn apply_frame_pointer(
    context: &mut Context,
    info: &UnwindInfo,
    bounds: StackBounds,
) -> Result<()> {
    if info.frame_register == 0 || !is_nonvolatile_gpr(info.frame_register) {
        return err("SET_FPREG without a valid frame register");
    }
    let displacement = u64::from(info.frame_offset) * 16;
    let frame = context.gpr(info.frame_register);
    let new_rsp = frame
        .checked_sub(displacement)
        .ok_or_else(|| UnwindError("frame register is below its frame offset".into()))?;
    check_stack_pointer(new_rsp, bounds)?;
    context.rsp = new_rsp;
    Ok(())
}

/// Apply one unwind code. Returns true when the code was `PUSH_MACHFRAME`.
fn apply_operation(
    operation: &UnwindOperation,
    context: &mut Context,
    bounds: StackBounds,
    pointers: &mut Option<NonvolatileContextPointers>,
) -> Result<bool> {
    match *operation {
        UnwindOperation::PushNonVol { register } => {
            if !is_nonvolatile_gpr(register) {
                return err(format!("PUSH_NONVOL uses volatile register {register}"));
            }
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
            if size == 0 || size % 8 != 0 {
                return err(format!("invalid stack allocation size {size}"));
            }
            let new_rsp = context
                .rsp
                .checked_add(u64::from(size))
                .ok_or_else(|| UnwindError("RSP overflow after ALLOC".into()))?;
            check_stack_pointer(new_rsp, bounds)?;
            context.rsp = new_rsp;
        }
        UnwindOperation::SetFramePointer => {
            // Applied by `unwind_one` because it needs the frame-register
            // setup offset from UNWIND_INFO.
        }
        UnwindOperation::SaveNonVol {
            register,
            stack_offset,
        }
        | UnwindOperation::SaveNonVolFar {
            register,
            stack_offset,
        } => {
            if !is_nonvolatile_gpr(register) {
                return err(format!("SAVE_NONVOL uses volatile register {register}"));
            }
            if stack_offset % 8 != 0 {
                return err("SAVE_NONVOL offset is not 8-byte aligned");
            }
            let address = context
                .rsp
                .checked_add(u64::from(stack_offset))
                .ok_or_else(|| UnwindError("SAVE_NONVOL address overflow".into()))?;
            let value = read_u64(address, bounds)?;
            context.set_gpr(register, value);
            set_nonvolatile_pointer(pointers, register, address, false);
        }
        UnwindOperation::SaveXmm128 {
            register,
            stack_offset,
        }
        | UnwindOperation::SaveXmm128Far {
            register,
            stack_offset,
        } => {
            if !(6..=15).contains(&register) {
                return err(format!("SAVE_XMM128 uses volatile XMM register {register}"));
            }
            if stack_offset % 16 != 0 {
                return err("SAVE_XMM128 offset is not 16-byte aligned");
            }
            let address = context
                .rsp
                .checked_add(u64::from(stack_offset))
                .ok_or_else(|| UnwindError("SAVE_XMM128 address overflow".into()))?;
            let value = read_m128(address, bounds)?;
            context.set_xmm(register, value);
            set_nonvolatile_pointer(pointers, register, address, true);
        }
        UnwindOperation::PushMachineFrame { has_error_code } => {
            // Layout from the x64 ABI: [RSP]=RIP, +8 CS, +16 EFLAGS, +24 old
            // RSP, +32 SS. With an error code, [RSP] is the error code and the
            // frame starts at RSP+8.
            let frame = if has_error_code {
                let _error_code = read_u64(context.rsp, bounds)?;
                context
                    .rsp
                    .checked_add(8)
                    .ok_or_else(|| UnwindError("machine frame address overflow".into()))?
            } else {
                context.rsp
            };
            let rip = read_u64(frame, bounds)?;
            let cs = read_u64(
                frame
                    .checked_add(8)
                    .ok_or_else(|| UnwindError("machine frame overflow".into()))?,
                bounds,
            )?;
            let eflags = read_u64(
                frame
                    .checked_add(16)
                    .ok_or_else(|| UnwindError("machine frame overflow".into()))?,
                bounds,
            )?;
            let saved_rsp = read_u64(
                frame
                    .checked_add(24)
                    .ok_or_else(|| UnwindError("machine frame overflow".into()))?,
                bounds,
            )?;
            let ss = read_u64(
                frame
                    .checked_add(32)
                    .ok_or_else(|| UnwindError("machine frame overflow".into()))?,
                bounds,
            )?;
            let eflags = u32::try_from(eflags)
                .map_err(|_| UnwindError("machine frame EFLAGS does not fit in 32 bits".into()))?;
            check_stack_pointer(saved_rsp, bounds)?;
            context.rip = rip;
            context.seg_cs = cs as u16;
            context.eflags = eflags;
            context.rsp = saved_rsp;
            context.seg_ss = ss as u16;
            return Ok(true);
        }
        UnwindOperation::Version2Epilog { .. } => {
            // Version-2 epilog descriptors describe a range; the instructions
            // themselves are decoded from the image.
        }
    }
    Ok(false)
}

fn read_code_byte(pc: u64, function_end: u64, module_limit: u64) -> Result<u8> {
    if pc >= function_end || pc >= module_limit {
        return err(format!("code read {pc:#x} is outside the function"));
    }
    // SAFETY: the range is inside the mapped module image.
    Ok(unsafe { std::ptr::read_unaligned(pc as *const u8) })
}

fn read_code_bytes(pc: u64, count: usize, function_end: u64, module_limit: u64) -> Result<Vec<u8>> {
    let end = pc
        .checked_add(count as u64)
        .ok_or_else(|| UnwindError("code address overflow".into()))?;
    if end > function_end || end > module_limit {
        return err(format!("code read {pc:#x}+{count} is outside the function"));
    }
    let mut bytes = Vec::with_capacity(count);
    for index in 0..count {
        // SAFETY: the whole range is inside the mapped module image.
        bytes.push(unsafe { std::ptr::read_unaligned((pc + index as u64) as *const u8) });
    }
    Ok(bytes)
}

fn read_i8(pc: u64, function_end: u64, module_limit: u64) -> Result<i8> {
    Ok(read_code_byte(pc, function_end, module_limit)? as i8)
}

fn read_i32(pc: u64, function_end: u64, module_limit: u64) -> Result<i32> {
    let bytes = read_code_bytes(pc, 4, function_end, module_limit)?;
    Ok(i32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
}

fn read_u16(pc: u64, function_end: u64, module_limit: u64) -> Result<u16> {
    let bytes = read_code_bytes(pc, 2, function_end, module_limit)?;
    Ok(u16::from_le_bytes([bytes[0], bytes[1]]))
}

fn finish_ret(context: &mut Context, bounds: StackBounds) -> Result<()> {
    context.rip = pop_u64(context, bounds)?;
    Ok(())
}

fn finish_ret_imm(context: &mut Context, bounds: StackBounds, immediate: u16) -> Result<()> {
    context.rip = pop_u64(context, bounds)?;
    let new_rsp = context
        .rsp
        .checked_add(u64::from(immediate))
        .ok_or_else(|| UnwindError("RSP overflow after RET imm16".into()))?;
    check_stack_pointer(new_rsp, bounds)?;
    context.rsp = new_rsp;
    Ok(())
}

fn add_rsp(context: &mut Context, delta: i64, bounds: StackBounds) -> Result<()> {
    let new_rsp = (context.rsp as i64)
        .checked_add(delta)
        .ok_or_else(|| UnwindError("epilogue RSP overflow".into()))? as u64;
    check_stack_pointer(new_rsp, bounds)?;
    context.rsp = new_rsp;
    Ok(())
}

fn pop_nonvolatile(context: &mut Context, register: u8, bounds: StackBounds) -> Result<()> {
    if !is_nonvolatile_gpr(register) {
        return err(format!("epilogue pops volatile register {register}"));
    }
    let value = pop_u64(context, bounds)?;
    context.set_gpr(register, value);
    Ok(())
}

/// Decode and execute the remaining instructions of an epilogue.
///
/// Accepted forms are the Windows x64 ABI ones: an optional `add rsp, imm` or
/// `lea rsp, [frame_register + disp]`, optional pops of nonvolatile registers,
/// then `ret`, `ret imm16`, `rep ret`, or a relative `jmp` to another epilogue
/// inside the same function. `leave` is retained for compatibility. Any other
/// sequence is rejected.
fn decode_epilogue(
    context: &mut Context,
    control_pc: u64,
    function_begin: u64,
    function_end: u64,
    module_limit: u64,
    bounds: StackBounds,
    info: &UnwindInfo,
    visited: &mut Vec<u64>,
) -> Result<()> {
    let mut pc = control_pc;
    let mut adjusted = false;
    let mut saw_pop = false;

    loop {
        if pc < function_begin || pc >= function_end {
            return err(format!("epilogue PC {pc:#x} is outside the function"));
        }
        if visited.contains(&pc) {
            return err("epilogue jump cycle");
        }
        visited.push(pc);

        let first = read_code_byte(pc, function_end, module_limit)?;
        let mut rex = None;
        let mut rep = false;
        let mut prefix = 0usize;
        if first == 0xF3 {
            rep = true;
            prefix = 1;
        } else if (0x40..=0x4F).contains(&first) {
            rex = Some(first);
            prefix = 1;
        }
        let opcode = read_code_byte(pc + prefix as u64, function_end, module_limit)?;

        if rep {
            match opcode {
                0xC3 => {
                    finish_ret(context, bounds)?;
                    return Ok(());
                }
                0xC2 => {
                    let immediate = read_u16(pc + 2, function_end, module_limit)?;
                    finish_ret_imm(context, bounds, immediate)?;
                    return Ok(());
                }
                _ => return err(format!("unsupported REP-prefixed epilogue at {pc:#x}")),
            }
        }

        if let Some(rex) = rex {
            match opcode {
                0x83 => {
                    if rex & 0x08 == 0 {
                        return err("ADD RSP without REX.W");
                    }
                    let modrm = read_code_byte(pc + 2, function_end, module_limit)?;
                    if modrm != 0xC4 {
                        return err("unsupported REX.W 83 epilogue instruction");
                    }
                    if adjusted || saw_pop {
                        return err("stack adjustment after pops in epilogue");
                    }
                    let immediate = read_i8(pc + 3, function_end, module_limit)?;
                    add_rsp(context, i64::from(immediate), bounds)?;
                    adjusted = true;
                    pc += 4;
                    continue;
                }
                0x81 => {
                    if rex & 0x08 == 0 {
                        return err("ADD RSP without REX.W");
                    }
                    let modrm = read_code_byte(pc + 2, function_end, module_limit)?;
                    if modrm != 0xC4 {
                        return err("unsupported REX.W 81 epilogue instruction");
                    }
                    if adjusted || saw_pop {
                        return err("stack adjustment after pops in epilogue");
                    }
                    let immediate = read_i32(pc + 3, function_end, module_limit)?;
                    add_rsp(context, i64::from(immediate), bounds)?;
                    adjusted = true;
                    pc += 7;
                    continue;
                }
                0x8D => {
                    if rex & 0x08 == 0 {
                        return err("LEA RSP without REX.W");
                    }
                    if adjusted || saw_pop {
                        return err("LEA RSP after pops in epilogue");
                    }
                    let modrm = read_code_byte(pc + 2, function_end, module_limit)?;
                    let mode = modrm >> 6;
                    let reg = (modrm >> 3) & 7;
                    let rm = modrm & 7;
                    if reg != 4 || mode == 3 {
                        return err("LEA epilogue does not target RSP");
                    }
                    let mut cursor = pc + 3;
                    let (base_register, displacement) = if rm == 4 {
                        let sib = read_code_byte(cursor, function_end, module_limit)?;
                        cursor += 1;
                        let index = (sib >> 3) & 7;
                        if index != 4 || rex & 0x02 != 0 {
                            return err("LEA RSP uses an index register");
                        }
                        let sib_base = (sib & 7) + if rex & 0x01 != 0 { 8 } else { 0 };
                        if mode == 0 && (sib & 7) == 5 {
                            return err("LEA RSP has no base register");
                        }
                        let displacement = match mode {
                            0 => 0i64,
                            1 => {
                                let value = read_i8(cursor, function_end, module_limit)?;
                                cursor += 1;
                                i64::from(value)
                            }
                            2 => {
                                let value = read_i32(cursor, function_end, module_limit)?;
                                cursor += 4;
                                i64::from(value)
                            }
                            _ => return err("invalid LEA RSP mode"),
                        };
                        (sib_base, displacement)
                    } else {
                        if mode == 0 && rm == 5 {
                            return err("LEA RSP is RIP-relative");
                        }
                        let base_register = rm + if rex & 0x01 != 0 { 8 } else { 0 };
                        let displacement = match mode {
                            0 => 0i64,
                            1 => {
                                let value = read_i8(cursor, function_end, module_limit)?;
                                cursor += 1;
                                i64::from(value)
                            }
                            2 => {
                                let value = read_i32(cursor, function_end, module_limit)?;
                                cursor += 4;
                                i64::from(value)
                            }
                            _ => return err("invalid LEA RSP mode"),
                        };
                        (base_register, displacement)
                    };
                    if info.frame_register == 0 || base_register != info.frame_register {
                        return err("LEA RSP does not use the configured frame register");
                    }
                    let frame = context.gpr(base_register);
                    let new_rsp = (frame as i64)
                        .checked_add(displacement)
                        .ok_or_else(|| UnwindError("LEA RSP overflow".into()))?
                        as u64;
                    check_stack_pointer(new_rsp, bounds)?;
                    context.rsp = new_rsp;
                    adjusted = true;
                    pc = cursor;
                    continue;
                }
                0x58..=0x5F => {
                    let register = (opcode - 0x58) + if rex & 0x01 != 0 { 8 } else { 0 };
                    pop_nonvolatile(context, register, bounds)?;
                    saw_pop = true;
                    pc += 2;
                    continue;
                }
                _ => return err(format!("unsupported REX epilogue instruction at {pc:#x}")),
            }
        }

        match opcode {
            0xC3 => {
                finish_ret(context, bounds)?;
                return Ok(());
            }
            0xC2 => {
                let immediate = read_u16(pc + 1, function_end, module_limit)?;
                finish_ret_imm(context, bounds, immediate)?;
                return Ok(());
            }
            0xC9 => {
                if adjusted || saw_pop {
                    return err("LEAVE after another epilogue adjustment");
                }
                if info.frame_register != 5 {
                    return err("LEAVE without RBP as the frame register");
                }
                check_stack_pointer(context.rbp, bounds)?;
                context.rsp = context.rbp;
                let value = pop_u64(context, bounds)?;
                context.rbp = value;
                adjusted = true;
                saw_pop = true;
                pc += 1;
                continue;
            }
            0x58..=0x5F => {
                let register = opcode - 0x58;
                pop_nonvolatile(context, register, bounds)?;
                saw_pop = true;
                pc += 1;
                continue;
            }
            0xEB => {
                let displacement = read_i8(pc + 1, function_end, module_limit)?;
                let target = (pc as i64 + 2 + i64::from(displacement)) as u64;
                if target < function_begin || target >= function_end {
                    return err("epilogue JMP leaves the function");
                }
                pc = target;
                continue;
            }
            0xE9 => {
                let displacement = read_i32(pc + 1, function_end, module_limit)?;
                let target = (pc as i64 + 5 + i64::from(displacement)) as u64;
                if target < function_begin || target >= function_end {
                    return err("epilogue JMP leaves the function");
                }
                pc = target;
                continue;
            }
            _ => return err(format!("unsupported epilogue instruction at {pc:#x}")),
        }
    }
}

fn get_establisher_frame(context: &Context, info: &UnwindInfo, code_offset: u64) -> Result<u64> {
    if info.frame_register == 0 {
        return Ok(context.rsp);
    }
    let displacement = u64::from(info.frame_offset) * 16;
    let frame_value = || -> Result<u64> {
        context
            .gpr(info.frame_register)
            .checked_sub(displacement)
            .ok_or_else(|| UnwindError("frame register is below its frame offset".into()))
    };
    if code_offset >= u64::from(info.prolog_size)
        || info.flags & (UNW_FLAG_CHAININFO as u8) != 0
        || info.chained_function.is_some()
    {
        return frame_value();
    }
    for code in &info.operations {
        if u64::from(code.code_offset) > code_offset {
            continue;
        }
        if code.operation == UnwindOperation::SetFramePointer {
            return frame_value();
        }
    }
    Ok(context.rsp)
}

fn resolve_handler(
    image_base: u64,
    info: &UnwindInfo,
    handler_type: u32,
) -> Result<(usize, *mut c_void)> {
    if handler_type == 0 || info.flags as u32 & handler_type == 0 {
        return Ok((0, std::ptr::null_mut()));
    }
    let Some(handler_rva) = info.handler_rva else {
        return err("handler flag without a handler RVA");
    };
    let end = module_end(image_base)
        .ok_or_else(|| UnwindError(format!("module {image_base:#x} is not registered")))?;
    let handler = image_base
        .checked_add(u64::from(handler_rva))
        .ok_or_else(|| UnwindError("handler address overflow".into()))?;
    if handler >= end {
        return err("handler is outside the module");
    }
    let code_slots = (usize::from(info.code_count) + 1) & !1;
    let data_rva = 4u64
        .checked_add((code_slots * 2) as u64)
        .and_then(|value| value.checked_add(4))
        .ok_or_else(|| UnwindError("handler data offset overflow".into()))?;
    let data = image_base
        .checked_add(data_rva)
        .ok_or_else(|| UnwindError("handler data address overflow".into()))?;
    if data >= end {
        return err("handler data is outside the module");
    }
    let handler = usize::try_from(handler)
        .map_err(|_| UnwindError("handler address does not fit in usize".into()))?;
    Ok((handler, data as *mut c_void))
}

struct FrameOutcome {
    establisher: u64,
    handler: usize,
    handler_data: *mut c_void,
}

fn unwind_one(
    context: &mut Context,
    image_base: u64,
    control_pc: u64,
    entry: &RuntimeFunction,
    info: &UnwindInfo,
    pointers: &mut Option<NonvolatileContextPointers>,
    apply_all_codes: bool,
    depth: usize,
    handler_type: u32,
) -> Result<FrameOutcome> {
    if depth > UNWIND_CHAIN_DEPTH_LIMIT {
        return err("chained unwind depth limit exceeded");
    }
    validate_unwind_info(info)?;
    let function_begin = image_base
        .checked_add(u64::from(entry.begin_address))
        .ok_or_else(|| UnwindError("function begin address overflow".into()))?;
    let function_end = image_base
        .checked_add(u64::from(entry.end_address))
        .ok_or_else(|| UnwindError("function end address overflow".into()))?;
    if control_pc < function_begin || control_pc >= function_end {
        return err("control PC is outside the function entry");
    }
    let code_offset = control_pc - function_begin;
    let in_prologue = code_offset < u64::from(info.prolog_size);
    let bounds = stack_bounds()?;
    let establisher = get_establisher_frame(context, info, code_offset)?;

    if !apply_all_codes && !in_prologue && info.chained_function.is_none() {
        let module_limit = module_end(image_base)
            .ok_or_else(|| UnwindError(format!("module {image_base:#x} is not registered")))?;
        let mut probe = *context;
        let mut visited = Vec::new();
        if decode_epilogue(
            &mut probe,
            control_pc,
            function_begin,
            function_end,
            module_limit,
            bounds,
            info,
            &mut visited,
        )
        .is_ok()
        {
            *context = probe;
            let (handler, handler_data) = resolve_handler(image_base, info, handler_type)?;
            return Ok(FrameOutcome {
                establisher,
                handler,
                handler_data,
            });
        }
    }

    let mut machine_frame = false;
    for code in &info.operations {
        if !apply_all_codes && in_prologue && u64::from(code.code_offset) > code_offset {
            continue;
        }
        match &code.operation {
            UnwindOperation::SetFramePointer => {
                apply_frame_pointer(context, info, bounds)?;
            }
            UnwindOperation::Version2Epilog { .. } => {}
            operation => {
                if machine_frame {
                    return err("unwind operations after PUSH_MACHFRAME");
                }
                if apply_operation(operation, context, bounds, pointers)? {
                    machine_frame = true;
                }
            }
        }
    }

    if let Some(chained) = &info.chained_function {
        let chained_pc = image_base
            .checked_add(u64::from(chained.begin_address))
            .ok_or_else(|| UnwindError("chained function address overflow".into()))?;
        let (parent_base, parent) = find_entry(chained_pc)
            .ok_or_else(|| UnwindError("no unwind entry for chained function".into()))?;
        if parent_base != image_base {
            return err("chained function is in another module");
        }
        // SAFETY: the registry entry is leaked and immutable.
        let parent = unsafe { &*parent };
        if parent.raw.begin_address != chained.begin_address
            || parent.raw.end_address != chained.end_address
            || parent.raw.unwind_info_rva != chained.unwind_info_rva
        {
            return err("chained RUNTIME_FUNCTION does not match the registry");
        }
        let mut outcome = unwind_one(
            context,
            image_base,
            chained_pc,
            &parent.raw,
            &parent.info,
            pointers,
            true,
            depth + 1,
            handler_type,
        )?;
        outcome.establisher = establisher;
        return Ok(outcome);
    }

    if !machine_frame {
        context.rip = pop_u64(context, bounds)?;
    }
    let (handler, handler_data) = resolve_handler(image_base, info, handler_type)?;
    Ok(FrameOutcome {
        establisher,
        handler,
        handler_data,
    })
}

/// `PEXCEPTION_ROUTINE RtlVirtualUnwind(ULONG HandlerType, DWORD64 ImageBase, DWORD64 ControlPc, PRUNTIME_FUNCTION, PCONTEXT, PVOID*, PULONG64, PKNONVOLATILE_CONTEXT_POINTERS)`.
///
/// The context and the nonvolatile context pointers are updated only when the
/// whole frame unwinds successfully.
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
    // SAFETY: the caller supplied a writable CONTEXT.
    let context = unsafe { &mut *context_record };

    let Some((lookup_base, entry)) = find_entry(control_pc) else {
        // A missing function entry is a leaf function.
        if !function_entry.is_null() {
            return 0;
        }
        let bounds = match stack_bounds() {
            Ok(bounds) => bounds,
            Err(_) => return 0,
        };
        let mut working = *context;
        let establisher = working.rsp;
        match pop_u64(&mut working, bounds) {
            Ok(rip) => working.rip = rip,
            Err(_) => return 0,
        }
        *context = working;
        if !handler_data.is_null() {
            // SAFETY: caller-owned output slot.
            unsafe { *handler_data = std::ptr::null_mut() };
        }
        if !establisher_frame.is_null() {
            // SAFETY: caller-owned output slot.
            unsafe { *establisher_frame = establisher };
        }
        return 0;
    };

    if function_entry.is_null()
        || !std::ptr::eq(function_entry, unsafe {
            &(*entry).raw as *const RuntimeFunction
        })
        || image_base != lookup_base
    {
        return 0;
    }

    // SAFETY: the registry entry is leaked and immutable.
    let entry = unsafe { &*entry };
    let mut working = *context;
    let mut working_pointers = if context_pointers.is_null() {
        None
    } else {
        // SAFETY: the caller supplies a readable KNONVOLATILE_CONTEXT_POINTERS.
        Some(unsafe { *context_pointers })
    };

    let outcome = match unwind_one(
        &mut working,
        lookup_base,
        control_pc,
        &entry.raw,
        &entry.info,
        &mut working_pointers,
        false,
        0,
        handler_type,
    ) {
        Ok(outcome) => outcome,
        Err(_) => return 0,
    };

    *context = working;
    if let Some(pointers) = working_pointers {
        // SAFETY: the caller supplied a writable KNONVOLATILE_CONTEXT_POINTERS.
        unsafe { *context_pointers = pointers };
    }
    if !handler_data.is_null() {
        // SAFETY: caller-owned output slot.
        unsafe { *handler_data = outcome.handler_data };
    }
    if !establisher_frame.is_null() {
        // SAFETY: caller-owned output slot.
        unsafe { *establisher_frame = outcome.establisher };
    }
    outcome.handler
}

fn validate_restore_context(context: &Context) -> Result<()> {
    if context.rip == 0 {
        return err("RtlRestoreContext: RIP is zero");
    }
    if context.rsp & 7 != 0 {
        return err("RtlRestoreContext: RSP is not 8-byte aligned");
    }
    let bounds = stack_bounds()?;
    let scratch = context
        .rsp
        .checked_sub(32)
        .ok_or_else(|| UnwindError("RtlRestoreContext: RSP underflow".into()))?;
    if scratch < bounds.limit || context.rsp > bounds.base {
        return err("RtlRestoreContext: target stack is outside the current stack");
    }
    if context.mxcsr & !0xffff != 0 {
        return err("RtlRestoreContext: MXCSR has reserved bits set");
    }
    if context.seg_cs != 0 && context.seg_cs != USER_CS {
        return err("RtlRestoreContext: target CS is not a user-mode selector");
    }
    Ok(())
}

/// `VOID RtlRestoreContext(PCONTEXT, PEXCEPTION_RECORD)`.
///
/// Restores all GPRs, XMM0-15, MXCSR, EFLAGS, RIP and RSP. A non-null
/// `ExceptionRecord` is only meaningful for `STATUS_LONGJUMP`; that form needs
/// the MSVC jump-buffer layout and is rejected explicitly instead of being
/// silently ignored.
#[unsafe(no_mangle)]
pub extern "win64" fn rtl_restore_context(
    context: *const Context,
    exception_record: *const ExceptionRecord,
) -> ! {
    if context.is_null() {
        eprintln!("[netherite] RtlRestoreContext: null CONTEXT; aborting");
        std::process::abort();
    }
    // SAFETY: the caller supplies a readable CONTEXT.
    let context = unsafe { *context };
    if !exception_record.is_null() {
        // SAFETY: the caller supplies a readable EXCEPTION_RECORD.
        let record = unsafe { &*exception_record };
        if record.exception_code == STATUS_LONGJUMP {
            eprintln!(
                "[netherite] RtlRestoreContext: STATUS_LONGJUMP jump buffers are not supported; aborting"
            );
            std::process::abort();
        }
    }
    if let Err(error) = validate_restore_context(&context) {
        eprintln!("[netherite] {error}; aborting");
        std::process::abort();
    }
    crate::x64_eh::resume_context(&context)
}

type LanguageHandler = unsafe extern "win64" fn(
    *mut ExceptionRecord,
    u64,
    *mut Context,
    *mut DispatcherContext,
) -> i32;

fn call_language_handler(
    handler: usize,
    record: *mut ExceptionRecord,
    establisher: u64,
    context: *mut Context,
    dispatcher: *mut DispatcherContext,
) -> Result<()> {
    // SAFETY: the handler address comes from a validated UNWIND_INFO record and
    // has the documented language-handler signature.
    let function: LanguageHandler = unsafe { std::mem::transmute(handler) };
    let disposition = unsafe { function(record, establisher, context, dispatcher) };
    match disposition {
        -1 | 0 | 1 => Ok(()),
        other => err(format!(
            "language handler returned invalid disposition {other}"
        )),
    }
}

/// Walk frames until `target_frame` and run unwind handlers.
///
/// This is the testable core of `RtlUnwindEx`. It returns the final context
/// with `RIP` set to `target_ip` (when non-null) and `RAX` set to
/// `return_value`.
pub fn unwind_ex_walk(
    target_frame: u64,
    target_ip: u64,
    exception_record: *mut ExceptionRecord,
    return_value: u64,
    context: &mut Context,
    history_table: *mut UnwindHistoryTable,
) -> Result<Context> {
    let mut working = *context;
    let mut synthetic;
    let record = if exception_record.is_null() {
        synthetic = ExceptionRecord {
            exception_code: STATUS_UNWIND,
            exception_flags: EXCEPTION_UNWINDING | EXCEPTION_EXIT_UNWIND,
            exception_record: std::ptr::null_mut(),
            exception_address: working.rip as *mut c_void,
            number_parameters: 0,
            unused_alignment: 0,
            exception_information: [0; 15],
        };
        &mut synthetic as *mut ExceptionRecord
    } else {
        // SAFETY: the caller supplies a writable EXCEPTION_RECORD.
        unsafe {
            (*exception_record).exception_flags |= EXCEPTION_UNWINDING | EXCEPTION_EXIT_UNWIND;
        }
        exception_record
    };

    let bounds = stack_bounds()?;
    let mut visited = Vec::new();
    let mut frames = 0usize;

    loop {
        if frames >= UNWIND_MAX_FRAMES {
            return err("unwind frame limit exceeded (possible stack cycle)");
        }
        if working.rip == 0 {
            return err("unwind reached a zero RIP");
        }
        let previous_rsp = working.rsp;
        match find_entry(working.rip) {
            None => {
                if target_frame == 0 {
                    if target_ip != 0 {
                        working.rip = target_ip;
                    }
                    working.rax = return_value;
                    *context = working;
                    return Ok(working);
                }
                if working.rsp == target_frame {
                    if target_ip != 0 {
                        working.rip = target_ip;
                    }
                    working.rax = return_value;
                    *context = working;
                    return Ok(working);
                }
                let mut leaf = working;
                if pop_u64(&mut leaf, bounds).is_err() {
                    return err("cannot unwind leaf frame: stack read failed");
                }
                if leaf.rsp <= previous_rsp {
                    return err("stack pointer did not advance while unwinding");
                }
                working = leaf;
            }
            Some((image_base, entry)) => {
                // SAFETY: the registry entry is leaked and immutable.
                let entry = unsafe { &*entry };
                let function_begin = image_base
                    .checked_add(u64::from(entry.raw.begin_address))
                    .ok_or_else(|| UnwindError("function begin address overflow".into()))?;
                if working.rip < function_begin {
                    return err("control PC is before its function entry");
                }
                let code_offset = working.rip - function_begin;
                let establisher = get_establisher_frame(&working, &entry.info, code_offset)?;
                if target_frame != 0 {
                    if establisher == target_frame {
                        if target_ip != 0 {
                            working.rip = target_ip;
                        }
                        working.rax = return_value;
                        *context = working;
                        return Ok(working);
                    }
                    if establisher > target_frame {
                        return err("unwind passed the target frame");
                    }
                }
                if visited.contains(&establisher) {
                    return err("unwind frame cycle detected");
                }
                visited.push(establisher);

                let (handler, handler_data) = resolve_handler(
                    image_base,
                    &entry.info,
                    UNW_FLAG_EHANDLER | UNW_FLAG_UHANDLER,
                )?;
                if handler != 0 {
                    let mut dispatcher = DispatcherContext {
                        control_pc: working.rip,
                        image_base,
                        function_entry: &entry.raw as *const RuntimeFunction
                            as *mut RuntimeFunction,
                        establisher_frame: establisher,
                        target_ip,
                        context_record: &mut working,
                        language_handler: handler,
                        handler_data,
                        history_table: history_table as *mut c_void,
                        scope_index: 0,
                        fill0: 0,
                    };
                    call_language_handler(
                        handler,
                        record,
                        establisher,
                        &mut working,
                        &mut dispatcher,
                    )?;
                }

                let mut pointers = None;
                let mut next = working;
                unwind_one(
                    &mut next,
                    image_base,
                    working.rip,
                    &entry.raw,
                    &entry.info,
                    &mut pointers,
                    false,
                    0,
                    0,
                )?;
                if next.rsp <= previous_rsp {
                    return err("stack pointer did not advance while unwinding");
                }
                working = next;
            }
        }
        frames += 1;
    }
}

/// `VOID RtlUnwindEx(PVOID TargetFrame, PVOID TargetIp, PEXCEPTION_RECORD, PVOID ReturnValue, PCONTEXT, PUNWIND_HISTORY_TABLE)`.
///
/// When `TargetIp` is non-null the final context is restored and control is
/// transferred to it. When it is null the updated context is written back and
/// the function returns, matching the documented "return to caller" form.
#[unsafe(no_mangle)]
pub extern "win64" fn rtl_unwind_ex(
    target_frame: *mut c_void,
    target_ip: *mut c_void,
    exception_record: *mut ExceptionRecord,
    return_value: *mut c_void,
    context_record: *mut Context,
    history_table: *mut c_void,
) {
    if context_record.is_null() {
        eprintln!("[netherite] RtlUnwindEx: null CONTEXT; aborting");
        std::process::abort();
    }
    // SAFETY: the caller supplies a writable CONTEXT.
    let mut context = unsafe { *context_record };
    let result = unwind_ex_walk(
        target_frame as u64,
        target_ip as u64,
        exception_record,
        return_value as u64,
        &mut context,
        history_table as *mut UnwindHistoryTable,
    );
    match result {
        Ok(final_context) => {
            // SAFETY: the caller supplied a writable CONTEXT.
            unsafe { *context_record = final_context };
            if target_ip.is_null() {
                return;
            }
            if let Err(error) = validate_restore_context(&final_context) {
                eprintln!("[netherite] RtlUnwindEx: {error}; aborting");
                std::process::abort();
            }
            crate::x64_eh::resume_context(&final_context)
        }
        Err(error) => {
            eprintln!("[netherite] RtlUnwindEx: {error}; aborting");
            std::process::abort();
        }
    }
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

/// Dispatch an exception through the registered unwind tables.
///
/// Returns `true` only when a handler accepted the exception and control was
/// transferred (via `resume_context`, so this function does not actually
/// return on that path). Returns `false` when no handler accepted it; the
/// caller must then abort explicitly.
pub fn dispatch_exception(record: *mut ExceptionRecord, context: *mut Context) -> bool {
    if record.is_null() || context.is_null() {
        return false;
    }
    // SAFETY: caller-owned pointers.
    let mut working = unsafe { *context };

    let mut frames = 0usize;
    loop {
        if frames >= UNWIND_MAX_FRAMES {
            break;
        }
        if working.rip == 0 {
            break;
        }
        let Some((image_base, entry_ptr)) = find_entry(working.rip) else {
            break;
        };
        // SAFETY: registry entry is leaked and immutable.
        let entry = unsafe { &*entry_ptr };
        let function_begin = image_base.saturating_add(u64::from(entry.raw.begin_address));
        if working.rip < function_begin {
            break;
        }
        let code_offset = working.rip - function_begin;
        let establisher =
            get_establisher_frame(&working, &entry.info, code_offset).unwrap_or(working.rsp);

        if entry.info.flags as u32 & UNW_FLAG_EHANDLER != 0 {
            let (handler, handler_data) =
                resolve_handler(image_base, &entry.info, UNW_FLAG_EHANDLER)
                    .unwrap_or((0usize, std::ptr::null_mut()));
            if handler != 0 {
                let mut dispatcher = DispatcherContext {
                    control_pc: working.rip,
                    image_base,
                    function_entry: &entry.raw as *const RuntimeFunction as *mut RuntimeFunction,
                    establisher_frame: establisher,
                    target_ip: 0,
                    context_record: &mut working,
                    language_handler: handler,
                    handler_data,
                    history_table: std::ptr::null_mut(),
                    scope_index: 0,
                    fill0: 0,
                };
                // SAFETY: handler address comes from a validated UNWIND_INFO.
                let function: LanguageHandler = unsafe { std::mem::transmute(handler) };
                let disposition =
                    unsafe { function(record, establisher, &mut working, &mut dispatcher) };
                match disposition {
                    x if x == crate::x64_eh::EXCEPTION_CONTINUE_EXECUTION => {
                        // SAFETY: caller-owned context.
                        unsafe { *context = working };
                        crate::x64_eh::resume_context(unsafe { &*context })
                    }
                    1 => {
                        let target_ip = dispatcher.target_ip;
                        if target_ip != 0 {
                            // SAFETY: record and context are caller-owned.
                            unsafe {
                                (*record).exception_flags |=
                                    EXCEPTION_UNWINDING | EXCEPTION_EXIT_UNWIND;
                            }
                            rtl_unwind_ex(
                                establisher as *mut std::ffi::c_void,
                                target_ip as *mut std::ffi::c_void,
                                record,
                                std::ptr::null_mut(),
                                context,
                                std::ptr::null_mut(),
                            );
                            return true;
                        }
                    }
                    _ => {}
                }
            }
        }

        // Virtual-unwind one frame to reach the caller.
        let mut pointers = NonvolatileContextPointers::default();
        let mut handler_data_out = std::ptr::null_mut();
        let mut establisher_out = 0u64;
        let prev_rsp = working.rsp;
        let _ = rtl_virtual_unwind(
            0,
            image_base,
            working.rip,
            &entry.raw as *const RuntimeFunction,
            &mut working,
            &mut handler_data_out,
            &mut establisher_out,
            &mut pointers,
        );
        if working.rsp <= prev_rsp {
            break;
        }
        frames += 1;
    }

    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use pe_analyzer::unwind::{ChainedRuntimeFunction, DecodedUnwindCode};
    use std::hint::black_box;
    use std::sync::Mutex;

    static TEST_LOCK: Mutex<()> = Mutex::new(());

    #[repr(align(4096))]
    struct TestImage([u8; 0x4000]);

    impl TestImage {
        fn new() -> Box<Self> {
            Box::new(Self([0xCC; 0x4000]))
        }

        fn base(&self) -> u64 {
            self.0.as_ptr() as u64
        }

        fn write(&mut self, rva: usize, bytes: &[u8]) {
            self.0[rva..rva + bytes.len()].copy_from_slice(bytes);
        }
    }

    #[repr(align(16))]
    struct Stack([u64; 128]);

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

    fn function(
        begin: u32,
        end: u32,
        unwind_info: UnwindInfo,
    ) -> pe_analyzer::unwind::RuntimeFunction {
        pe_analyzer::unwind::RuntimeFunction {
            begin_address: begin,
            end_address: end,
            unwind_info_rva: 0x2000,
            unwind_info,
        }
    }

    fn register(image: &TestImage, functions: &[pe_analyzer::unwind::RuntimeFunction]) {
        register_module(image.base(), 0x4000, functions).expect("valid module");
    }

    fn entry_at(pc: u64) -> *mut RuntimeFunction {
        let mut image_base = 0u64;
        let entry = rtl_lookup_function_entry(pc, &mut image_base, std::ptr::null_mut());
        assert!(!entry.is_null(), "no entry for {pc:#x}");
        entry
    }

    fn unwind(entry: *mut RuntimeFunction, pc: u64, context: &mut Context) -> usize {
        rtl_virtual_unwind(
            0,
            find_entry(pc).expect("module").0,
            pc,
            entry,
            context,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        )
    }

    #[test]
    fn history_table_layout_matches_winnt() {
        use std::mem::{offset_of, size_of};
        assert_eq!(size_of::<UnwindHistoryTable>(), 216);
        assert_eq!(offset_of!(UnwindHistoryTable, low_address), 8);
        assert_eq!(offset_of!(UnwindHistoryTable, high_address), 16);
        assert_eq!(offset_of!(UnwindHistoryTable, entry), 24);
        assert_eq!(size_of::<UnwindHistoryTableEntry>(), 16);
    }

    #[test]
    fn registry_lookup_uses_absolute_ranges_and_history() {
        let _guard = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        clear_registry();
        let image = TestImage::new();
        register(&image, &[function(0x1000, 0x1100, info(Vec::new(), 0))]);
        let entry = entry_at(image.base() + 0x1040);
        // SAFETY: the returned entry is a valid leaked RUNTIME_FUNCTION.
        assert_eq!(unsafe { (*entry).begin_address }, 0x1000);
        for pc in [
            image.base() + 0x0fff,
            image.base() + 0x1100,
            image.base() + 0x2_0000,
        ] {
            let mut image_base = 0u64;
            assert!(rtl_lookup_function_entry(pc, &mut image_base, std::ptr::null_mut()).is_null());
        }

        let mut history = UnwindHistoryTable::default();
        let mut image_base = 0u64;
        let first = rtl_lookup_function_entry(
            image.base() + 0x1040,
            &mut image_base,
            &mut history as *mut UnwindHistoryTable as *mut c_void,
        );
        assert_eq!(first, entry);
        assert_eq!(history.count, 1);
        assert_eq!(history.entry[0].image_base, image.base());
        assert_eq!(history.entry[0].function_entry, entry);
        assert_eq!(history.low_address, image.base());
        assert_eq!(history.high_address, image.base() + 0x4000);
        clear_registry();
    }

    #[test]
    fn lookup_across_modules_and_unregister() {
        let _guard = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        clear_registry();
        let first = TestImage::new();
        let second = TestImage::new();
        register(&first, &[function(0x1000, 0x1100, info(Vec::new(), 0))]);
        register(&second, &[function(0x1000, 0x1100, info(Vec::new(), 0))]);
        assert!(!entry_at(first.base() + 0x1040).is_null());
        assert!(!entry_at(second.base() + 0x1040).is_null());
        unregister_module(first.base());
        let mut image_base = 0u64;
        assert!(rtl_lookup_function_entry(
            first.base() + 0x1040,
            &mut image_base,
            std::ptr::null_mut()
        )
        .is_null());
        assert!(!entry_at(second.base() + 0x1040).is_null());
        clear_registry();
    }

    #[test]
    fn invalid_module_metadata_is_rejected() {
        let _guard = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        clear_registry();
        let image = TestImage::new();
        let bad_register = info(
            vec![DecodedUnwindCode {
                code_offset: 1,
                operation: UnwindOperation::PushNonVol { register: 0 },
            }],
            2,
        );
        assert!(register_module(
            image.base(),
            0x4000,
            &[function(0x1000, 0x1100, bad_register)]
        )
        .is_err());
        let overlapping = [
            function(0x1000, 0x1100, info(Vec::new(), 0)),
            function(0x1080, 0x1200, info(Vec::new(), 0)),
        ];
        assert!(register_module(image.base(), 0x4000, &overlapping).is_err());
        clear_registry();
    }

    #[test]
    fn leaf_function_pops_return_address() {
        let _guard = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        clear_registry();
        let mut stack = Stack([0; 128]);
        stack.0[0] = 0x1234_5678_9abc_def0;
        let base = stack.0.as_ptr() as u64;
        let mut context = Context {
            rsp: base,
            ..Context::default()
        };
        let handler = rtl_virtual_unwind(
            0,
            0,
            base,
            std::ptr::null_mut(),
            &mut context,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        );
        assert_eq!(handler, 0);
        assert_eq!(context.rip, stack.0[0]);
        assert_eq!(context.rsp, base + 8);
        let _ = black_box(&stack);
    }

    #[test]
    fn partial_prologue_skips_unexecuted_codes() {
        let _guard = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        clear_registry();
        let image = TestImage::new();
        register(
            &image,
            &[function(
                0x1000,
                0x1100,
                info(
                    vec![
                        DecodedUnwindCode {
                            code_offset: 5,
                            operation: UnwindOperation::AllocateSmall { size: 0x20 },
                        },
                        DecodedUnwindCode {
                            code_offset: 1,
                            operation: UnwindOperation::PushNonVol { register: 3 },
                        },
                    ],
                    6,
                ),
            )],
        );
        let mut stack = Stack([0; 128]);
        let base = stack.0.as_ptr() as u64;
        stack.0[0] = 0xbbbb_bbbb_bbbb_bbbb;
        stack.0[1] = 0xdead_beef_0000_0001;
        let mut context = Context {
            rsp: base,
            ..Context::default()
        };
        let pc = image.base() + 0x1003;
        let entry = entry_at(pc);
        assert_eq!(unwind(entry, pc, &mut context), 0);
        assert_eq!(context.rbx, stack.0[0]);
        assert_eq!(context.rip, stack.0[1]);
        assert_eq!(context.rsp, base + 0x10);
        let _ = black_box(&stack);
        clear_registry();
    }

    #[test]
    fn full_prologue_restores_all_nonvolatile_registers() {
        let _guard = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        clear_registry();
        let image = TestImage::new();
        let registers = [15u8, 14, 13, 12, 7, 6, 5, 3];
        let operations = registers
            .iter()
            .enumerate()
            .map(|(index, register)| DecodedUnwindCode {
                code_offset: (registers.len() - index) as u8,
                operation: UnwindOperation::PushNonVol {
                    register: *register,
                },
            })
            .collect();
        register(&image, &[function(0x1000, 0x1100, info(operations, 8))]);
        let mut stack = Stack([0; 128]);
        let base = stack.0.as_ptr() as u64;
        for (index, register) in registers.iter().enumerate() {
            stack.0[index] = 0x1000_0000_0000_0000 | u64::from(*register);
        }
        stack.0[registers.len()] = 0xdead_beef_0000_0003;
        let mut context = Context {
            rsp: base,
            ..Context::default()
        };
        let pc = image.base() + 0x1080;
        let entry = entry_at(pc);
        assert_eq!(unwind(entry, pc, &mut context), 0);
        for (index, register) in registers.iter().enumerate() {
            assert_eq!(context.gpr(*register), stack.0[index]);
        }
        assert_eq!(context.rip, stack.0[registers.len()]);
        assert_eq!(context.rsp, base + (registers.len() as u64 + 1) * 8);
        let _ = black_box(&stack);
        clear_registry();
    }

    #[test]
    fn alloc_small_and_both_alloc_large_forms() {
        let _guard = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        clear_registry();
        let image = TestImage::new();
        register(
            &image,
            &[function(
                0x1000,
                0x1100,
                info(
                    vec![
                        DecodedUnwindCode {
                            code_offset: 1,
                            operation: UnwindOperation::AllocateLarge { size: 0x300 },
                        },
                        DecodedUnwindCode {
                            code_offset: 0,
                            operation: UnwindOperation::AllocateSmall { size: 0x20 },
                        },
                    ],
                    2,
                ),
            )],
        );
        let mut stack = Stack([0; 128]);
        let base = stack.0.as_ptr() as u64;
        stack.0[0x320 / 8] = 0xdead_beef_0000_0004;
        let mut context = Context {
            rsp: base,
            ..Context::default()
        };
        let pc = image.base() + 0x1080;
        let entry = entry_at(pc);
        assert_eq!(unwind(entry, pc, &mut context), 0);
        assert_eq!(context.rip, stack.0[0x320 / 8]);
        assert_eq!(context.rsp, base + 0x328);
        let _ = black_box(&stack);
        clear_registry();
    }

    #[test]
    fn save_nonvolatile_and_far_are_applied() {
        let _guard = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        clear_registry();
        let image = TestImage::new();
        register(
            &image,
            &[function(
                0x1000,
                0x1100,
                info(
                    vec![
                        DecodedUnwindCode {
                            code_offset: 2,
                            operation: UnwindOperation::SaveNonVol {
                                register: 12,
                                stack_offset: 0x10,
                            },
                        },
                        DecodedUnwindCode {
                            code_offset: 1,
                            operation: UnwindOperation::SaveNonVolFar {
                                register: 13,
                                stack_offset: 0x20,
                            },
                        },
                    ],
                    3,
                ),
            )],
        );
        let mut stack = Stack([0; 128]);
        let base = stack.0.as_ptr() as u64;
        stack.0[0] = 0xdead_beef_0000_0005;
        stack.0[2] = 0xcccc_cccc_cccc_cccc;
        stack.0[4] = 0xdddd_dddd_dddd_dddd;
        let mut context = Context {
            rsp: base,
            ..Context::default()
        };
        let pc = image.base() + 0x1080;
        let entry = entry_at(pc);
        assert_eq!(unwind(entry, pc, &mut context), 0);
        assert_eq!(context.r12, stack.0[2]);
        assert_eq!(context.r13, stack.0[4]);
        assert_eq!(context.rip, stack.0[0]);
        assert_eq!(context.rsp, base + 8);
        let _ = black_box(&stack);
        clear_registry();
    }

    #[test]
    fn save_xmm128_and_far_are_applied() {
        let _guard = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        clear_registry();
        let image = TestImage::new();
        register(
            &image,
            &[function(
                0x1000,
                0x1100,
                info(
                    vec![
                        DecodedUnwindCode {
                            code_offset: 2,
                            operation: UnwindOperation::SaveXmm128 {
                                register: 6,
                                stack_offset: 0x20,
                            },
                        },
                        DecodedUnwindCode {
                            code_offset: 1,
                            operation: UnwindOperation::SaveXmm128Far {
                                register: 7,
                                stack_offset: 0x40,
                            },
                        },
                    ],
                    3,
                ),
            )],
        );
        let mut stack = Stack([0; 128]);
        let base = stack.0.as_ptr() as u64;
        stack.0[0] = 0xdead_beef_0000_0006;
        stack.0[4] = 0x1111_1111_1111_1111;
        stack.0[5] = 0x2222_2222_2222_2222;
        stack.0[8] = 0x3333_3333_3333_3333;
        stack.0[9] = 0x4444_4444_4444_4444;
        let mut context = Context {
            rsp: base,
            ..Context::default()
        };
        let pc = image.base() + 0x1080;
        let entry = entry_at(pc);
        assert_eq!(unwind(entry, pc, &mut context), 0);
        assert_eq!(
            context.xmm(6),
            M128A {
                low: stack.0[4],
                high: stack.0[5] as i64
            }
        );
        assert_eq!(
            context.xmm(7),
            M128A {
                low: stack.0[8],
                high: stack.0[9] as i64
            }
        );
        assert_eq!(context.rip, stack.0[0]);
        assert_eq!(context.rsp, base + 8);
        let _ = black_box(&stack);
        clear_registry();
    }

    #[test]
    fn set_frame_pointer_uses_scaled_offset() {
        let _guard = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        clear_registry();
        let image = TestImage::new();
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
        unwind_info.frame_offset = 2;
        register(&image, &[function(0x1000, 0x1100, unwind_info)]);
        let mut stack = Stack([0; 128]);
        let base = stack.0.as_ptr() as u64;
        let frame_top = base + 0x100;
        stack.0[0x100 / 8] = 0xaaaa_bbbb_cccc_dddd;
        stack.0[0x100 / 8 + 1] = 0xdead_beef_0000_0007;
        let mut context = Context {
            rsp: frame_top - 0x20,
            rbp: frame_top,
            ..Context::default()
        };
        let pc = image.base() + 0x1080;
        let entry = entry_at(pc);
        assert_eq!(unwind(entry, pc, &mut context), 0);
        assert_eq!(context.rbp, stack.0[0x100 / 8]);
        assert_eq!(context.rip, stack.0[0x100 / 8 + 1]);
        assert_eq!(context.rsp, frame_top + 0x10);
        let _ = black_box(&stack);
        clear_registry();
    }

    #[test]
    fn push_machine_frame_without_error_code() {
        let _guard = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        clear_registry();
        let image = TestImage::new();
        register(
            &image,
            &[function(
                0x1000,
                0x1100,
                info(
                    vec![DecodedUnwindCode {
                        code_offset: 1,
                        operation: UnwindOperation::PushMachineFrame {
                            has_error_code: false,
                        },
                    }],
                    2,
                ),
            )],
        );
        let mut stack = Stack([0; 128]);
        let base = stack.0.as_ptr() as u64;
        stack.0[0] = 0xdead_beef_0000_0008;
        stack.0[1] = 0x33;
        stack.0[2] = 0x202;
        stack.0[3] = base + 0x200;
        stack.0[4] = 0x2b;
        let mut context = Context {
            rsp: base,
            ..Context::default()
        };
        let pc = image.base() + 0x1080;
        let entry = entry_at(pc);
        assert_eq!(unwind(entry, pc, &mut context), 0);
        assert_eq!(context.rip, stack.0[0]);
        assert_eq!(context.seg_cs, 0x33);
        assert_eq!(context.eflags, 0x202);
        assert_eq!(context.rsp, base + 0x200);
        assert_eq!(context.seg_ss, 0x2b);
        let _ = black_box(&stack);
        clear_registry();
    }

    #[test]
    fn push_machine_frame_with_error_code() {
        let _guard = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        clear_registry();
        let image = TestImage::new();
        register(
            &image,
            &[function(
                0x1000,
                0x1100,
                info(
                    vec![DecodedUnwindCode {
                        code_offset: 1,
                        operation: UnwindOperation::PushMachineFrame {
                            has_error_code: true,
                        },
                    }],
                    2,
                ),
            )],
        );
        let mut stack = Stack([0; 128]);
        let base = stack.0.as_ptr() as u64;
        stack.0[0] = 0xdead_beef_0000_0009; // error code
        stack.0[1] = 0xdead_beef_0000_000a; // RIP
        stack.0[2] = 0x33;
        stack.0[3] = 0x202;
        stack.0[4] = base + 0x200;
        stack.0[5] = 0x2b;
        let mut context = Context {
            rsp: base,
            ..Context::default()
        };
        let pc = image.base() + 0x1080;
        let entry = entry_at(pc);
        assert_eq!(unwind(entry, pc, &mut context), 0);
        assert_eq!(context.rip, stack.0[1]);
        assert_eq!(context.rsp, base + 0x200);
        let _ = black_box(&stack);
        clear_registry();
    }

    #[test]
    fn chained_unwind_replays_parent_codes() {
        let _guard = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        clear_registry();
        let image = TestImage::new();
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
            unwind_info_rva: 0x2000,
        });
        let parent = info(
            vec![DecodedUnwindCode {
                code_offset: 0,
                operation: UnwindOperation::PushNonVol { register: 3 },
            }],
            1,
        );
        register(
            &image,
            &[
                function(0x1000, 0x1100, child),
                function(0x2000, 0x2100, parent),
            ],
        );
        let mut stack = Stack([0; 128]);
        let base = stack.0.as_ptr() as u64;
        stack.0[0x120 / 8] = 0xbbbb_bbbb_bbbb_bbbb;
        stack.0[0x120 / 8 + 1] = 0xdead_beef_0000_0002;
        let mut context = Context {
            rsp: base + 0x100,
            ..Context::default()
        };
        let pc = image.base() + 0x1080;
        let entry = entry_at(pc);
        assert_eq!(unwind(entry, pc, &mut context), 0);
        assert_eq!(context.rbx, stack.0[0x120 / 8]);
        assert_eq!(context.rip, stack.0[0x120 / 8 + 1]);
        assert_eq!(context.rsp, base + 0x130);
        let _ = black_box(&stack);
        clear_registry();
    }

    #[test]
    fn out_of_range_stack_read_is_rejected_without_partial_context() {
        let _guard = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        clear_registry();
        let image = TestImage::new();
        register(
            &image,
            &[function(
                0x1000,
                0x1100,
                info(
                    vec![
                        DecodedUnwindCode {
                            code_offset: 2,
                            operation: UnwindOperation::PushNonVol { register: 3 },
                        },
                        DecodedUnwindCode {
                            code_offset: 1,
                            operation: UnwindOperation::PushNonVol { register: 5 },
                        },
                    ],
                    3,
                ),
            )],
        );
        let mut context = Context {
            rsp: 0x1000,
            rbx: 0x1111,
            rbp: 0x2222,
            ..Context::default()
        };
        let original = context;
        let mut pointers = NonvolatileContextPointers::default();
        let mut establisher = 0xdead_beefu64;
        let pc = image.base() + 0x1080;
        let entry = entry_at(pc);
        let handler = rtl_virtual_unwind(
            0,
            image.base(),
            pc,
            entry,
            &mut context,
            std::ptr::null_mut(),
            &mut establisher,
            &mut pointers,
        );
        assert_eq!(handler, 0);
        assert_eq!(context.rbx, original.rbx);
        assert_eq!(context.rbp, original.rbp);
        assert_eq!(context.rsp, original.rsp);
        assert_eq!(context.rip, original.rip);
        assert_eq!(establisher, 0xdead_beef);
        assert!(pointers.integer.iter().all(|pointer| pointer.is_null()));
        clear_registry();
    }

    #[test]
    fn epilogue_ret_forms() {
        let _guard = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        clear_registry();
        for (bytes, expected) in [
            (&[0xC3u8][..], 8u64),
            (&[0xC2, 0x10, 0x00][..], 0x18),
            (&[0xF3, 0xC3][..], 8),
        ] {
            let mut image = TestImage::new();
            image.write(0x1000, bytes);
            register(&image, &[function(0x1000, 0x1100, info(Vec::new(), 0))]);
            let mut stack = Stack([0; 128]);
            let base = stack.0.as_ptr() as u64;
            stack.0[0] = 0xdead_beef_0000_0010;
            let mut context = Context {
                rsp: base,
                ..Context::default()
            };
            let pc = image.base() + 0x1000;
            let entry = entry_at(pc);
            assert_eq!(unwind(entry, pc, &mut context), 0);
            assert_eq!(context.rip, stack.0[0]);
            assert_eq!(context.rsp, base + expected);
            let _ = black_box(&stack);
            clear_registry();
        }
    }

    #[test]
    fn epilogue_stack_adjustments_and_pops() {
        let _guard = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        clear_registry();
        // add rsp, imm8; pop rbx; ret
        let mut image = TestImage::new();
        image.write(0x1000, &[0x48, 0x83, 0xC4, 0x20, 0x5B, 0xC3]);
        register(&image, &[function(0x1000, 0x1100, info(Vec::new(), 0))]);
        let mut stack = Stack([0; 128]);
        let base = stack.0.as_ptr() as u64;
        stack.0[4] = 0xbbbb_bbbb_bbbb_bbbb;
        stack.0[5] = 0xdead_beef_0000_0011;
        let mut context = Context {
            rsp: base,
            ..Context::default()
        };
        let pc = image.base() + 0x1000;
        let entry = entry_at(pc);
        assert_eq!(unwind(entry, pc, &mut context), 0);
        assert_eq!(context.rbx, stack.0[4]);
        assert_eq!(context.rip, stack.0[5]);
        assert_eq!(context.rsp, base + 0x30);
        clear_registry();

        // add rsp, imm32; ret
        let mut image = TestImage::new();
        image.write(0x1000, &[0x48, 0x81, 0xC4, 0x00, 0x01, 0x00, 0x00, 0xC3]);
        register(&image, &[function(0x1000, 0x1100, info(Vec::new(), 0))]);
        let mut stack = Stack([0; 128]);
        let base = stack.0.as_ptr() as u64;
        stack.0[0x100 / 8] = 0xdead_beef_0000_0012;
        let mut context = Context {
            rsp: base,
            ..Context::default()
        };
        let pc = image.base() + 0x1000;
        let entry = entry_at(pc);
        assert_eq!(unwind(entry, pc, &mut context), 0);
        assert_eq!(context.rip, stack.0[0x100 / 8]);
        assert_eq!(context.rsp, base + 0x108);
        clear_registry();
    }

    #[test]
    fn epilogue_lea_rsp_uses_frame_register() {
        let _guard = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        clear_registry();
        let mut image = TestImage::new();
        image.write(0x1000, &[0x48, 0x8D, 0x65, 0x20, 0xC3]);
        let mut unwind_info = info(Vec::new(), 0);
        unwind_info.frame_register = 5;
        register(&image, &[function(0x1000, 0x1100, unwind_info)]);
        let mut stack = Stack([0; 128]);
        let base = stack.0.as_ptr() as u64;
        stack.0[0x120 / 8] = 0xdead_beef_0000_0013;
        let mut context = Context {
            rsp: base,
            rbp: base + 0x100,
            ..Context::default()
        };
        let pc = image.base() + 0x1000;
        let entry = entry_at(pc);
        assert_eq!(unwind(entry, pc, &mut context), 0);
        assert_eq!(context.rip, stack.0[0x120 / 8]);
        assert_eq!(context.rsp, base + 0x128);
        clear_registry();
    }

    #[test]
    fn epilogue_jump_and_mid_epilogue_entry() {
        let _guard = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        clear_registry();
        // jmp +2 over two bytes to a ret at 0x1004.
        let mut image = TestImage::new();
        image.write(0x1000, &[0xEB, 0x02, 0xCC, 0xCC, 0xC3]);
        register(&image, &[function(0x1000, 0x1100, info(Vec::new(), 0))]);
        let mut stack = Stack([0; 128]);
        let base = stack.0.as_ptr() as u64;
        stack.0[0] = 0xdead_beef_0000_0014;
        let mut context = Context {
            rsp: base,
            ..Context::default()
        };
        let pc = image.base() + 0x1000;
        let entry = entry_at(pc);
        assert_eq!(unwind(entry, pc, &mut context), 0);
        assert_eq!(context.rip, stack.0[0]);
        assert_eq!(context.rsp, base + 8);
        clear_registry();

        // ControlPc in the middle of add rsp, 0x20; pop rbx; ret.
        let mut image = TestImage::new();
        image.write(0x1000, &[0x48, 0x83, 0xC4, 0x20, 0x5B, 0xC3]);
        register(&image, &[function(0x1000, 0x1100, info(Vec::new(), 0))]);
        let mut stack = Stack([0; 128]);
        let base = stack.0.as_ptr() as u64;
        stack.0[4] = 0xbbbb_bbbb_bbbb_bbbb;
        stack.0[5] = 0xdead_beef_0000_0015;
        let mut context = Context {
            rsp: base + 0x20,
            ..Context::default()
        };
        let pc = image.base() + 0x1004;
        let entry = entry_at(pc);
        assert_eq!(unwind(entry, pc, &mut context), 0);
        assert_eq!(context.rbx, stack.0[4]);
        assert_eq!(context.rip, stack.0[5]);
        assert_eq!(context.rsp, base + 0x30);
        clear_registry();
    }

    #[test]
    fn invalid_epilogue_sequences_are_rejected() {
        let _guard = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        clear_registry();
        let mut image = TestImage::new();
        image.write(0x1000, &[0x90, 0xC3]); // nop; ret
        register(&image, &[function(0x1000, 0x1100, info(Vec::new(), 0))]);
        let mut context = Context::default();
        let mut visited = Vec::new();
        let bounds = stack_bounds().expect("stack");
        let result = decode_epilogue(
            &mut context,
            image.base() + 0x1000,
            image.base() + 0x1000,
            image.base() + 0x1100,
            image.base() + 0x4000,
            bounds,
            &info(Vec::new(), 0),
            &mut visited,
        );
        assert!(result.is_err());
        clear_registry();
    }

    #[test]
    fn dynamic_function_table_registration_and_removal() {
        let _guard = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        clear_registry();
        let mut buffer = vec![0u8; 0x1000];
        let base = buffer.as_ptr() as u64;
        // RUNTIME_FUNCTION at 0x100: [0x10, 0x20), UNWIND_INFO at 0x200.
        buffer[0x100..0x104].copy_from_slice(&0x10u32.to_le_bytes());
        buffer[0x104..0x108].copy_from_slice(&0x20u32.to_le_bytes());
        buffer[0x108..0x10c].copy_from_slice(&0x200u32.to_le_bytes());
        buffer[0x200] = 1; // version 1, no flags, no codes
        let table = (base + 0x100) as *const RuntimeFunction;
        assert_eq!(rtl_add_function_table(table, 1, base), 1);
        let mut image_base = 0u64;
        let entry = rtl_lookup_function_entry(base + 0x18, &mut image_base, std::ptr::null_mut());
        assert!(!entry.is_null());
        assert_eq!(image_base, base);
        assert_eq!(rtl_delete_function_table(table), 1);
        assert!(
            rtl_lookup_function_entry(base + 0x18, &mut image_base, std::ptr::null_mut()).is_null()
        );
        assert_eq!(rtl_delete_function_table(table), 0);
        clear_registry();
    }

    #[test]
    fn unwind_ex_walks_multiple_frames_and_stops_at_target() {
        let _guard = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        clear_registry();
        let image = TestImage::new();
        register(
            &image,
            &[
                function(
                    0x1000,
                    0x1100,
                    info(
                        vec![DecodedUnwindCode {
                            code_offset: 1,
                            operation: UnwindOperation::PushNonVol { register: 3 },
                        }],
                        2,
                    ),
                ),
                function(
                    0x2000,
                    0x2100,
                    info(
                        vec![DecodedUnwindCode {
                            code_offset: 1,
                            operation: UnwindOperation::PushNonVol { register: 5 },
                        }],
                        2,
                    ),
                ),
            ],
        );
        let mut stack = Stack([0; 128]);
        let base = stack.0.as_ptr() as u64;
        stack.0[0] = 0xbbbb_bbbb_bbbb_bbbb;
        stack.0[1] = image.base() + 0x2080;
        stack.0[2] = 0xdddd_dddd_dddd_dddd;
        stack.0[3] = 0xdead_beef_0000_0016;
        let mut context = Context {
            rsp: base,
            rip: image.base() + 0x1080,
            ..Context::default()
        };
        let target = base + 0x10;
        let result = unwind_ex_walk(
            target,
            0xdead_beef_0000_0017,
            std::ptr::null_mut(),
            0x1234,
            &mut context,
            std::ptr::null_mut(),
        )
        .expect("walk to target");
        assert_eq!(result.rbx, stack.0[0]);
        assert_eq!(result.rbp, 0);
        assert_eq!(result.rip, 0xdead_beef_0000_0017);
        assert_eq!(result.rsp, target);
        assert_eq!(result.rax, 0x1234);

        let mut context = Context {
            rsp: base,
            rip: image.base() + 0x1080,
            ..Context::default()
        };
        let result = unwind_ex_walk(
            0,
            0,
            std::ptr::null_mut(),
            0x5678,
            &mut context,
            std::ptr::null_mut(),
        )
        .expect("walk all frames");
        assert_eq!(result.rbx, stack.0[0]);
        assert_eq!(result.rbp, stack.0[2]);
        assert_eq!(result.rip, stack.0[3]);
        assert_eq!(result.rsp, base + 0x20);
        assert_eq!(result.rax, 0x5678);
        let _ = black_box(&stack);
        clear_registry();
    }

    static HANDLER_CALLS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    static HANDLER_FRAME: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

    extern "win64" fn test_language_handler(
        _record: *mut ExceptionRecord,
        establisher: u64,
        _context: *mut Context,
        _dispatcher: *mut DispatcherContext,
    ) -> i32 {
        HANDLER_CALLS.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        HANDLER_FRAME.store(establisher, std::sync::atomic::Ordering::SeqCst);
        0
    }

    #[test]
    fn unwind_ex_calls_language_handler() {
        let _guard = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        clear_registry();
        HANDLER_CALLS.store(0, std::sync::atomic::Ordering::SeqCst);
        let handler_address = test_language_handler as *const () as usize as u64;
        let base = handler_address - 0x1000;
        let mut unwind_info = info(Vec::new(), 0xFF);
        unwind_info.flags = UNW_FLAG_UHANDLER as u8;
        unwind_info.handler_rva = Some(0x1000);
        let functions = [pe_analyzer::unwind::RuntimeFunction {
            begin_address: 0x1000,
            end_address: 0x1100,
            unwind_info_rva: 0x2000,
            unwind_info,
        }];
        register_module(base, 0x10000, &functions).expect("handler module");
        let mut stack = Stack([0; 128]);
        let stack_base = stack.0.as_ptr() as u64;
        stack.0[0] = 0xdead_beef_0000_0018;
        let mut context = Context {
            rsp: stack_base,
            rip: base + 0x1080,
            ..Context::default()
        };
        let result = unwind_ex_walk(
            0,
            0,
            std::ptr::null_mut(),
            0,
            &mut context,
            std::ptr::null_mut(),
        )
        .expect("handler walk");
        assert_eq!(HANDLER_CALLS.load(std::sync::atomic::Ordering::SeqCst), 1);
        assert_eq!(
            HANDLER_FRAME.load(std::sync::atomic::Ordering::SeqCst),
            stack_base
        );
        assert_eq!(result.rip, stack.0[0]);
        let _ = black_box(&stack);
        clear_registry();
    }

    #[test]
    fn restore_context_validation_rejects_bad_state() {
        let _guard = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        let mut context = Context::default();
        assert!(validate_restore_context(&context).is_err());
        context.rip = 0x1000;
        context.rsp = 0x1000;
        assert!(validate_restore_context(&context).is_err());
        context.mxcsr = 0x1_0000;
        assert!(validate_restore_context(&context).is_err());
    }

    #[test]
    fn restore_context_child() {
        if std::env::var_os("NETHERITE_RESTORE_CHILD").is_none() {
            return;
        }
        extern "win64" fn landing() -> ! {
            println!("RESTORED");
            std::process::exit(0);
        }
        let mut stack = Stack([0; 128]);
        let base = stack.0.as_ptr() as u64;
        let context = Context {
            rsp: base + 0x108,
            rip: landing as *const () as usize as u64,
            rax: 0x1234,
            ..Context::default()
        };
        rtl_restore_context(&context, std::ptr::null());
    }

    #[test]
    fn restore_context_transfers_control() {
        let _guard = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        let executable = std::env::current_exe().expect("test executable");
        let output = std::process::Command::new(executable)
            .args([
                "--exact",
                "unwind::tests::restore_context_child",
                "--nocapture",
            ])
            .env("NETHERITE_RESTORE_CHILD", "1")
            .output()
            .expect("spawn child");
        assert!(
            output.status.success(),
            "child failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(String::from_utf8_lossy(&output.stdout).contains("RESTORED"));
    }
}
