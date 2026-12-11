//! GDK runtime interposition surface for Linux.
//!
//! This crate currently provides **only what the analysis proved**:
//!
//! * the 13 interface identifiers observed in the EXE's `Xbl*` thunks, with
//!   their call-site counts and vtable slot offsets;
//! * an ABI-correct `QueryApiImpl` export matching the dispatcher signature
//!   recovered at `0x14e9365ac`.
//!
//! Nothing here pretends to implement an interface: [`QueryApiImpl`] answers
//! `REGDB_E_CLASSNOTREG` for every known IID until a vtable for that interface
//! exists. That is the same failure the original runtime reports for a missing
//! class, and the EXE already handles it (`XErrorReport(0x89240107, ...)`).
//!
//! provenance: recovered — evidence:
//!   `analysis/reports/exe-xbl-thunks.tsv` (82 thunks → 13 IIDs)
//!   `analysis/reports/exe-gdk-decompilation.md` §9.2/§9.3 (loader + dispatcher)

use std::ffi::c_void;
use std::fmt;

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

/// The 13 IIDs, ordered by thunk count (descending).
///
/// Source: `analysis/reports/exe-xbl-thunks.tsv`, produced by
/// `scripts/xbl-thunks.py` from deterministic `E8 rel32` scanning.
pub const IID_STATS: [IidStats; 13] = [
    stats(
        IID_0DD112AC_7C24_448C_B92B_3960FB5BD30C,
        28,
        &[0x18, 0x20, 0x28, 0x30, 0x40, 0x48],
    ),
    stats(
        IID_01ACD177_91F9_4763_A38E_CCBB55CE32E0,
        17,
        &[0x18, 0x20, 0x28, 0x38, 0x40, 0x58],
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
/// Source: `analysis/reports/xuser-addasync.md`.
pub const KNOWN_METHODS: &[KnownMethod] = &[method(
    IID_01ACD177_91F9_4763_A38E_CCBB55CE32E0,
    0x38,
    "XUserAddAsync",
    "analysis/reports/xuser-addasync.md",
)];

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

/// Interface vtables implemented by this runtime, keyed by IID.
///
/// Empty today: no interface is implemented yet, so [`QueryApiImpl`] answers
/// `REGDB_E_CLASSNOTREG` for every IID. When a vtable is added here the
/// dispatcher starts handing it out to the EXE.
const IMPLEMENTED_VTABLES: &[(Guid, *const c_void)] = &[];

/// Look up an implemented vtable pointer for `iid`.
pub fn vtable_for(iid: &Guid) -> Option<*const c_void> {
    IMPLEMENTED_VTABLES
        .iter()
        .find(|(known, _)| known == iid)
        .map(|(_, table)| *table)
}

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
    if iid != iid2 {
        return E_INVALIDARG;
    }

    match vtable_for(&iid) {
        Some(table) => {
            // SAFETY: `out` is non-null and the caller provides storage for one
            // interface pointer, per the recovered signature.
            unsafe { *out = table.cast_mut() };
            S_OK
        }
        // No interface implemented yet. This is the honest, documented failure
        // the original runtime also produces for an unregistered class.
        None => REGDB_E_CLASSNOTREG,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Guid; 13] = [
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
        assert_eq!(iid_stats().len(), 13);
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
    fn mismatched_iids_are_invalid_arguments() {
        let a = IID_073B7DCB_1FCF_4030_94BE_E3C9EB623428;
        let b = IID_01ACD177_91F9_4763_A38E_CCBB55CE32E0;
        let mut out: *mut c_void = std::ptr::null_mut();
        // SAFETY: all pointers are valid stack locals.
        let hr = unsafe { QueryApiImpl(&a, &b, &mut out) };
        assert_eq!(hr, E_INVALIDARG);
        assert!(failed(hr));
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
        assert_eq!(methods.len(), 1);

        // The slot must be one the thunk scan actually observed for this IID,
        // otherwise the mapping contradicts the recovered table.
        let stats = find_iid(&iid).expect("IID must be in IID_STATS");
        assert!(stats.vtable_slots.contains(&0x38));
    }

    #[test]
    fn unknown_method_slot_is_not_invented() {
        let iid = IID_01ACD177_91F9_4763_A38E_CCBB55CE32E0;
        assert!(find_method(&iid, 0x18).is_none());
        let unknown = Guid::new(0, 0, 0, [0; 8]);
        assert!(find_method(&unknown, 0x38).is_none());
    }
}
