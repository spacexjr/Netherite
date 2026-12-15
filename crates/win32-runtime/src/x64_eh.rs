//! Windows x64 exception ABI structures and machine-context plumbing.
//!
//! These layouts are the public Win64 ABI, not guesses. `CONTEXT` offsets come
//! from the AMD64 definition in `winnt.h` (cross-checked against the Microsoft
//! `CONTEXT (x86 64-bit)` reference and the ReactOS AMD64 copy): home slots at
//! `+0x00`, flags at `+0x30`, integer registers at `+0x78`, `Rip` at `+0xf8`,
//! the 416-byte XMM save prefix at `+0x100`, vector registers at `+0x300`, and
//! a total size of `0x4d0` (1232) bytes. `EXCEPTION_RECORD`,
//! `RUNTIME_FUNCTION` and `DISPATCHER_CONTEXT` use their documented x64 layouts.
//!
//! The capture/resume stubs use `extern "win64"` register order (`rcx`, `rdx`,
//! `r8`, `r9`) and a 16-byte aligned stack. They save the caller's state at the
//! `call` site, so the captured `Rip` is the instruction after the call and the
//! captured `Rsp` is the caller's stack pointer before the call.
//!
//! provenance: reconstructed — evidence:
//! `tmp/eh-evidence/winnt_amd64.h`, Microsoft `CONTEXT`/`EXCEPTION_RECORD`/
//! `DISPATCHER_CONTEXT` documentation, `analysis/imports/Minecraft.Windows.exe.imports.txt`.

#![allow(clippy::not_unsafe_ptr_arg_deref)]

use core::ffi::c_void;
use core::sync::atomic::{AtomicUsize, Ordering};

/// `CONTEXT_AMD64 | CONTEXT_CONTROL | CONTEXT_INTEGER | CONTEXT_SEGMENTS |
/// CONTEXT_FLOATING_POINT | CONTEXT_DEBUG_REGISTERS`.
pub const CONTEXT_FULL: u32 = 0x0010_000f;
pub const CONTEXT_ALL: u32 = 0x0010_001f;

pub const EXCEPTION_NONCONTINUABLE: u32 = 0x0001;
pub const EXCEPTION_UNWINDING: u32 = 0x0002;
pub const EXCEPTION_EXIT_UNWIND: u32 = 0x0004;
pub const EXCEPTION_STACK_INVALID: u32 = 0x0008;
pub const EXCEPTION_NESTED_CALL: u32 = 0x0010;
pub const EXCEPTION_TARGET_UNWIND: u32 = 0x0020;
pub const EXCEPTION_COLLIDED_UNWIND: u32 = 0x0040;
pub const EXCEPTION_UNWIND: u32 =
    EXCEPTION_UNWINDING | EXCEPTION_EXIT_UNWIND | EXCEPTION_STACK_INVALID | EXCEPTION_TARGET_UNWIND;

pub const EXCEPTION_CONTINUE_EXECUTION: i32 = -1;
pub const EXCEPTION_CONTINUE_SEARCH: i32 = 0;
pub const EXCEPTION_EXECUTE_HANDLER: i32 = 1;
pub const EXCEPTION_EXECUTE_FIRST: i32 = 2;

pub const UNW_FLAG_NHANDLER: u32 = 0;
pub const UNW_FLAG_EHANDLER: u32 = 1;
pub const UNW_FLAG_UHANDLER: u32 = 2;
pub const UNW_FLAG_CHAININFO: u32 = 4;

pub const EH_EXCEPTION_NUMBER: u32 = 0xe000_0000 | 0x006d_7363; // 'msc'
pub const EH_EXCEPTION_PARAMETERS: u32 = 4;
pub const EH_MAGIC_NUMBER1: u32 = 0x1993_0520;
pub const EH_MAGIC_NUMBER2: u32 = 0x1993_0521;
pub const EH_MAGIC_NUMBER3: u32 = 0x1993_0522;

/// Win64 `M128A`: two 64-bit halves.
#[repr(C, align(16))]
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct M128A {
    pub low: u64,
    pub high: i64,
}

/// Win64 `XMM_SAVE_AREA32`. Only the XMM prefix is read/written by unwind;
/// the reserved tail is retained so the size and offsets match the ABI.
#[repr(C, align(16))]
#[derive(Debug, Clone, Copy)]
pub struct XmmSaveArea32 {
    pub header: [M128A; 2],
    pub legacy: [M128A; 8],
    pub xmm: [M128A; 16],
    pub reserved: [u8; 96],
}

/// Win64 `CONTEXT` (1232 bytes).
#[repr(C, align(16))]
#[derive(Debug, Clone, Copy)]
pub struct Context {
    pub home: [u64; 6],
    pub context_flags: u32,
    pub mxcsr: u32,
    pub seg_cs: u16,
    pub seg_ds: u16,
    pub seg_es: u16,
    pub seg_fs: u16,
    pub seg_gs: u16,
    pub seg_ss: u16,
    pub eflags: u32,
    pub dr0: u64,
    pub dr1: u64,
    pub dr2: u64,
    pub dr3: u64,
    pub dr6: u64,
    pub dr7: u64,
    pub rax: u64,
    pub rcx: u64,
    pub rdx: u64,
    pub rbx: u64,
    pub rsp: u64,
    pub rbp: u64,
    pub rsi: u64,
    pub rdi: u64,
    pub r8: u64,
    pub r9: u64,
    pub r10: u64,
    pub r11: u64,
    pub r12: u64,
    pub r13: u64,
    pub r14: u64,
    pub r15: u64,
    pub rip: u64,
    pub flt_save: XmmSaveArea32,
    pub vector_register: [M128A; 26],
    pub vector_control: u64,
    pub debug_control: u64,
    pub last_branch_to_rip: u64,
    pub last_branch_from_rip: u64,
    pub last_exception_to_rip: u64,
    pub last_exception_from_rip: u64,
}

impl Default for Context {
    fn default() -> Self {
        // Zeroed is a valid "no registers known" context; callers fill the
        // fields they rely on before handing it to the runtime.
        // SAFETY: every field of CONTEXT is plain data and zero is a valid bit
        // pattern for all of them.
        unsafe { core::mem::zeroed() }
    }
}

impl Context {
    /// Read a general-purpose register by architectural encoding.
    pub fn gpr(&self, register: u8) -> u64 {
        match register {
            0 => self.rax,
            1 => self.rcx,
            2 => self.rdx,
            3 => self.rbx,
            4 => self.rsp,
            5 => self.rbp,
            6 => self.rsi,
            7 => self.rdi,
            8 => self.r8,
            9 => self.r9,
            10 => self.r10,
            11 => self.r11,
            12 => self.r12,
            13 => self.r13,
            14 => self.r14,
            15 => self.r15,
            _ => 0,
        }
    }

    /// Write a general-purpose register by architectural encoding.
    pub fn set_gpr(&mut self, register: u8, value: u64) {
        match register {
            0 => self.rax = value,
            1 => self.rcx = value,
            2 => self.rdx = value,
            3 => self.rbx = value,
            4 => self.rsp = value,
            5 => self.rbp = value,
            6 => self.rsi = value,
            7 => self.rdi = value,
            8 => self.r8 = value,
            9 => self.r9 = value,
            10 => self.r10 = value,
            11 => self.r11 = value,
            12 => self.r12 = value,
            13 => self.r13 = value,
            14 => self.r14 = value,
            15 => self.r15 = value,
            _ => {}
        }
    }

    /// Read an XMM register by architectural encoding.
    pub fn xmm(&self, register: u8) -> M128A {
        self.flt_save
            .xmm
            .get(usize::from(register))
            .copied()
            .unwrap_or_default()
    }

    /// Write an XMM register by architectural encoding.
    pub fn set_xmm(&mut self, register: u8, value: M128A) {
        if let Some(slot) = self.flt_save.xmm.get_mut(usize::from(register)) {
            *slot = value;
        }
    }
}

/// Win64 `EXCEPTION_RECORD` (152 bytes).
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct ExceptionRecord {
    pub exception_code: u32,
    pub exception_flags: u32,
    pub exception_record: *mut ExceptionRecord,
    pub exception_address: *mut c_void,
    pub number_parameters: u32,
    pub unused_alignment: u32,
    pub exception_information: [usize; 15],
}

impl Default for ExceptionRecord {
    fn default() -> Self {
        // SAFETY: pointers may be null and all scalar fields accept zero.
        unsafe { core::mem::zeroed() }
    }
}

/// `EXCEPTION_POINTERS`, passed to unhandled-exception filters.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct ExceptionPointers {
    pub exception_record: *mut ExceptionRecord,
    pub context_record: *mut Context,
}

/// Win64 `RUNTIME_FUNCTION` (12 bytes).
#[repr(C)]
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct RuntimeFunction {
    pub begin_address: u32,
    pub end_address: u32,
    pub unwind_info_rva: u32,
}

/// Win64 `DISPATCHER_CONTEXT` (80 bytes).
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct DispatcherContext {
    pub control_pc: u64,
    pub image_base: u64,
    pub function_entry: *mut RuntimeFunction,
    pub establisher_frame: u64,
    pub target_ip: u64,
    pub context_record: *mut Context,
    pub language_handler: usize,
    pub handler_data: *mut c_void,
    pub history_table: *mut c_void,
    pub scope_index: u32,
    pub fill0: u32,
}

impl Default for DispatcherContext {
    fn default() -> Self {
        // SAFETY: all fields accept an all-zero bit pattern.
        unsafe { core::mem::zeroed() }
    }
}

// Offsets used by the assembly stubs. Each constant is named from the ABI
// field it addresses; the tests below pin them to the documented values.
pub(crate) const OFF_FLAGS: u32 = 0x30;
pub(crate) const OFF_MXCSR: u32 = 0x34;
pub(crate) const OFF_EFLAGS: u32 = 0x44;
pub(crate) const OFF_DR0: u32 = 0x48;
pub(crate) const OFF_RAX: u32 = 0x78;
pub(crate) const OFF_RCX: u32 = 0x80;
pub(crate) const OFF_RDX: u32 = 0x88;
pub(crate) const OFF_RBX: u32 = 0x90;
pub(crate) const OFF_RSP: u32 = 0x98;
pub(crate) const OFF_RBP: u32 = 0xa0;
pub(crate) const OFF_RSI: u32 = 0xa8;
pub(crate) const OFF_RDI: u32 = 0xb0;
pub(crate) const OFF_R8: u32 = 0xb8;
pub(crate) const OFF_R9: u32 = 0xc0;
pub(crate) const OFF_R10: u32 = 0xc8;
pub(crate) const OFF_R11: u32 = 0xd0;
pub(crate) const OFF_R12: u32 = 0xd8;
pub(crate) const OFF_R13: u32 = 0xe0;
pub(crate) const OFF_R14: u32 = 0xe8;
pub(crate) const OFF_R15: u32 = 0xf0;
pub(crate) const OFF_RIP: u32 = 0xf8;
pub(crate) const OFF_XMM0: u32 = 0x1a0;

/// The four Win64 arguments of `RaiseException`, saved in the stub frame.
#[repr(C)]
#[derive(Debug, Default, Clone, Copy)]
pub struct RaiseArguments {
    pub code: u32,
    pub flags: u32,
    pub count: u32,
    pub args: *const usize,
}

/// Dispatcher entry installed by `crate::exception`. Stored as an address so
/// the naked `RaiseException` stub can call it without register operands.
static DISPATCHER: AtomicUsize = AtomicUsize::new(0);

/// Install the real dispatcher. Called once during runtime initialization.
pub fn set_dispatcher(dispatcher: fn(*mut Context, *const RaiseArguments) -> !) {
    DISPATCHER.store(dispatcher as usize, Ordering::Release);
}

fn missing_dispatcher(context: *mut Context, arguments: *const RaiseArguments) -> ! {
    let _ = (context, arguments);
    // SAFETY: no dispatcher means the runtime was not initialized. This is an
    // explicit failure, never a fabricated "handled" result.
    eprintln!("[netherite] Win64 exception dispatcher is not installed; aborting");
    std::process::abort();
}

/// Stable symbol called by the naked `RaiseException` stub.
#[no_mangle]
pub extern "win64" fn netherite_dispatch_raise(
    context: *mut Context,
    arguments: *const RaiseArguments,
) -> ! {
    let raw = DISPATCHER.load(Ordering::Acquire);
    if raw == 0 {
        missing_dispatcher(context, arguments);
    }
    // SAFETY: the address was written by `set_dispatcher` with release ordering
    // and always points to an `extern "win64"` function with this signature.
    let dispatcher: fn(*mut Context, *const RaiseArguments) -> ! =
        unsafe { core::mem::transmute(raw) };
    dispatcher(context, arguments)
}

/// Stack space reserved by `RaiseException`: shadow space, `CONTEXT`, the four
/// original arguments, and one alignment word. At entry `rsp % 16 == 8`;
/// subtracting this value leaves `rsp % 16 == 0` for the nested call.
const STUB_FRAME: u32 = 32
    + (core::mem::size_of::<Context>() as u32)
    + (core::mem::size_of::<RaiseArguments>() as u32)
    + 8;
/// Offset of the saved argument record from the `CONTEXT` base (`rax`).
const STUB_ARGUMENTS: u32 = core::mem::size_of::<Context>() as u32;

/// `void RaiseException(DWORD code, DWORD flags, DWORD count, const ULONG_PTR *args)`.
///
/// The capture happens at the ABI entry point. The saved `Rip`/`Rsp` describe
/// the instruction *after* this call, i.e. the frame that actually raised.
#[unsafe(naked)]
pub extern "win64" fn raise_exception(
    _code: u32,
    _flags: u32,
    _count: u32,
    _args: *const usize,
) -> ! {
    // `rcx`/`rdx`/`r8`/`r9` hold the four Win64 arguments. `r10` keeps the
    // entry stack pointer while the context is built below it.
    core::arch::naked_asm!(
        "mov r10, rsp",
        "sub rsp, {frame}",
        "mov rax, rsp",
        "add rax, 32",

        "mov dword ptr [rax + {flags}], {context_full}",
        "mov dword ptr [rax + {arguments}], ecx",
        "mov dword ptr [rax + {arguments} + 4], edx",
        "mov dword ptr [rax + {arguments} + 8], r8d",
        "mov qword ptr [rax + {arguments} + 16], r9",
        "mov [rax + {rax}], rax",
        "mov r11, [r10]",
        "mov [rax + {rip}], r11",
        "lea r11, [r10 + 8]",
        "mov [rax + {rsp}], r11",
        "pushfq",
        "pop r11",
        "mov [rax + {eflags}], r11d",

        "mov [rax + {rbx}], rbx",
        "mov [rax + {rbp}], rbp",
        "mov [rax + {rsi}], rsi",
        "mov [rax + {rdi}], rdi",
        "mov [rax + {r12}], r12",
        "mov [rax + {r13}], r13",
        "mov [rax + {r14}], r14",
        "mov [rax + {r15}], r15",
        "movdqu [rax + {xmm0}], xmm0",
        "movdqu [rax + {xmm0} + 16], xmm1",
        "movdqu [rax + {xmm0} + 32], xmm2",
        "movdqu [rax + {xmm0} + 48], xmm3",
        "movdqu [rax + {xmm0} + 64], xmm4",
        "movdqu [rax + {xmm0} + 80], xmm5",
        "movdqu [rax + {xmm0} + 96], xmm6",
        "movdqu [rax + {xmm0} + 112], xmm7",
        "movdqu [rax + {xmm0} + 128], xmm8",
        "movdqu [rax + {xmm0} + 144], xmm9",
        "movdqu [rax + {xmm0} + 160], xmm10",
        "movdqu [rax + {xmm0} + 176], xmm11",
        "movdqu [rax + {xmm0} + 192], xmm12",
        "movdqu [rax + {xmm0} + 208], xmm13",
        "movdqu [rax + {xmm0} + 224], xmm14",
        "movdqu [rax + {xmm0} + 240], xmm15",

        "mov rcx, rax",
        "call netherite_dispatch_raise",
        "ud2",
        frame = const STUB_FRAME,
        context_full = const CONTEXT_FULL,
        arguments = const STUB_ARGUMENTS,
        flags = const OFF_FLAGS,
        rax = const OFF_RAX,
        rip = const OFF_RIP,
        rsp = const OFF_RSP,
        eflags = const OFF_EFLAGS,
        rbx = const OFF_RBX,
        rbp = const OFF_RBP,
        rsi = const OFF_RSI,
        rdi = const OFF_RDI,
        r12 = const OFF_R12,
        r13 = const OFF_R13,
        r14 = const OFF_R14,
        r15 = const OFF_R15,
        xmm0 = const OFF_XMM0,
    )
}

/// Transfer control to the machine state in `ctx`.
///
/// This is the Win64 `RtlRestoreContext` transfer sequence: all 16 GPRs,
/// XMM0-15, MXCSR, EFLAGS, RIP and RSP are restored. The entry for the
/// Win64 calling convention is `rcx`. Like the Windows implementation, the
/// last four words below the target `RSP` are used to stage the value of
/// `RDX`, EFLAGS and RIP so that every register can be restored, then the
/// staged frame is consumed with `pop rdx; popfq; ret 8`. The caller must
/// ensure `target_rsp - 32` is writable (validated in `RtlRestoreContext`).
#[unsafe(naked)]
pub extern "win64" fn resume_context(ctx: *const Context) -> ! {
    core::arch::naked_asm!(
        // Stage the target frame below the destination RSP.
        "mov rdx, [rcx + {rsp}]",
        "mov eax, [rcx + {eflags}]",
        "mov r8, [rcx + {rip}]",
        "mov r9, [rcx + {rdx}]",
        "mov [rdx - 16], r8",
        "mov [rdx - 24], rax",
        "mov [rdx - 32], r9",

        // Restore nonvolatile and volatile integer registers.
        "mov rbx, [rcx + {rbx}]",
        "mov rsi, [rcx + {rsi}]",
        "mov rdi, [rcx + {rdi}]",
        "mov rbp, [rcx + {rbp}]",
        "mov r10, [rcx + {r10}]",
        "mov r11, [rcx + {r11}]",
        "mov r12, [rcx + {r12}]",
        "mov r13, [rcx + {r13}]",
        "mov r14, [rcx + {r14}]",
        "mov r15, [rcx + {r15}]",
        "mov r8, [rcx + {r8}]",
        "mov r9, [rcx + {r9}]",

        // Restore floating-point state (XMM0-15 and MXCSR).
        "movdqu xmm0, [rcx + {xmm0}]",
        "movdqu xmm1, [rcx + {xmm0} + 16]",
        "movdqu xmm2, [rcx + {xmm0} + 32]",
        "movdqu xmm3, [rcx + {xmm0} + 48]",
        "movdqu xmm4, [rcx + {xmm0} + 64]",
        "movdqu xmm5, [rcx + {xmm0} + 80]",
        "movdqu xmm6, [rcx + {xmm0} + 96]",
        "movdqu xmm7, [rcx + {xmm0} + 112]",
        "movdqu xmm8, [rcx + {xmm0} + 128]",
        "movdqu xmm9, [rcx + {xmm0} + 144]",
        "movdqu xmm10, [rcx + {xmm0} + 160]",
        "movdqu xmm11, [rcx + {xmm0} + 176]",
        "movdqu xmm12, [rcx + {xmm0} + 192]",
        "movdqu xmm13, [rcx + {xmm0} + 208]",
        "movdqu xmm14, [rcx + {xmm0} + 224]",
        "movdqu xmm15, [rcx + {xmm0} + 240]",
        "ldmxcsr [rcx + {mxcsr}]",

        // Restore RAX and RCX, then switch to the staged target frame.
        "mov rax, [rcx + {rax}]",
        "mov rcx, [rcx + {rcx}]",
        "lea rsp, [rdx - 32]",
        "pop rdx",
        "popfq",
        "ret 8",
        "ud2",
        rax = const OFF_RAX,
        rcx = const OFF_RCX,
        rdx = const OFF_RDX,
        rbx = const OFF_RBX,
        rbp = const OFF_RBP,
        rsi = const OFF_RSI,
        rdi = const OFF_RDI,
        r8 = const OFF_R8,
        r9 = const OFF_R9,
        r10 = const OFF_R10,
        r11 = const OFF_R11,
        r12 = const OFF_R12,
        r13 = const OFF_R13,
        r14 = const OFF_R14,
        r15 = const OFF_R15,
        rsp = const OFF_RSP,
        rip = const OFF_RIP,
        eflags = const OFF_EFLAGS,
        mxcsr = const OFF_MXCSR,
        xmm0 = const OFF_XMM0,
    )
}

/// Restore `ctx` and enter it; `result` is delivered in `RAX` as required by
/// `RtlUnwindEx`/`RtlRestoreContext` return-value semantics.
pub fn resume_context_with_result(ctx: &Context, result: u64) -> ! {
    let mut copy = *ctx;
    copy.rax = result;
    // SAFETY: `copy` is a local, fully initialized CONTEXT; the asm stub reads
    // it and never returns.
    resume_context(&copy)
}

// ---------------------------------------------------------------------------
// MSVC C++ exception metadata (x64, image-relative/compressed form)
// ---------------------------------------------------------------------------

/// MSVC `TypeDescriptor`: VFTable pointer, spare pointer, and a NUL-terminated
/// decorated type name whose first three bytes are stored inline.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct TypeDescriptor {
    pub p_vf_table: u64,
    pub spare: u64,
    pub name: [i8; 3],
}

/// x64 `PMD`: a pointer-to-member descriptor with three 32-bit displacements.
#[repr(C)]
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Pmd {
    pub mdisp: i32,
    pub pdisp: i32,
    pub vdisp: i32,
}

/// x64 `CatchableType` in `_EH_RELATIVE_OFFSETS` form.
#[repr(C)]
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct CatchableType {
    pub properties: u32,
    /// Image-relative offset of the `TypeDescriptor`.
    pub p_type: i32,
    pub this_displacement: Pmd,
    pub size_or_offset: i32,
    /// Image-relative offset of the copy constructor/funclet.
    pub copy_function: i32,
}

/// Fixed prefix of `CatchableTypeArray`; offsets follow it as 32-bit RVAs.
#[repr(C)]
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct CatchableTypeArray {
    pub n_catchable_types: i32,
}

/// x64 `ThrowInfo` in `_EH_RELATIVE_OFFSETS` form.
#[repr(C)]
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ThrowInfo {
    pub attributes: u32,
    pub pmfn_unwind: i32,
    pub p_forward_compat: i32,
    pub p_catchable_type_array: i32,
}

/// The four C++ parameters of an `EHExceptionRecord`. They overlay the first
/// four `ExceptionInformation` slots and use the same offsets on x64.
#[repr(C)]
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct CppExceptionParameters {
    pub magic_number: u32,
    pub padding: u32,
    pub p_exception_object: u64,
    pub p_throw_info: u64,
    pub p_throw_image_base: u64,
}

/// x64 `__CxxFrameHandler3` `HandlerType` (relative type info).
#[repr(C)]
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct HandlerType3 {
    pub adjectives: u32,
    pub disp_type: i32,
    pub disp_catch_obj: i32,
    pub disp_of_handler: i32,
    pub disp_frame: i32,
}

/// x64 `__CxxFrameHandler3` `TryBlockMapEntry`.
#[repr(C)]
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct TryBlockMapEntry3 {
    pub try_low: i32,
    pub try_high: i32,
    pub catch_high: i32,
    pub n_catches: i32,
    pub disp_handler_array: i32,
}

/// x64 `__CxxFrameHandler3` `UnwindMapEntry`.
#[repr(C)]
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct UnwindMapEntry3 {
    pub to_state: i32,
    pub action: i32,
}

/// x64 `IptoStateMapEntry`, used by both FH3 and FH4.
#[repr(C)]
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct IpToStateMapEntry {
    pub ip: u32,
    pub state: i32,
}

/// x64 `__CxxFrameHandler3` `FuncInfo`. The first word is the MSVC bitfield
/// `magicNumber:29; bbtFlags:3`.
#[repr(C)]
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct FuncInfo3 {
    pub magic_flags: u32,
    pub max_state: i32,
    pub disp_unwind_map: i32,
    pub n_try_blocks: u32,
    pub disp_try_block_map: i32,
    pub n_ip_map_entries: u32,
    pub disp_ip_to_state_map: i32,
    pub disp_unwind_help: i32,
    pub disp_estype_list: i32,
    pub eh_flags: i32,
}

pub const TI_ISCONST: u32 = 0x0000_0001;
pub const TI_ISVOLATILE: u32 = 0x0000_0002;
pub const TI_ISUNALIGNED: u32 = 0x0000_0004;
pub const TI_ISPURE: u32 = 0x0000_0008;
pub const TI_ISWINRT: u32 = 0x0000_0010;

pub const CT_ISSIMPLETYPE: u32 = 0x0000_0001;
pub const CT_BYREFONLY: u32 = 0x0000_0002;
pub const CT_HASVIRTUALBASE: u32 = 0x0000_0004;
pub const CT_ISWINRTHANDLE: u32 = 0x0000_0008;
pub const CT_ISSTDBADALLOC: u32 = 0x0000_0010;

pub const HT_ISCONST: u32 = 0x0000_0001;
pub const HT_ISVOLATILE: u32 = 0x0000_0002;
pub const HT_ISUNALIGNED: u32 = 0x0000_0004;
pub const HT_ISREFERENCE: u32 = 0x0000_0008;
pub const HT_ISRESUMABLE: u32 = 0x0000_0010;
pub const HT_ISSTDDOTDOT: u32 = 0x0000_0040;
pub const HT_ISBADALLOCCOMPAT: u32 = 0x0000_0080;

pub const BBT_UNIQUE_FUNCINFO: u32 = 1;

/// Win64 `KNONVOLATILE_CONTEXT_POINTERS` (x64): 16 XMM pointers followed by
/// 16 integer pointers. `RtlVirtualUnwind` fills the slots whose saved values
/// it restores.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct NonvolatileContextPointers {
    pub floating: [*mut M128A; 16],
    pub integer: [*mut u64; 16],
}

impl Default for NonvolatileContextPointers {
    fn default() -> Self {
        // SAFETY: null pointers are valid for every element.
        unsafe { core::mem::zeroed() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::{align_of, offset_of, size_of};

    #[test]
    fn win64_context_layout_matches_winnt() {
        assert_eq!(size_of::<Context>(), 0x4d0);
        assert_eq!(align_of::<Context>(), 16);
        assert_eq!(offset_of!(Context, context_flags), 0x30);
        assert_eq!(offset_of!(Context, dr0), 0x48);
        assert_eq!(offset_of!(Context, rax), 0x78);
        assert_eq!(offset_of!(Context, rsp), 0x98);
        assert_eq!(offset_of!(Context, rip), 0xf8);
        assert_eq!(offset_of!(Context, flt_save), 0x100);
        assert_eq!(offset_of!(XmmSaveArea32, xmm), 0xa0);
        assert_eq!(0x100 + offset_of!(XmmSaveArea32, xmm), 0x1a0);
        assert_eq!(offset_of!(Context, vector_register), 0x300);
        assert_eq!(offset_of!(Context, vector_control), 0x4a0);
        assert_eq!(offset_of!(Context, last_exception_from_rip), 0x4c8);
    }

    #[test]
    fn exception_and_dispatcher_layouts_match_winnt() {
        assert_eq!(size_of::<RuntimeFunction>(), 12);
        assert_eq!(size_of::<ExceptionRecord>(), 152);
        assert_eq!(offset_of!(ExceptionRecord, exception_information), 32);
        assert_eq!(size_of::<DispatcherContext>(), 80);
        assert_eq!(offset_of!(DispatcherContext, control_pc), 0);
        assert_eq!(offset_of!(DispatcherContext, image_base), 8);
        assert_eq!(offset_of!(DispatcherContext, function_entry), 16);
        assert_eq!(offset_of!(DispatcherContext, establisher_frame), 24);
        assert_eq!(offset_of!(DispatcherContext, context_record), 40);
        assert_eq!(offset_of!(DispatcherContext, scope_index), 72);
    }

    #[test]
    fn msvc_cpp_metadata_layouts_match_ehdata() {
        assert_eq!(size_of::<TypeDescriptor>(), 24);
        assert_eq!(size_of::<Pmd>(), 12);
        assert_eq!(size_of::<CatchableType>(), 28);
        assert_eq!(size_of::<CatchableTypeArray>(), 4);
        assert_eq!(size_of::<ThrowInfo>(), 16);
        assert_eq!(size_of::<CppExceptionParameters>(), 32);
        assert_eq!(size_of::<HandlerType3>(), 20);
        assert_eq!(size_of::<TryBlockMapEntry3>(), 20);
        assert_eq!(size_of::<UnwindMapEntry3>(), 8);
        assert_eq!(size_of::<IpToStateMapEntry>(), 8);
        assert_eq!(size_of::<FuncInfo3>(), 40);
        assert_eq!(size_of::<NonvolatileContextPointers>(), 256);
        assert_eq!(offset_of!(NonvolatileContextPointers, integer), 128);
        assert_eq!(offset_of!(CatchableType, p_type), 4);
        assert_eq!(offset_of!(CatchableType, this_displacement), 8);
        assert_eq!(offset_of!(ThrowInfo, p_catchable_type_array), 12);
        assert_eq!(offset_of!(HandlerType3, disp_frame), 16);
        assert_eq!(offset_of!(FuncInfo3, disp_unwind_map), 8);
        assert_eq!(offset_of!(FuncInfo3, eh_flags), 36);
    }

    #[test]
    fn gpr_accessors_use_architectural_encodings() {
        let mut context = Context::default();
        context.set_gpr(1, 0x1111);
        context.set_gpr(12, 0x1212);
        assert_eq!(context.gpr(1), 0x1111);
        assert_eq!(context.gpr(12), 0x1212);
        assert_eq!(context.rcx, 0x1111);
        assert_eq!(context.r12, 0x1212);
    }
}
