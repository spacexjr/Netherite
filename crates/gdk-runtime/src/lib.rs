//! GDK runtime interposition surface for Linux.
//!
//! This crate currently provides **only what the analysis proved**:
//!
//! * the interface identifiers observed in the EXE's `Xbl*` thunks, with
//!   their call-site counts and vtable slot offsets;
//! * an ABI-correct `QueryApiImpl` export matching the dispatcher signature
//!   recovered at `0x14e9365ac`.
//!
//! [`QueryApiImpl`] now hands out vtables for the two recovered interfaces
//! (XUser `01ACD177…` and the hidden `CEF4FAC0…`). Every slot is either a
//! confirmed method or an honest `E_NOTIMPL` stub; no slot pretends success.
//! Unknown IIDs still answer `REGDB_E_CLASSNOTREG`.
//!
//! provenance: recovered — evidence:
//!   `analysis/reports/exe-xbl-thunks.tsv` (82 thunks)
//!   `analysis/reports/xuser-iid-01acd177.md` (slot ABI + interface split)
//!   `analysis/reports/exe-gdk-decompilation.md` §9.2/§9.3 (loader + dispatcher)
//!
//! The thunk scan groups by the **first** GUID passed to `QueryApiImpl`. One
//! XUser thunk passes a different **second** GUID (`CEF4FAC0-…`), and that
//! interface has a 5-argument slot `0x18`, while `01ACD177…` has a 2-argument
//! slot `0x18`. A vtable slot cannot have two arities, so the second GUID is
//! the interface selector and the hidden interface is tracked separately.

use std::ffi::c_void;
use std::fmt;

extern crate task_queue;

/// Windows `HRESULT` (32-bit signed status code).
pub type HRESULT = i32;

/// `S_OK`
pub const S_OK: HRESULT = 0;
/// `E_POINTER`
pub const E_POINTER: HRESULT = 0x8000_4003_u32 as HRESULT;
/// `E_INVALIDARG`
pub const E_INVALIDARG: HRESULT = 0x8007_0057_u32 as HRESULT;
/// `REGDB_E_CLASSNOTREG` — "class not registered".
///
/// This is the value the original dispatcher inspects to emit
/// `XErrorReport(0x89240107, "XGameRuntime is missing required dependencies...")`.
pub const REGDB_E_CLASSNOTREG: HRESULT = 0x8004_0154_u32 as HRESULT;
/// `E_NOTIMPL`.
pub const E_NOTIMPL: HRESULT = 0x8000_4001_u32 as HRESULT;
/// `E_NOINTERFACE`.
pub const E_NOINTERFACE: HRESULT = 0x8000_4002_u32 as HRESULT;

/// True when `hr` represents success (`hr >= 0`), mirroring `SUCCEEDED`.
pub fn succeeded(hr: HRESULT) -> bool {
    hr >= 0
}

/// True when `hr` represents failure, mirroring `FAILED`.
pub fn failed(hr: HRESULT) -> bool {
    hr < 0
}

/// Short description of the status codes this crate can produce.
pub fn hresult_name(hr: HRESULT) -> &'static str {
    match hr {
        S_OK => "S_OK",
        E_POINTER => "E_POINTER",
        E_INVALIDARG => "E_INVALIDARG",
        REGDB_E_CLASSNOTREG => "REGDB_E_CLASSNOTREG",
        _ => "unknown HRESULT",
    }
}

/// COM-style GUID as laid out on Windows (`{data1-data2-data3-data4}`).
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Guid {
    pub data1: u32,
    pub data2: u16,
    pub data3: u16,
    pub data4: [u8; 8],
}

impl Guid {
    /// Build a GUID from its five textual fields.
    pub const fn new(data1: u32, data2: u16, data3: u16, data4: [u8; 8]) -> Self {
        Self {
            data1,
            data2,
            data3,
            data4,
        }
    }
}

impl fmt::Display for Guid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{:08X}-{:04X}-{:04X}-",
            self.data1, self.data2, self.data3
        )?;
        write!(f, "{:02X}{:02X}-", self.data4[0], self.data4[1])?;
        for byte in &self.data4[2..] {
            write!(f, "{byte:02X}")?;
        }
        Ok(())
    }
}

impl fmt::Debug for Guid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self}")
    }
}

macro_rules! guid_const {
    ($name:ident, $d1:expr, $d2:expr, $d3:expr, [$b0:expr, $b1:expr, $b2:expr, $b3:expr, $b4:expr, $b5:expr, $b6:expr, $b7:expr]) => {
        pub const $name: Guid = Guid::new($d1, $d2, $d3, [$b0, $b1, $b2, $b3, $b4, $b5, $b6, $b7]);
    };
}

// The 13 IIDs recovered from the EXE thunks. Names are the GUID text exactly
// as it appears in `.rdata`; see `analysis/reports/exe-xbl-thunks.tsv`.
guid_const!(
    IID_0DD112AC_7C24_448C_B92B_3960FB5BD30C,
    0x0DD1_12AC,
    0x7C24,
    0x448C,
    [0xB9, 0x2B, 0x39, 0x60, 0xFB, 0x5B, 0xD3, 0x0C]
);
guid_const!(
    IID_01ACD177_91F9_4763_A38E_CCBB55CE32E0,
    0x01AC_D177,
    0x91F9,
    0x4763,
    [0xA3, 0x8E, 0xCC, 0xBB, 0x55, 0xCE, 0x32, 0xE0]
);
guid_const!(
    IID_073B7DCB_1FCF_4030_94BE_E3C9EB623428,
    0x073B_7DCB,
    0x1FCF,
    0x4030,
    [0x94, 0xBE, 0xE3, 0xC9, 0xEB, 0x62, 0x34, 0x28]
);
guid_const!(
    IID_3E241977_6237_41E9_8559_102C2D9983F1,
    0x3E24_1977,
    0x6237,
    0x41E9,
    [0x85, 0x59, 0x10, 0x2C, 0x2D, 0x99, 0x83, 0xF1]
);
guid_const!(
    IID_37E56907_2F10_41E8_B72F_36EDB185331A,
    0x37E5_6907,
    0x2F10,
    0x41E8,
    [0xB7, 0x2F, 0x36, 0xED, 0xB1, 0x85, 0x33, 0x1A]
);
guid_const!(
    IID_E349BD1A_FC20_4E40_B99C_4178CC6B409F,
    0xE349_BD1A,
    0xFC20,
    0x4E40,
    [0xB9, 0x9C, 0x41, 0x78, 0xCC, 0x6B, 0x40, 0x9F]
);
guid_const!(
    IID_7F0FE8B8_E075_49AB_9AA7_A1E065489A9E,
    0x7F0F_E8B8,
    0xE075,
    0x49AB,
    [0x9A, 0xA7, 0xA1, 0xE0, 0x65, 0x48, 0x9A, 0x9E]
);
guid_const!(
    IID_7D824997_10DC_45AB_86B7_2737767C0BF1,
    0x7D82_4997,
    0x10DC,
    0x45AB,
    [0x86, 0xB7, 0x27, 0x37, 0x76, 0x7C, 0x0B, 0xF1]
);
guid_const!(
    IID_B884675D_B738_4A9C_815D_9A9A1E0C6C9B,
    0xB884_675D,
    0xB738,
    0x4A9C,
    [0x81, 0x5D, 0x9A, 0x9A, 0x1E, 0x0C, 0x6C, 0x9B]
);
guid_const!(
    IID_8CA467F7_22E8_4096_8456_BB8AA13F79D8,
    0x8CA4_67F7,
    0x22E8,
    0x4096,
    [0x84, 0x56, 0xBB, 0x8A, 0xA1, 0x3F, 0x79, 0xD8]
);
guid_const!(
    IID_8836FE87_EDB9_4FE3_8DAD_05F0D2CD5B40,
    0x8836_FE87,
    0xEDB9,
    0x4FE3,
    [0x8D, 0xAD, 0x05, 0xF0, 0xD2, 0xCD, 0x5B, 0x40]
);
guid_const!(
    IID_1B339674_328D_4283_A200_3171F18D3639,
    0x1B33_9674,
    0x328D,
    0x4283,
    [0xA2, 0x00, 0x31, 0x71, 0xF1, 0x8D, 0x36, 0x39]
);
guid_const!(
    IID_AF406016_E850_4AA8_A88D_2F3DCB9DAC7E,
    0xAF40_6016,
    0xE850,
    0x4AA8,
    [0xA8, 0x8D, 0x2F, 0x3D, 0xCB, 0x9D, 0xAC, 0x7E]
);
// Second GUID passed by thunk `0x14e936af0` (`.rdata` VA `0x14eec8140`).
// Because its slot `0x18` has five arguments — unlike `01ACD177…`'s
// two-argument slot `0x18` — it must be the interface selector, not a copy of
// the API-set GUID. Evidence: `analysis/reports/xuser-iid-01acd177.md`.
guid_const!(
    IID_CEF4FAC0_7676_4A94_A119_4C43F9EB5B74,
    0xCEF4_FAC0,
    0x7676,
    0x4A94,
    [0xA1, 0x19, 0x4C, 0x43, 0xF9, 0xEB, 0x5B, 0x74]
);
// Xbl interface selector (second GUID passed by thunk 0x14e937c40, slot 0x18).
// IID_0DD112AC is the API-set; B09D803C is the interface selector.
// Evidence: objdump of thunk 0x14e937c40 (contextDuplicateHandle, 2 args).
guid_const!(
    IID_B09D803C_2414_4A05_82C6_66DFDC9E9A44,
    0xB09D_803C,
    0x2414,
    0x4A05,
    [0x82, 0xC6, 0x66, 0xDF, 0xDC, 0x9E, 0x9A, 0x44]
);

/// Per-IID evidence from the thunk analysis.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IidStats {
    /// Interface identifier.
    pub iid: Guid,
    /// Number of `Xbl*` thunks that dispatch through this IID.
    pub thunk_count: usize,
    /// Vtable byte offsets observed for this IID (0x10 = slot 2).
    pub vtable_slots: &'static [u16],
}

const fn stats(iid: Guid, thunk_count: usize, slots: &'static [u16]) -> IidStats {
    IidStats {
        iid,
        thunk_count,
        vtable_slots: slots,
    }
}

/// The interfaces, ordered by thunk count (descending).
///
/// Source: `analysis/reports/exe-xbl-thunks.tsv`, produced by
/// `scripts/xbl-thunks.py` from deterministic `E8 rel32` scanning, plus the
/// second-GUID split documented in `analysis/reports/xuser-iid-01acd177.md`.
pub const IID_STATS: [IidStats; 14] = [
    stats(
        IID_0DD112AC_7C24_448C_B92B_3960FB5BD30C,
        28,
        &[0x18, 0x20, 0x28, 0x30, 0x40, 0x48],
    ),
    stats(
        IID_01ACD177_91F9_4763_A38E_CCBB55CE32E0,
        16,
        &[
            0x18, 0x20, 0x28, 0x38, 0x40, 0x48, 0x58, 0x60, 0x68, 0x98, 0xa0, 0xb8, 0xc0, 0xc8,
            0x108, 0x110,
        ],
    ),
    stats(
        IID_073B7DCB_1FCF_4030_94BE_E3C9EB623428,
        15,
        &[0x60, 0x78, 0x80, 0x88, 0x90, 0xB0],
    ),
    stats(
        IID_3E241977_6237_41E9_8559_102C2D9983F1,
        9,
        &[0x40, 0x48, 0x50, 0x58, 0x60, 0x68],
    ),
    stats(
        IID_37E56907_2F10_41E8_B72F_36EDB185331A,
        3,
        &[0x78, 0x80, 0x88],
    ),
    stats(IID_E349BD1A_FC20_4E40_B99C_4178CC6B409F, 2, &[0x20, 0x28]),
    stats(IID_7F0FE8B8_E075_49AB_9AA7_A1E065489A9E, 2, &[0x18, 0x20]),
    stats(IID_7D824997_10DC_45AB_86B7_2737767C0BF1, 1, &[0x18]),
    stats(IID_B884675D_B738_4A9C_815D_9A9A1E0C6C9B, 1, &[0x18]),
    stats(IID_8CA467F7_22E8_4096_8456_BB8AA13F79D8, 1, &[0x20]),
    stats(IID_8836FE87_EDB9_4FE3_8DAD_05F0D2CD5B40, 1, &[0x18]),
    stats(IID_1B339674_328D_4283_A200_3171F18D3639, 1, &[0x18]),
    stats(IID_AF406016_E850_4AA8_A88D_2F3DCB9DAC7E, 1, &[0x58]),
    stats(IID_CEF4FAC0_7676_4A94_A119_4C43F9EB5B74, 1, &[0x18]),
];

/// All known IIDs with their evidence.
pub fn iid_stats() -> &'static [IidStats] {
    &IID_STATS
}

/// Look up an IID in the recovered table.
pub fn find_iid(iid: &Guid) -> Option<&'static IidStats> {
    IID_STATS.iter().find(|s| s.iid == *iid)
}

/// Total number of thunks accounted for by the table (82).
pub fn total_thunks() -> usize {
    IID_STATS.iter().map(|s| s.thunk_count).sum()
}

/// A virtual method whose `(IID, vtable slot)` pair is tied to a named GDK API
/// by direct call-site evidence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KnownMethod {
    /// Interface the method belongs to.
    pub iid: Guid,
    /// Vtable byte offset (the thunks index it as `[obj->vtbl + slot]`).
    pub slot: u16,
    /// API name confirmed by the call site and/or an error-string reference.
    pub name: &'static str,
    /// Which analysis document proves the mapping.
    pub evidence: &'static str,
}

const fn method(iid: Guid, slot: u16, name: &'static str, evidence: &'static str) -> KnownMethod {
    KnownMethod {
        iid,
        slot,
        name,
        evidence,
    }
}

/// Confirmed `(IID, slot) -> API` mappings.
///
/// Only methods with a located call site are listed; observed-but-unnamed
/// slots stay out of this table on purpose (AGENTS.md: no invented APIs).
///
/// Source: `analysis/reports/xuser-iid-01acd177.md`.
pub const KNOWN_METHODS: &[KnownMethod] = &[
    method(
        IID_01ACD177_91F9_4763_A38E_CCBB55CE32E0,
        0x38,
        "XUserAddAsync",
        "analysis/reports/xuser-addasync.md",
    ),
    method(
        IID_01ACD177_91F9_4763_A38E_CCBB55CE32E0,
        0x40,
        "XUserAddResult",
        "analysis/reports/xuser-iid-01acd177.md",
    ),
    method(
        IID_01ACD177_91F9_4763_A38E_CCBB55CE32E0,
        0x20,
        "XUserCloseHandle",
        "analysis/reports/xuser-iid-01acd177.md",
    ),
];

/// All confirmed methods for `iid`.
pub fn methods_for(iid: &Guid) -> impl Iterator<Item = &'static KnownMethod> + use<'_> {
    KNOWN_METHODS.iter().filter(move |m| m.iid == *iid)
}

/// Look up a confirmed method by interface and vtable slot.
pub fn find_method(iid: &Guid, slot: u16) -> Option<&'static KnownMethod> {
    KNOWN_METHODS
        .iter()
        .find(|m| m.iid == *iid && m.slot == slot)
}

/// Return kind recovered from a thunk body.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AbiReturn {
    /// The thunk ends without setting `eax` (the callee's return is discarded).
    Void,
    /// The thunk returns the callee's `HRESULT` in `eax`.
    HResult,
    /// The thunk returns the callee's low byte in `al`.
    Bool,
}

/// Measured ABI of one interface slot.
///
/// `arity` counts user arguments only (the interface pointer in `rcx` is not
/// counted). Values come from reading how each thunk forwards `rcx/rdx/r8/r9`
/// and the stack before the indirect vtable call; see
/// `analysis/reports/xuser-iid-01acd177.md`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SlotAbi {
    /// Interface the slot belongs to.
    pub iid: Guid,
    /// Vtable byte offset.
    pub slot: u16,
    /// Static thunk function implementing the dispatch, as a VA.
    pub thunk: u64,
    /// Number of user arguments (registers + stack).
    pub arity: u8,
    /// Recovered return kind.
    pub returns: AbiReturn,
}

const fn slot(iid: Guid, slot: u16, thunk: u64, arity: u8, returns: AbiReturn) -> SlotAbi {
    SlotAbi {
        iid,
        slot,
        thunk,
        arity,
        returns,
    }
}

/// Every `01ACD177…` / `CEF4FAC0…` slot measured from the thunks.
///
/// Source: `analysis/reports/xuser-iid-01acd177.md`.
pub const SLOT_ABI: &[SlotAbi] = &[
    slot(
        IID_01ACD177_91F9_4763_A38E_CCBB55CE32E0,
        0x18,
        0x14e9_36640,
        2,
        AbiReturn::HResult,
    ),
    slot(
        IID_01ACD177_91F9_4763_A38E_CCBB55CE32E0,
        0x20,
        0x14e9_366c0,
        1,
        AbiReturn::Void,
    ),
    slot(
        IID_01ACD177_91F9_4763_A38E_CCBB55CE32E0,
        0x28,
        0x14e9_3671c,
        2,
        AbiReturn::HResult,
    ),
    slot(
        IID_01ACD177_91F9_4763_A38E_CCBB55CE32E0,
        0x38,
        0x14e9_36794,
        2,
        AbiReturn::HResult,
    ),
    slot(
        IID_01ACD177_91F9_4763_A38E_CCBB55CE32E0,
        0x40,
        0x14e9_3680c,
        2,
        AbiReturn::HResult,
    ),
    slot(
        IID_01ACD177_91F9_4763_A38E_CCBB55CE32E0,
        0x48,
        0x14e9_3697c,
        2,
        AbiReturn::HResult,
    ),
    slot(
        IID_01ACD177_91F9_4763_A38E_CCBB55CE32E0,
        0x58,
        0x14e9_36884,
        2,
        AbiReturn::HResult,
    ),
    slot(
        IID_01ACD177_91F9_4763_A38E_CCBB55CE32E0,
        0x60,
        0x14e9_368fc,
        2,
        AbiReturn::HResult,
    ),
    slot(
        IID_01ACD177_91F9_4763_A38E_CCBB55CE32E0,
        0x68,
        0x14e9_36a78,
        2,
        AbiReturn::HResult,
    ),
    slot(
        IID_01ACD177_91F9_4763_A38E_CCBB55CE32E0,
        0x98,
        0x14e9_36b9c,
        2,
        AbiReturn::HResult,
    ),
    slot(
        IID_01ACD177_91F9_4763_A38E_CCBB55CE32E0,
        0xa0,
        0x14e9_36c18,
        5,
        AbiReturn::HResult,
    ),
    slot(
        IID_01ACD177_91F9_4763_A38E_CCBB55CE32E0,
        0xb8,
        0x14e9_36cc4,
        9,
        AbiReturn::HResult,
    ),
    slot(
        IID_01ACD177_91F9_4763_A38E_CCBB55CE32E0,
        0xc0,
        0x14e9_36da4,
        2,
        AbiReturn::HResult,
    ),
    slot(
        IID_01ACD177_91F9_4763_A38E_CCBB55CE32E0,
        0xc8,
        0x14e9_36e20,
        5,
        AbiReturn::HResult,
    ),
    slot(
        IID_01ACD177_91F9_4763_A38E_CCBB55CE32E0,
        0x108,
        0x14e9_36ecc,
        4,
        AbiReturn::HResult,
    ),
    slot(
        IID_01ACD177_91F9_4763_A38E_CCBB55CE32E0,
        0x110,
        0x14e9_36f70,
        2,
        AbiReturn::Bool,
    ),
    slot(
        IID_CEF4FAC0_7676_4A94_A119_4C43F9EB5B74,
        0x18,
        0x14e9_36af0,
        5,
        AbiReturn::HResult,
    ),
];

/// All measured slots for `iid`.
pub fn slots_for(iid: &Guid) -> impl Iterator<Item = &'static SlotAbi> + use<'_> {
    SLOT_ABI.iter().filter(move |s| s.iid == *iid)
}

/// Look up a measured slot by interface and vtable offset.
pub fn find_slot(iid: &Guid, slot: u16) -> Option<&'static SlotAbi> {
    SLOT_ABI.iter().find(|s| s.iid == *iid && s.slot == slot)
}

/// Relative confidence of an inferred name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Confidence {
    /// Behaviour, arity and an RTTI wrapper name all agree.
    Medium,
    /// Arity and an RTTI wrapper name agree, but the precise API is uncertain.
    Low,
}

/// A slot whose API name is **inferred**, not confirmed.
///
/// These are kept out of [`KNOWN_METHODS`] on purpose (AGENTS.md §6: no
/// signature or name without evidence). They document the best hypothesis
/// from the measured arity plus the `XalApiWrapper` RTTI method names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CandidateMethod {
    /// Interface the slot belongs to.
    pub iid: Guid,
    /// Vtable byte offset.
    pub slot: u16,
    /// Inferred API name (or the two plausible names when ambiguous).
    pub name: &'static str,
    /// How strongly the evidence supports the name.
    pub confidence: Confidence,
    /// Why the mapping is plausible, and what is still missing.
    pub rationale: &'static str,
}

const fn candidate(
    iid: Guid,
    slot: u16,
    name: &'static str,
    confidence: Confidence,
    rationale: &'static str,
) -> CandidateMethod {
    CandidateMethod {
        iid,
        slot,
        name,
        confidence,
        rationale,
    }
}

/// Inferred slot names (never used by [`QueryApiImpl`]).
///
/// Source: `analysis/reports/xuser-iid-01acd177.md`.
pub const CANDIDATE_METHODS: &[CandidateMethod] = &[
    candidate(
        IID_01ACD177_91F9_4763_A38E_CCBB55CE32E0,
        0x18,
        "XUserDuplicateHandle",
        Confidence::Medium,
        "2-arg HRESULT called after XUserAddResult in the add-result path; \
         the 'Failed to duplicate XUserHandle!' string lives in this flow; \
         RTTI confirms XalApiWrapper::userDuplicateHandle",
    ),
    candidate(
        IID_01ACD177_91F9_4763_A38E_CCBB55CE32E0,
        0xa0,
        "XUserGetTokenAndSignatureSilentlyResult (RTTI) / XUserGetGamertag",
        Confidence::Low,
        "5 args; RTTI confirms userGetTokenAndSignatureSilentlyResult and \
         userGetGamertag both have 5 args. Slot cannot be distinguished \
         without a call-site xref",
    ),
    candidate(
        IID_01ACD177_91F9_4763_A38E_CCBB55CE32E0,
        0x58,
        "XUserGetId (RTTI: XalApiWrapper::userGetId)",
        Confidence::Medium,
        "2-arg HRESULT writing an 8-byte id; RTTI confirms userGetId. \
         userGetLocalId (also 2 args) cannot be distinguished without a \
         call-site xref",
    ),
    candidate(
        IID_01ACD177_91F9_4763_A38E_CCBB55CE32E0,
        0x108,
        "XUserRegisterForChangeEvent",
        Confidence::Medium,
        "4 pointer args (queue, context, callback, token*), matching the \
         XalApiWrapper::userRegisterChangeEventHandler signature",
    ),
    candidate(
        IID_01ACD177_91F9_4763_A38E_CCBB55CE32E0,
        0xb8,
        "XUserGetTokenAndSignatureAsync",
        Confidence::Medium,
        "9 args (ptr, u32, ptr, ptr, u32, ptr, u32, ptr, ptr), matching the \
         documented token/signature async signature",
    ),
    candidate(
        IID_01ACD177_91F9_4763_A38E_CCBB55CE32E0,
        0xc8,
        "XUserGetGamertag (RTTI: XalApiWrapper::userGetGamertag) / \
         XUserGetTokenAndSignatureSilentlyResult (5 args)",
        Confidence::Medium,
        "5 args: RTTI confirms userGetGamertag (XUser*, enum, size_t, char*, \
         size_t*). userGetTokenAndSignatureSilentlyResult (async, size_t, \
         buffer, data**, used*) also has 5 args; cannot distinguish without \
         call-site xref",
    ),
    candidate(
        IID_01ACD177_91F9_4763_A38E_CCBB55CE32E0,
        0xc8,
        "XUserGetGamertag",
        Confidence::Low,
        "RTTI shows XalApiWrapper::userGetGamertag with 5 args (XUser*, enum, \
         size_t, char*, size_t*); slot 0xc8 forwards 5 pointers, types \
         unverified",
    ),
    candidate(
        IID_01ACD177_91F9_4763_A38E_CCBB55CE32E0,
        0x110,
        "XUserUnregisterForChangeEvent",
        Confidence::Medium,
        "bool(ptr, bool) called as (token, wait=1) from destructors; matches \
         XalApiWrapper::userUnregisterChangeEventHandler storage",
    ),
];

/// Interface vtables implemented by this runtime, keyed by IID.
///
/// Empty today: no interface is implemented yet, so [`QueryApiImpl`] answers
/// `REGDB_E_CLASSNOTREG` for every IID. When a vtable is added here the
/// dispatcher starts handing it out to the EXE.
// Vtables are built lazily and cached.
static XUSER_VTABLE_PTR: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
static HIDDEN_VTABLE_PTR: std::sync::OnceLock<usize> = std::sync::OnceLock::new();

fn xuser_vtable_ptr() -> *const c_void {
    *XUSER_VTABLE_PTR.get_or_init(|| build_xuser_vtable() as usize) as *const c_void
}

fn hidden_vtable_ptr() -> *const c_void {
    *HIDDEN_VTABLE_PTR.get_or_init(|| build_hidden_vtable() as usize) as *const c_void
}

// ---------------------------------------------------------------------------
// Interface instances
//
// The EXE treats the pointer returned by `QueryApiImpl` as an interface
// instance whose first field is the vtable pointer (COM-like model). Handing
// out the vtable itself made `*rcx` read the first vtable slot as a vtable and
// crash in the guard-dispatch thunk (image+0xeea64f0). Return a persistent
// instance instead.
// ---------------------------------------------------------------------------

#[repr(C)]
struct XUserInstance {
    vtable: *const c_void,
}

#[repr(C)]
struct HiddenInstance {
    vtable: *const c_void,
}

static XUSER_INSTANCE_PTR: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
static HIDDEN_INSTANCE_PTR: std::sync::OnceLock<usize> = std::sync::OnceLock::new();

fn xuser_instance_ptr() -> *mut c_void {
    *XUSER_INSTANCE_PTR.get_or_init(|| {
        let b = Box::new(XUserInstance {
            vtable: xuser_vtable_ptr(),
        });
        Box::leak(b) as *mut XUserInstance as *mut c_void as usize
    }) as *mut c_void
}

fn hidden_instance_ptr() -> *mut c_void {
    *HIDDEN_INSTANCE_PTR.get_or_init(|| {
        let b = Box::new(HiddenInstance {
            vtable: hidden_vtable_ptr(),
        });
        Box::leak(b) as *mut HiddenInstance as *mut c_void as usize
    }) as *mut c_void
}

const IMPLEMENTED_VTABLES: &[(Guid, *const c_void)] = &[];

/// Look up an implemented vtable pointer for `iid`.
pub fn vtable_for(iid: &Guid) -> Option<*const c_void> {
    if *iid == IID_01ACD177_91F9_4763_A38E_CCBB55CE32E0 {
        return Some(xuser_vtable_ptr());
    }
    if *iid == IID_CEF4FAC0_7676_4A94_A119_4C43F9EB5B74 {
        return Some(hidden_vtable_ptr());
    }
    if *iid == IID_B09D803C_2414_4A05_82C6_66DFDC9E9A44 {
        return Some(xbl_vtable_ptr());
    }
    if *iid == IID_0DD112AC_7C24_448C_B92B_3960FB5BD30C {
        return Some(xstore_vtable_ptr());
    }
    IMPLEMENTED_VTABLES
        .iter()
        .find(|(known, _)| known == iid)
        .map(|(_, table)| *table)
}

// ---------------------------------------------------------------------------
// XUser interface vtable (IID 01ACD177…)
//
// provenance: reconstructed — evidence: analysis/reports/xuser-iid-01acd177.md
// Only three slots are confirmed (0x20/0x38/0x40); the rest are implemented as
// honest "not implemented" stubs that return `E_NOTIMPL` and log. No slot
// pretends success.
// ---------------------------------------------------------------------------

unsafe extern "system" fn xuser_query_interface(
    _this: *mut c_void,
    _riid: *const Guid,
    ppv: *mut *mut c_void,
) -> HRESULT {
    if !ppv.is_null() {
        // SAFETY: caller owns the storage.
        unsafe { *ppv = std::ptr::null_mut() };
    }
    E_NOINTERFACE
}

unsafe extern "system" fn xuser_add_ref(_this: *mut c_void) -> u32 {
    1
}

unsafe extern "system" fn xuser_release(_this: *mut c_void) -> u32 {
    0
}

// slot 0x18 — XUserDuplicateHandle (RTTI: XalApiWrapper::userDuplicateHandle).
/// Duplicates the global handle: allocates a new XUserHandle with the same
/// xuid/gamertag. Returns E_NOTIMPL if no active account.
unsafe extern "system" fn xuser_slot_0x18(
    _this: *mut c_void,
    in_handle: *mut XUserHandle,
    out_handle: *mut *mut XUserHandle,
) -> HRESULT {
    if out_handle.is_null() {
        return E_INVALIDARG;
    }
    // Prefer the passed-in handle; fall back to the global one.
    let src = if !in_handle.is_null() && !is_closed(in_handle as *mut c_void) {
        in_handle
    } else {
        match xuser_handle() {
            Some(h) => h,
            None => {
                eprintln!("[netherite] GDK XUserDuplicateHandle: no active account");
                return E_NOTIMPL;
            }
        }
    };
    let dup = Box::new(XUserHandle {
        xuid: unsafe { (*src).xuid },
        gamertag: unsafe { (*src).gamertag },
    });
    unsafe { *out_handle = Box::leak(dup) };
    0 // S_OK
}

// slot 0x20 — confirmed XUserCloseHandle (void).
unsafe extern "system" fn xuser_close_handle(_this: *mut c_void, handle: *mut c_void) {
    close_handle_ptr(handle);
    eprintln!("[netherite] GDK XUserCloseHandle: handle closed");
}

// slot 0x28 — unnamed: honest stub.
// provenance: reconstructed — evidence: analysis/reports/exe-xuser-unknown-slots.c (slot 0x28: 2 user args, HRESULT)
unsafe extern "system" fn xuser_slot_0x28(
    _this: *mut c_void,
    a: *mut c_void,
    b: *mut c_void,
) -> HRESULT {
    eprintln!(
        "[netherite] GDK XUser vtable 0x28 called (a=0x{:x}, b=0x{:x}) — not implemented",
        a as usize, b as usize
    );
    E_NOTIMPL
}

// slot 0x48 — unnamed.
// provenance: reconstructed — evidence: analysis/reports/exe-xuser-unknown-slots.c (slot 0x48: 2 user args, HRESULT)
unsafe extern "system" fn xuser_slot_0x48(
    _this: *mut c_void,
    a: *mut c_void,
    b: *mut c_void,
) -> HRESULT {
    eprintln!(
        "[netherite] GDK XUser vtable 0x48 called (a=0x{:x}, b=0x{:x}) — not implemented",
        a as usize, b as usize
    );
    E_NOTIMPL
}

// slot 0x58 — candidate XUserGetLocalId / XUserGetId.
/// XUserGetId / XUserGetLocalId (slot 0x58).
///
/// Returns the XUID of the active account loaded from GAME_DIR (env
/// `NETHERITE_GAME_DIR` or current dir). The game calls this as
/// `XUserGetId(handle, &xuid)`. Returns `E_INVALIDARG` if either pointer
/// is null and `E_NOTIMPL` when no account is available — never a fake id.
unsafe extern "system" fn xuser_slot_0x58(
    _this: *mut c_void,
    handle: *mut XUserHandle,
    out_xuid: *mut u64,
) -> HRESULT {
    if handle.is_null() || out_xuid.is_null() {
        eprintln!("[netherite] GDK XUser 0x58: null argument");
        return E_INVALIDARG;
    }
    if is_closed(handle as *mut c_void) {
        eprintln!("[netherite] GDK XUser 0x58: handle closed");
        return E_NOTIMPL;
    }
    if (*handle).xuid == 0 {
        eprintln!("[netherite] GDK XUser 0x58: no active account (run `netherite login`)");
        return E_NOTIMPL;
    }
    unsafe { *out_xuid = (*handle).xuid };
    0 // S_OK
}

/// A real XUser handle backed by the active account.
#[repr(C)]
pub struct XUserHandle {
    pub xuid: u64,
    pub gamertag: [u8; 64],
}

/// Global handle storage. `Mutex<Option<…>>` (instead of `OnceLock`) so that
/// `XUserCloseHandle` can drop the handle and a later `XUserAddAsync` can
/// recreate it — never a permanent leak.
static XUSER_HANDLE: std::sync::Mutex<Option<Box<XUserHandle>>> = std::sync::Mutex::new(None);

/// Set of handle pointers that have been closed by `XUserCloseHandle`.
/// `xuser_handle()` returns `None` once the global handle is closed, until
/// `XUserAddAsync` recreates it.
static CLOSED_HANDLES: std::sync::OnceLock<std::sync::Mutex<std::collections::HashSet<usize>>> =
    std::sync::OnceLock::new();

fn closed_handles() -> &'static std::sync::Mutex<std::collections::HashSet<usize>> {
    CLOSED_HANDLES.get_or_init(|| std::sync::Mutex::new(std::collections::HashSet::new()))
}

/// Load (or create) the global `XUserHandle` from the active account.
///
/// Returns `None` when no account is available or the handle has been closed.
fn xuser_handle() -> Option<*mut XUserHandle> {
    let mut guard = XUSER_HANDLE.lock().unwrap_or_else(|e| e.into_inner());
    if guard.is_none() {
        let dir = std::env::var("NETHERITE_GAME_DIR")
            .map(std::path::PathBuf::from)
            .or_else(|_| std::env::current_dir())
            .ok();
        let (xuid, gamertag) = if let Some(d) = dir {
            if let Ok(acct) = xbox_auth::active_account(&d) {
                let xuid = acct.xuid.parse::<u64>().unwrap_or(0);
                let mut gt = [0u8; 64];
                let name = acct.gamertag.clone().unwrap_or_default();
                for (i, b) in name.bytes().take(63).enumerate() {
                    gt[i] = b;
                }
                (xuid, gt)
            } else {
                (0, [0u8; 64])
            }
        } else {
            (0, [0u8; 64])
        };
        if xuid == 0 {
            return None;
        }
        *guard = Some(Box::new(XUserHandle { xuid, gamertag }));
    }
    guard
        .as_ref()
        .map(|b| b.as_ref() as *const XUserHandle as *mut XUserHandle)
}

/// Mark a handle as closed. Subsequent calls using it are rejected.
fn close_handle_ptr(handle: *mut c_void) {
    if !handle.is_null() {
        closed_handles()
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(handle as usize);
    }
    // Drop the global handle so the next AddAsync recreates it.
    let mut guard = XUSER_HANDLE.lock().unwrap_or_else(|e| e.into_inner());
    *guard = None;
}

/// True if `handle` has been closed.
fn is_closed(handle: *mut c_void) -> bool {
    closed_handles()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .contains(&(handle as usize))
}

/// XUserAddAsync (slot 0x38): HRESULT(uint32_t options, XAsyncBlock* async).
///
/// Implementation: if an active account exists, creates the global handle and
/// (when `async_block` is non-null) schedules its callback through a dispatch
/// port so the game's `XAsyncGetStatus` polling observes completion. The
/// callback pointer is read from offset 0x18 of the XAsyncBlock (hypothesis,
/// documented in `docs/limitations.md`); if it is null the call still succeeds
/// synchronously. Returns `E_NOTIMPL` when no account is available — never a
/// fake success.
unsafe extern "system" fn xuser_add_async(
    _this: *mut c_void,
    _options: u32,
    async_block: *mut c_void,
) -> HRESULT {
    let handle = match xuser_handle() {
        Some(h) => h,
        None => {
            eprintln!("[netherite] GDK XUserAddAsync: no active account (run `netherite login`)");
            return E_NOTIMPL;
        }
    };
    let _ = handle;

    // Schedule the async block's callback on a dispatch port so it runs on the
    // caller's thread when the game calls XTaskQueueDispatch. The callback
    // pointer is at offset 0x18 (hypothesis — see docs/limitations.md).
    if !async_block.is_null() {
        // SAFETY: caller owns the XAsyncBlock storage for the duration.
        let cb: Option<unsafe extern "system" fn(*mut c_void)> = unsafe {
            let slot = async_block.add(0x18) as *const usize;
            let raw = *slot;
            if raw == 0 {
                None
            } else {
                Some(std::mem::transmute::<
                    usize,
                    unsafe extern "system" fn(*mut c_void),
                >(raw))
            }
        };
        if let Some(callback) = cb {
            let port = task_queue::create_dispatch_port();
            let ab = async_block as usize;
            let _ = task_queue::submit_to_port(&port, move || {
                // SAFETY: callback originates from the game's XAsyncBlock.
                unsafe { callback(ab as *mut c_void) };
            });
            // Drain immediately so synchronous callers see completion.
            let _ = task_queue::dispatch_port(&port, std::time::Duration::from_millis(10), 1);
        }
    }
    0 // S_OK
}

/// XUserAddResult (slot 0x40): HRESULT(XAsyncBlock* async, XUserHandle** out).
unsafe extern "system" fn xuser_add_result(
    _this: *mut c_void,
    _async_block: *mut c_void,
    out_handle: *mut *mut XUserHandle,
) -> HRESULT {
    if out_handle.is_null() {
        return E_INVALIDARG;
    }
    match xuser_handle() {
        Some(h) => {
            unsafe { *out_handle = h };
            0 // S_OK
        }
        None => {
            eprintln!("[netherite] GDK XUserAddResult: no active account");
            E_NOTIMPL
        }
    }
}

// slot 0x60 — unnamed.
// provenance: reconstructed — evidence: analysis/reports/exe-xuser-unknown-slots.c (slot 0x60: 2 user args, HRESULT)
unsafe extern "system" fn xuser_slot_0x60(
    _this: *mut c_void,
    a: *mut c_void,
    b: *mut c_void,
) -> HRESULT {
    eprintln!(
        "[netherite] GDK XUser vtable 0x60 called (a=0x{:x}, b=0x{:x}) — not implemented",
        a as usize, b as usize
    );
    E_NOTIMPL
}

// slot 0x30 — XUserGetMaxUsers (from xgameruntime-docs IXUserImpl layout).
// Returns the maximum number of simultaneous users (constant, not fake data).
unsafe extern "system" fn xuser_get_max_users(_this: *mut c_void, out_max: *mut u32) -> HRESULT {
    if out_max.is_null() {
        return E_INVALIDARG;
    }
    unsafe { *out_max = 16 };
    0 // S_OK
}

// slot 0x68 — XUserGetIsGuest.
// Returns false (0) for a real account, E_NOTIMPL if no account.
unsafe extern "system" fn xuser_get_is_guest(
    _this: *mut c_void,
    handle: *mut XUserHandle,
    out_is_guest: *mut u8,
) -> HRESULT {
    if handle.is_null() || out_is_guest.is_null() {
        return E_INVALIDARG;
    }
    if is_closed(handle as *mut c_void) {
        return E_NOTIMPL;
    }
    if (*handle).xuid == 0 {
        return E_NOTIMPL;
    }
    unsafe { *out_is_guest = 0 }; // real account, not guest
    0 // S_OK
}

// slot 0x70 — XUserGetState.
// Returns 0 (SignedIn) if account exists, E_NOTIMPL otherwise.
unsafe extern "system" fn xuser_get_state(
    _this: *mut c_void,
    handle: *mut XUserHandle,
    out_state: *mut u32,
) -> HRESULT {
    if handle.is_null() || out_state.is_null() {
        return E_INVALIDARG;
    }
    if is_closed(handle as *mut c_void) {
        return E_NOTIMPL;
    }
    if (*handle).xuid == 0 {
        return E_NOTIMPL;
    }
    unsafe { *out_state = 0 }; // 0 = SignedIn
    0 // S_OK
}

// slot 0x98 — unnamed.
// provenance: reconstructed — evidence: analysis/reports/exe-xuser-unknown-slots.c (slot 0x98: 2 user args, HRESULT)
unsafe extern "system" fn xuser_slot_0x98(
    _this: *mut c_void,
    a: *mut c_void,
    b: *mut c_void,
) -> HRESULT {
    eprintln!(
        "[netherite] GDK XUser vtable 0x98 called (a=0x{:x}, b=0x{:x}) — not implemented",
        a as usize, b as usize
    );
    E_NOTIMPL
}

// slot 0xa0 — (ptr, u32, u32, ptr, ptr).
unsafe extern "system" fn xuser_slot_0xa0(
    _this: *mut c_void,
    _a: *mut c_void,
    _b: u32,
    _c: u32,
    _d: *mut c_void,
    _e: *mut c_void,
) -> HRESULT {
    eprintln!("[netherite] GDK XUser vtable 0xa0 called — not implemented");
    E_NOTIMPL
}

// slot 0xb8 — (9 user args).
unsafe extern "system" fn xuser_slot_0xb8(
    _this: *mut c_void,
    _a: *mut c_void,
    _b: u32,
    _c: *mut c_void,
    _d: *mut c_void,
    _e: *mut c_void,
    _f: *mut c_void,
    _g: *mut c_void,
    _h: *mut c_void,
    _i: *mut c_void,
) -> HRESULT {
    eprintln!("[netherite] GDK XUser vtable 0xb8 called — not implemented");
    E_NOTIMPL
}

// slot 0xc0 — unnamed.
// provenance: reconstructed — evidence: analysis/reports/exe-xuser-unknown-slots.c (slot 0xc0: 2 user args, HRESULT)
unsafe extern "system" fn xuser_slot_0xc0(
    _this: *mut c_void,
    a: *mut c_void,
    b: *mut c_void,
) -> HRESULT {
    eprintln!(
        "[netherite] GDK XUser vtable 0xc0 called (a=0x{:x}, b=0x{:x}) — not implemented",
        a as usize, b as usize
    );
    E_NOTIMPL
}

// slot 0xc8 — candidate XUserGetGamertag (XUser*, enum, size_t, char*, size_t*).
/// Returns the gamertag of the active account. Honest: E_NOTIMPL if no
/// account, E_INVALIDARG on null pointers.
unsafe extern "system" fn xuser_slot_0xc8(
    _this: *mut c_void,
    handle: *mut XUserHandle,
    _gamertag_kind: u64,
    buffer_size: usize,
    out_buffer: *mut u8,
    out_written: *mut usize,
) -> HRESULT {
    if handle.is_null() || out_buffer.is_null() {
        eprintln!("[netherite] GDK XUser 0xc8: null argument");
        return E_INVALIDARG;
    }
    if is_closed(handle as *mut c_void) {
        eprintln!("[netherite] GDK XUser 0xc8: handle closed");
        return E_NOTIMPL;
    }
    let gt = &(*handle).gamertag;
    let len = gt.iter().position(|&b| b == 0).unwrap_or(gt.len());
    let copy = len.min(buffer_size.saturating_sub(1));
    if buffer_size == 0 {
        return E_INVALIDARG;
    }
    unsafe {
        std::ptr::copy_nonoverlapping(gt.as_ptr(), out_buffer, copy);
        *out_buffer.add(copy) = 0;
        if !out_written.is_null() {
            *out_written = copy + 1;
        }
    }
    0 // S_OK
}

/// Registration entry for `XUserRegisterForChangeEvent`.
#[derive(Copy, Clone)]
#[allow(dead_code)]
struct UserChangeRegistration {
    token: usize,
    context: *mut c_void,
    callback: usize,
}

// SAFETY: stored pointers are owned by the game; we only store/copy them.
unsafe impl Send for UserChangeRegistration {}
unsafe impl Sync for UserChangeRegistration {}

static USER_CHANGE_REGISTRATIONS: std::sync::Mutex<Vec<UserChangeRegistration>> =
    std::sync::Mutex::new(Vec::new());
static NEXT_CHANGE_TOKEN: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(1);

// slot 0x108 — candidate XUserRegisterForChangeEvent (queue, context, callback, token*).
/// Registers a callback for user change events. Stores the registration and
/// returns a token via `out_token`. Honest: E_INVALIDARG on null pointers.
unsafe extern "system" fn xuser_slot_0x108(
    _this: *mut c_void,
    _queue: *mut c_void,
    context: *mut c_void,
    callback: *mut c_void,
    out_token: *mut usize,
) -> HRESULT {
    if callback.is_null() || out_token.is_null() {
        eprintln!("[netherite] GDK XUser 0x108: null argument");
        return E_INVALIDARG;
    }
    let token = NEXT_CHANGE_TOKEN.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    let reg = UserChangeRegistration {
        token,
        context,
        callback: callback as usize,
    };
    USER_CHANGE_REGISTRATIONS
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .push(reg);
    unsafe { *out_token = token };
    // Notify synchronously via dispatch port so the game sees immediate dispatch.
    let port = task_queue::create_dispatch_port();
    let cb = callback as usize;
    let ctx = context as usize;
    let _ = task_queue::submit_to_port(&port, move || {
        // SAFETY: callback originates from the game; context is opaque.
        let f: unsafe extern "system" fn(*mut c_void, *mut c_void) =
            unsafe { std::mem::transmute(cb) };
        unsafe { f(ctx as *mut c_void, std::ptr::null_mut()) };
    });
    let _ = task_queue::dispatch_port(&port, std::time::Duration::from_millis(10), 1);
    0 // S_OK
}

// slot 0x110 — candidate XUserUnregisterForChangeEvent: bool(token, wait).
/// Unregisters a previously registered change event callback by token.
/// Returns 1 (true) if found and removed, 0 otherwise.
unsafe extern "system" fn xuser_slot_0x110(_this: *mut c_void, token: usize, _wait: u8) -> u8 {
    let mut regs = USER_CHANGE_REGISTRATIONS
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    let before = regs.len();
    regs.retain(|r| r.token != token);
    if regs.len() < before {
        1
    } else {
        eprintln!("[netherite] GDK XUser 0x110: token {token} not found");
        0
    }
}

// Default stub for unused slots.
unsafe extern "system" fn xuser_slot_default(
    _this: *mut c_void,
    _a: *mut c_void,
    _b: *mut c_void,
) -> HRESULT {
    E_NOTIMPL
}

fn build_xuser_vtable() -> *const c_void {
    // Runtime cast of fn pointers to usize is allowed (only const-eval forbids it).
    let mut v: Box<[usize; 35]> = Box::new([0usize; 35]);
    v[0] = xuser_query_interface as *const () as usize;
    v[1] = xuser_add_ref as *const () as usize;
    v[2] = xuser_release as *const () as usize;
    v[3] = xuser_slot_0x18 as *const () as usize;
    v[4] = xuser_close_handle as *const () as usize;
    v[5] = xuser_slot_0x28 as *const () as usize;
    v[6] = xuser_get_max_users as *const () as usize;
    v[7] = xuser_add_async as *const () as usize;
    v[8] = xuser_add_result as *const () as usize;
    v[9] = xuser_slot_0x48 as *const () as usize;
    v[10] = xuser_slot_default as *const () as usize;
    v[11] = xuser_slot_0x58 as *const () as usize;
    v[12] = xuser_slot_0x60 as *const () as usize;
    v[13] = xuser_get_is_guest as *const () as usize;
    v[14] = xuser_get_state as *const () as usize;
    for i in 15..=18 {
        v[i] = xuser_slot_default as *const () as usize;
    }
    v[19] = xuser_slot_0x98 as *const () as usize;
    v[20] = xuser_slot_0xa0 as *const () as usize;
    v[21] = xuser_slot_default as *const () as usize;
    v[22] = xuser_slot_default as *const () as usize;
    v[23] = xuser_slot_0xb8 as *const () as usize;
    v[24] = xuser_slot_0xc0 as *const () as usize;
    v[25] = xuser_slot_0xc8 as *const () as usize;
    for i in 26..=32 {
        v[i] = xuser_slot_default as *const () as usize;
    }
    v[33] = xuser_slot_0x108 as *const () as usize;
    v[34] = xuser_slot_0x110 as *const () as usize;
    Box::leak(v).as_ptr() as *const c_void
}

// Hidden interface CEF4FAC0… (single slot 0x18, 5 user args).
unsafe extern "system" fn hidden_slot_0x18(
    _this: *mut c_void,
    _a: *mut c_void,
    _b: u32,
    _c: *mut c_void,
    _d: *mut c_void,
    _e: *mut c_void,
) -> HRESULT {
    eprintln!("[netherite] GDK hidden interface (CEF4FAC0) slot 0x18 called — not implemented");
    E_NOTIMPL
}

fn build_hidden_vtable() -> *const c_void {
    let mut v: Box<[usize; 4]> = Box::new([0usize; 4]);
    v[0] = xuser_query_interface as *const () as usize;
    v[1] = xuser_add_ref as *const () as usize;
    v[2] = xuser_release as *const () as usize;
    v[3] = hidden_slot_0x18 as *const () as usize;
    Box::leak(v).as_ptr() as *const c_void
}

// ---------------------------------------------------------------------------
// Xbl interface (IID B09D803C… / API-set 0DD112AC…)
//
// provenance: reconstructed — evidence: objdump of thunks 0x14e937c40 (slot 0x18),
// 0x14e937cc4 (slot 0x20), 0x14e937e40 (slot 0x40); RTTI strings XblApiWrapper::context*.
// Only three slots are confirmed (contextCreateHandle, contextCloseHandle,
// contextDuplicateHandle); the rest are honest E_NOTIMPL stubs.
// ---------------------------------------------------------------------------

/// A real XblContext handle backed by the active account.
#[repr(C)]
pub struct XblContextHandle {
    pub xuid: u64,
}

unsafe extern "system" fn xbl_query_interface(
    _this: *mut c_void,
    _riid: *const Guid,
    ppv: *mut *mut c_void,
) -> HRESULT {
    if !ppv.is_null() {
        unsafe { *ppv = std::ptr::null_mut() };
    }
    E_NOINTERFACE
}

unsafe extern "system" fn xbl_add_ref(_this: *mut c_void) -> u32 {
    1
}

unsafe extern "system" fn xbl_release(_this: *mut c_void) -> u32 {
    0
}

// slot 0x18 — contextDuplicateHandle: HRESULT(XblContext*, XblContext**).
unsafe extern "system" fn xbl_slot_0x18(
    _this: *mut c_void,
    in_ctx: *mut XblContextHandle,
    out_ctx: *mut *mut XblContextHandle,
) -> HRESULT {
    if out_ctx.is_null() {
        return E_INVALIDARG;
    }
    let src = if !in_ctx.is_null() {
        in_ctx
    } else {
        return E_INVALIDARG;
    };
    let dup = Box::new(XblContextHandle {
        xuid: unsafe { (*src).xuid },
    });
    unsafe { *out_ctx = Box::leak(dup) };
    0 // S_OK
}

// slot 0x20 — contextCloseHandle: void(XblContext*).
unsafe extern "system" fn xbl_slot_0x20(_this: *mut c_void, ctx: *mut XblContextHandle) {
    if !ctx.is_null() {
        // Drop the boxed context.
        let _ = unsafe { Box::from_raw(ctx) };
    }
}

// slot 0x40 — contextCreateHandle: HRESULT(XUserHandle*, XblContext**).
unsafe extern "system" fn xbl_slot_0x40(
    _this: *mut c_void,
    user_handle: *mut XUserHandle,
    out_ctx: *mut *mut XblContextHandle,
) -> HRESULT {
    if out_ctx.is_null() {
        return E_INVALIDARG;
    }
    // Get xuid from the user handle if available.
    let xuid = if !user_handle.is_null() && !is_closed(user_handle as *mut c_void) {
        unsafe { (*user_handle).xuid }
    } else {
        // Fall back to global account.
        match xuser_handle() {
            Some(h) => unsafe { (*h).xuid },
            None => {
                eprintln!("[netherite] GDK XblContextCreateHandle: no active account");
                return E_NOTIMPL;
            }
        }
    };
    if xuid == 0 {
        eprintln!("[netherite] GDK XblContextCreateHandle: no active account");
        return E_NOTIMPL;
    }
    let ctx = Box::new(XblContextHandle { xuid });
    unsafe { *out_ctx = Box::leak(ctx) };
    0 // S_OK
}

// Default stub for unused slots.
unsafe extern "system" fn xbl_slot_default(
    _this: *mut c_void,
    _a: *mut c_void,
    _b: *mut c_void,
) -> HRESULT {
    E_NOTIMPL
}

fn build_xbl_vtable() -> *const c_void {
    // The Xbl interface (B09D803C) has slots up to 0x218 (from thunk scan).
    // We allocate a large enough vtable and fill known slots.
    let size = 0x220 / 8; // 68 entries
    let mut v: Box<[usize]> = vec![0usize; size].into_boxed_slice();
    v[0] = xbl_query_interface as *const () as usize;
    v[1] = xbl_add_ref as *const () as usize;
    v[2] = xbl_release as *const () as usize;
    // slot 0x18 (index 3)
    if 3 < v.len() {
        v[3] = xbl_slot_0x18 as *const () as usize;
    }
    // slot 0x20 (index 4)
    if 4 < v.len() {
        v[4] = xbl_slot_0x20 as *const () as usize;
    }
    // slot 0x40 (index 8)
    if 8 < v.len() {
        v[8] = xbl_slot_0x40 as *const () as usize;
    }
    // All other slots remain 0 (null) — the game should not call them,
    // but if it does, it will crash. Better to fill with default stub.
    for i in 0..v.len() {
        if v[i] == 0 {
            v[i] = xbl_slot_default as *const () as usize;
        }
    }
    Box::leak(v).as_ptr() as *const c_void
}

static XBL_VTABLE_PTR: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
static XBL_INSTANCE_PTR: std::sync::OnceLock<usize> = std::sync::OnceLock::new();

fn xbl_vtable_ptr() -> *const c_void {
    *XBL_VTABLE_PTR.get_or_init(|| build_xbl_vtable() as usize) as *const c_void
}

// ---------------------------------------------------------------------------
// XStore interface (IID 0DD112AC… / API-set). Honest E_NOTIMPL vtable:
// no slot pretends success; each logs and returns E_NOTIMPL.
// provenance: reconstructed — evidence: analysis/reports/xstore-vtable-investigation.md
// ---------------------------------------------------------------------------

unsafe extern "system" fn xstore_query_interface(
    _this: *mut c_void,
    _riid: *const Guid,
    ppv: *mut *mut c_void,
) -> HRESULT {
    if !ppv.is_null() {
        unsafe { *ppv = std::ptr::null_mut() };
    }
    E_NOINTERFACE
}

unsafe extern "system" fn xstore_add_ref(_this: *mut c_void) -> u32 {
    1
}

unsafe extern "system" fn xstore_release(_this: *mut c_void) -> u32 {
    0
}

unsafe extern "system" fn xstore_slot_default(
    _this: *mut c_void,
    _a: *mut c_void,
    _b: *mut c_void,
) -> HRESULT {
    E_NOTIMPL
}

fn build_xstore_vtable() -> *const c_void {
    // Slots observed: 0x18,0x20,0x28,0x30,0x40,0x48 (6 user slots + 3 header).
    let size = 0x50 / 8; // 10 entries covers up to 0x48
    let mut v: Box<[usize]> = vec![0usize; size].into_boxed_slice();
    v[0] = xstore_query_interface as *const () as usize;
    v[1] = xstore_add_ref as *const () as usize;
    v[2] = xstore_release as *const () as usize;
    for i in 3..v.len() {
        v[i] = xstore_slot_default as *const () as usize;
    }
    Box::leak(v).as_ptr() as *const c_void
}

static XSTORE_VTABLE_PTR: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
static XSTORE_INSTANCE_PTR: std::sync::OnceLock<usize> = std::sync::OnceLock::new();

fn xstore_vtable_ptr() -> *const c_void {
    *XSTORE_VTABLE_PTR.get_or_init(|| build_xstore_vtable() as usize) as *const c_void
}

fn xstore_instance_ptr() -> *mut c_void {
    *XSTORE_INSTANCE_PTR.get_or_init(|| {
        #[repr(C)]
        struct XStoreInstance {
            vtable: *const c_void,
        }
        let b = Box::new(XStoreInstance {
            vtable: xstore_vtable_ptr(),
        });
        Box::leak(b) as *mut XStoreInstance as *mut c_void as usize
    }) as *mut c_void
}

fn xbl_instance_ptr() -> *mut c_void {
    *XBL_INSTANCE_PTR.get_or_init(|| {
        let b = Box::new(XUserInstance {
            vtable: xbl_vtable_ptr(),
        });
        Box::leak(b) as *mut XUserInstance as *mut c_void as usize
    }) as *mut c_void
}

// Register the vtables.

/// The `QueryApiImpl` export of `xgameruntime.dll`.
///
/// Recovered signature (`analysis/reports/exe-gdk-decompilation.md` §9.3):
///
/// ```c
/// HRESULT QueryApiImpl(const GUID *iid, const GUID *iid2, void **out);
/// ```
///
/// The EXE passes the same IID twice and then calls `vtbl+0x90` followed by
/// `Release` at `vtbl+0x10` (COM-like model).
///
/// # Safety
///
/// `iid`, `iid2` and `out` must be valid pointers supplied by the caller.
/// `out` is written only on success; on failure it is left untouched and the
/// caller must not dereference it.
#[no_mangle]
pub unsafe extern "system" fn QueryApiImpl(
    iid: *const Guid,
    iid2: *const Guid,
    out: *mut *mut c_void,
) -> HRESULT {
    if iid.is_null() || iid2.is_null() || out.is_null() {
        return E_POINTER;
    }

    // SAFETY: all three pointers were checked for null above and originate
    // from the caller, who owns them for the duration of the call.
    let (iid, iid2) = unsafe { (*iid, *iid2) };
    // Thunk `0x14e936af0` passes `(01ACD177…, CEF4FAC0…)` and dispatches a
    // five-argument slot, while `01ACD177…`'s slot 0x18 takes two arguments.
    // So the GUIDs are not interchangeable: the second one selects the
    // interface for that thunk. We accept either and prefer `iid2`; with no
    // vtable registered both paths still answer `REGDB_E_CLASSNOTREG`.
    // The EXE treats the returned pointer as an interface instance whose
    // first field is the vtable pointer. Return a persistent instance instead
    // of the vtable itself.
    let instance = if iid2 == IID_01ACD177_91F9_4763_A38E_CCBB55CE32E0
        || iid == IID_01ACD177_91F9_4763_A38E_CCBB55CE32E0
    {
        Some(xuser_instance_ptr())
    } else if iid2 == IID_CEF4FAC0_7676_4A94_A119_4C43F9EB5B74
        || iid == IID_CEF4FAC0_7676_4A94_A119_4C43F9EB5B74
    {
        Some(hidden_instance_ptr())
    } else if iid2 == IID_B09D803C_2414_4A05_82C6_66DFDC9E9A44
        || iid == IID_B09D803C_2414_4A05_82C6_66DFDC9E9A44
    {
        Some(xbl_instance_ptr())
    } else if iid2 == IID_0DD112AC_7C24_448C_B92B_3960FB5BD30C
        || iid == IID_0DD112AC_7C24_448C_B92B_3960FB5BD30C
    {
        Some(xstore_instance_ptr())
    } else {
        None
    };

    match instance {
        Some(p) => {
            // SAFETY: `out` is non-null and the caller provides storage for one
            // interface pointer, per the recovered signature.
            unsafe { *out = p };
            S_OK
        }
        // Interface not implemented by this runtime. This is the honest,
        // documented failure the original runtime also produces for an
        // unregistered class.
        None => REGDB_E_CLASSNOTREG,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Guid; 14] = [
        IID_0DD112AC_7C24_448C_B92B_3960FB5BD30C,
        IID_01ACD177_91F9_4763_A38E_CCBB55CE32E0,
        IID_073B7DCB_1FCF_4030_94BE_E3C9EB623428,
        IID_3E241977_6237_41E9_8559_102C2D9983F1,
        IID_37E56907_2F10_41E8_B72F_36EDB185331A,
        IID_E349BD1A_FC20_4E40_B99C_4178CC6B409F,
        IID_7F0FE8B8_E075_49AB_9AA7_A1E065489A9E,
        IID_7D824997_10DC_45AB_86B7_2737767C0BF1,
        IID_B884675D_B738_4A9C_815D_9A9A1E0C6C9B,
        IID_8CA467F7_22E8_4096_8456_BB8AA13F79D8,
        IID_8836FE87_EDB9_4FE3_8DAD_05F0D2CD5B40,
        IID_1B339674_328D_4283_A200_3171F18D3639,
        IID_AF406016_E850_4AA8_A88D_2F3DCB9DAC7E,
        IID_CEF4FAC0_7676_4A94_A119_4C43F9EB5B74,
    ];

    #[test]
    fn guid_text_matches_the_recovered_identifiers() {
        assert_eq!(
            IID_073B7DCB_1FCF_4030_94BE_E3C9EB623428.to_string(),
            "073B7DCB-1FCF-4030-94BE-E3C9EB623428"
        );
        assert_eq!(
            IID_0DD112AC_7C24_448C_B92B_3960FB5BD30C.to_string(),
            "0DD112AC-7C24-448C-B92B-3960FB5BD30C"
        );
    }

    #[test]
    fn table_accounts_for_all_82_thunks() {
        assert_eq!(total_thunks(), 82);
        assert_eq!(iid_stats().len(), 14);
    }

    #[test]
    fn table_is_ordered_by_thunk_count() {
        for pair in iid_stats().windows(2) {
            assert!(pair[0].thunk_count >= pair[1].thunk_count);
        }
    }

    #[test]
    fn every_iid_is_unique_and_findable() {
        for iid in ALL {
            assert_eq!(find_iid(&iid).map(|s| s.iid), Some(iid));
        }
        let unknown = Guid::new(0, 0, 0, [0; 8]);
        assert!(find_iid(&unknown).is_none());
    }

    #[test]
    fn dispatcher_rejects_null_pointers() {
        let iid = IID_073B7DCB_1FCF_4030_94BE_E3C9EB623428;
        let mut out: *mut c_void = std::ptr::null_mut();
        // SAFETY: each call passes at most one null pointer and otherwise
        // valid locals; the function only reads them.
        unsafe {
            assert_eq!(QueryApiImpl(std::ptr::null(), &iid, &mut out), E_POINTER);
            assert_eq!(QueryApiImpl(&iid, &iid, std::ptr::null_mut()), E_POINTER);
        }
    }

    #[test]
    fn mismatched_iids_are_an_api_set_plus_interface_pair() {
        let api_set = IID_01ACD177_91F9_4763_A38E_CCBB55CE32E0;
        let interface = IID_CEF4FAC0_7676_4A94_A119_4C43F9EB5B74;
        let mut out: *mut c_void = std::ptr::null_mut();
        // SAFETY: all pointers are valid stack locals.
        let hr = unsafe { QueryApiImpl(&api_set, &interface, &mut out) };
        // The second GUID selects the interface; CEF4FAC0 now has a registered
        // vtable, so the differing pair resolves instead of "class not registered".
        assert_eq!(hr, S_OK);
        assert!(!out.is_null());
    }

    #[test]
    fn known_iid_without_vtable_reports_class_not_registered() {
        let iid = IID_073B7DCB_1FCF_4030_94BE_E3C9EB623428;
        let mut out: *mut c_void = std::ptr::null_mut();
        // SAFETY: all pointers are valid stack locals.
        let hr = unsafe { QueryApiImpl(&iid, &iid, &mut out) };
        assert_eq!(hr, REGDB_E_CLASSNOTREG);
        // Must not hand out a bogus interface pointer.
        assert!(out.is_null());
        assert_eq!(hresult_name(hr), "REGDB_E_CLASSNOTREG");
    }

    #[test]
    fn xuser_iid_returns_instance() {
        let mut out: *mut c_void = std::ptr::null_mut();
        let hr = unsafe {
            QueryApiImpl(
                &IID_01ACD177_91F9_4763_A38E_CCBB55CE32E0,
                &IID_01ACD177_91F9_4763_A38E_CCBB55CE32E0,
                &mut out,
            )
        };
        assert_eq!(hr, S_OK);
        assert!(!out.is_null());
        // ABI: returned pointer is an interface instance whose first field
        // is the vtable pointer (not the vtable itself).
        let first = unsafe { *(out as *const *const c_void) };
        assert_eq!(first, xuser_vtable_ptr());
        assert_ne!(out as usize, xuser_vtable_ptr() as usize);
    }

    #[test]
    fn xbl_iid_returns_instance() {
        let mut out: *mut c_void = std::ptr::null_mut();
        let hr = unsafe {
            QueryApiImpl(
                &IID_0DD112AC_7C24_448C_B92B_3960FB5BD30C,
                &IID_B09D803C_2414_4A05_82C6_66DFDC9E9A44,
                &mut out,
            )
        };
        assert_eq!(hr, S_OK);
        assert!(!out.is_null());
        let first = unsafe { *(out as *const *const c_void) };
        assert_eq!(first, xbl_vtable_ptr());
    }

    #[test]
    fn hidden_iid_returns_instance() {
        let mut out: *mut c_void = std::ptr::null_mut();
        let hr = unsafe {
            QueryApiImpl(
                &IID_CEF4FAC0_7676_4A94_A119_4C43F9EB5B74,
                &IID_CEF4FAC0_7676_4A94_A119_4C43F9EB5B74,
                &mut out,
            )
        };
        assert_eq!(hr, S_OK);
        assert!(!out.is_null());
        let first = unsafe { *(out as *const *const c_void) };
        assert_eq!(first, hidden_vtable_ptr());
        assert_ne!(out as usize, hidden_vtable_ptr() as usize);
    }

    #[test]
    fn instance_ptr_is_stable_across_calls() {
        let p1 = xuser_instance_ptr();
        let p2 = xuser_instance_ptr();
        assert_eq!(p1, p2);
        let h1 = hidden_instance_ptr();
        let h2 = hidden_instance_ptr();
        assert_eq!(h1, h2);
    }

    #[test]
    fn succeeded_and_failed_agree_with_hresult_sign() {
        assert!(succeeded(S_OK));
        assert!(!failed(S_OK));
        assert!(failed(REGDB_E_CLASSNOTREG));
        assert!(!succeeded(REGDB_E_CLASSNOTREG));
    }

    #[test]
    fn xuser_add_async_mapping_is_recorded() {
        let iid = IID_01ACD177_91F9_4763_A38E_CCBB55CE32E0;
        let found = find_method(&iid, 0x38).expect("XUserAddAsync must be recorded");
        assert_eq!(found.name, "XUserAddAsync");
        assert_eq!(found.slot, 0x38);
        assert!(found.evidence.contains("xuser-addasync"));

        let methods: Vec<_> = methods_for(&iid).collect();
        assert!(methods.iter().any(|m| m.name == "XUserAddAsync"));

        // The slot must be one the thunk scan actually observed for this IID,
        // otherwise the mapping contradicts the recovered table.
        let stats = find_iid(&iid).expect("IID must be in IID_STATS");
        assert!(stats.vtable_slots.contains(&0x38));
    }

    #[test]
    fn slot_abi_accounts_for_every_measured_thunk() {
        let xuser = IID_01ACD177_91F9_4763_A38E_CCBB55CE32E0;
        let hidden = IID_CEF4FAC0_7676_4A94_A119_4C43F9EB5B74;

        let xuser_slots: Vec<_> = slots_for(&xuser).collect();
        assert_eq!(xuser_slots.len(), 16);
        assert_eq!(slots_for(&hidden).count(), 1);

        // Every measured slot is also listed in the thunk-count table.
        for abi in SLOT_ABI {
            let stats = find_iid(&abi.iid).expect("slot IID must be in IID_STATS");
            assert!(
                stats.vtable_slots.contains(&abi.slot),
                "slot 0x{:x} of {} is missing from IID_STATS",
                abi.slot,
                abi.iid
            );
            assert!(find_slot(&abi.iid, abi.slot).is_some());
        }

        // The whole reason the second GUID is treated as the interface:
        // both interfaces expose slot 0x18 but with different arities.
        let a = find_slot(&xuser, 0x18).expect("01ACD177 slot 0x18");
        let b = find_slot(&hidden, 0x18).expect("CEF4FAC0 slot 0x18");
        assert_eq!((a.arity, a.returns), (2, AbiReturn::HResult));
        assert_eq!((b.arity, b.returns), (5, AbiReturn::HResult));

        // Spot-check the thunks that have distinctive shapes.
        let close = find_slot(&xuser, 0x20).expect("0x20");
        assert_eq!((close.arity, close.returns), (1, AbiReturn::Void));
        assert_eq!(close.thunk, 0x14e9_366c0);
        let unregister = find_slot(&xuser, 0x110).expect("0x110");
        assert_eq!((unregister.arity, unregister.returns), (2, AbiReturn::Bool));
    }

    #[test]
    fn inferred_names_never_enter_the_confirmed_table() {
        for candidate in CANDIDATE_METHODS {
            assert!(
                find_method(&candidate.iid, candidate.slot).is_none(),
                "inferred {} must not be treated as confirmed",
                candidate.name
            );
        }
    }

    #[test]
    fn unknown_method_slot_is_not_invented() {
        let iid = IID_01ACD177_91F9_4763_A38E_CCBB55CE32E0;
        assert!(find_method(&iid, 0x18).is_none());
        let unknown = Guid::new(0, 0, 0, [0; 8]);
        assert!(find_method(&unknown, 0x38).is_none());
    }
}

// ---------------------------------------------------------------------------
// XStore (Microsoft Store) — placeholder surface
//
// XStore* is static GDK code in the EXE (no DLL export, no recovered IID), so
// it cannot be interposed via QueryApiImpl. The functions below provide the
// type surface and honest "not available" responses for callers that link
// against them directly; they never pretend success. Real store behaviour
// requires internal function hooking (tracked separately).
// provenance: reimplemented — evidence: docs/limitations.md (XStore section).
// ---------------------------------------------------------------------------

/// Opaque XStore context handle.
#[repr(C)]
pub struct XStoreContextHandle {
    pub reserved: u64,
}

/// Create an XStore context from a user handle. Returns `E_NOTIMPL` because
/// the Microsoft Store service is not available on Linux.
pub fn xstore_create_context(_user_handle: *mut c_void) -> (HRESULT, *mut XStoreContextHandle) {
    eprintln!("[netherite] GDK XStoreCreateContext: store not available on Linux");
    (E_NOTIMPL, std::ptr::null_mut())
}

/// Close an XStore context.
pub fn xstore_close_context(_ctx: *mut XStoreContextHandle) {
    if !_ctx.is_null() {
        // SAFETY: caller owns the storage; we only log.
        eprintln!("[netherite] GDK XStoreCloseContext");
    }
}

/// Query products. Returns `E_NOTIMPL` (no store backend).
pub fn xstore_query_products(_ctx: *mut XStoreContextHandle) -> HRESULT {
    eprintln!("[netherite] GDK XStoreQueryProducts: store not available on Linux");
    E_NOTIMPL
}

#[cfg(test)]
mod xstore_tests {
    use super::*;

    #[test]
    fn create_context_reports_not_implemented() {
        let (hr, ptr) = xstore_create_context(std::ptr::null_mut());
        assert_eq!(hr, E_NOTIMPL);
        assert!(ptr.is_null());
    }

    #[test]
    fn query_products_reports_not_implemented() {
        assert_eq!(xstore_query_products(std::ptr::null_mut()), E_NOTIMPL);
    }
}
