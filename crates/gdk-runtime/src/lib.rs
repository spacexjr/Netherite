//! GDK runtime Linux implementation
//! Provides the IID identifiers and statistics extracted from the EXE thunks.
//! Provenience: recovered — evidence: analysis/reports/exe-xbl-thunks.tsv,
//!               analysis/reports/exe-gdk-decompilation.md §10

use std::fmt;

/// IID identifiers for the xgameruntime.dll interfaces.
/// Collected via deterministic thunk analysis (scripts/xbl-thunks.py).
/// 13 IIDs distintos, 82 pares (thunk, método).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
pub enum IID {
    IID_0DD112AC_7C24_448C_B92B_3960FB5BD30C,   // 28 thunks
    IID_01ACD177_91F9_4763_A38E_CCBB55CE32E0,   // 17 thunks
    IID_073B7DCB_1FCF_4030_94BE_E3C9EB623428,   // 15 thunks (vtbl+0x60, +0x90)
    IID_3E241977_6237_41E9_8559_102C2D9983F1,   // 9 thunks
    IID_37E56907_2F10_41E8_B72F_36EDB185331A,   // 3 thunks
    IID_E349BD1A_FC20_4E40_B99C_4178CC6B409F,   // 2 thunks
    IID_7F0FE8B8_E075_49AB_9AA7_A1E065489A9E,   // 2 thunks
    IID_7D824997_10DC_45AB_86B7_2737767C0BF1,   // 1 thunk
    IID_B884675D_B738_4A9C_815D_9A9A1E0C6C9B,   // 1 thunk
    IID_8CA467F7_22E8_4096_8456_BB8AA13F79D8,   // 1 thunk
    IID_8836FE87_EDB9_4FE3_8DAD_05F0D2CD5B40,   // 1 thunk
    IID_1B339674_328D_4283_A200_3171F18D3639,   // 1 thunk
    IID_AF406016_E850_4AA8_A88D_2F3DCB9DAC7E,   // 1 thunk,
}

impl fmt::Display for IID {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self)
    }
}

/// Statistics per IID, from the thunk→IID table.
/// Slot positions are fixed (6 per IID) – padded with 0 where fewer slots exist.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IIDStats {
    pub iid: IID,
    pub thunk_count: usize,
    pub typical_vtable_slots: [u16; 6],
}

const fn iid_stats_new(iid: IID, thunk_count: usize, slots: [u16; 6]) -> IIDStats {
    IIDStats {
        iid,
        thunk_count,
        typical_vtable_slots: slots,
    }
}

/// Pre-computed IID statistics from the thunk→IID analysis.
/// Built from scripts/xbl-thunks.py output: 82 thunks → 13 IIDs.
static STATS: [IIDStats; 13] = [
    iid_stats_new(
        IID::IID_0DD112AC_7C24_448C_B92B_3960FB5BD30C,
        28,
        [0x18, 0x20, 0x28, 0x30, 0x40, 0x48],
    ),
    iid_stats_new(
        IID::IID_01ACD177_91F9_4763_A38E_CCBB55CE32E0,
        17,
        [0x18, 0x20, 0x28, 0x38, 0x40, 0x58],
    ),
    iid_stats_new(
        IID::IID_073B7DCB_1FCF_4030_94BE_E3C9EB623428,
        15,
        [0x60, 0x78, 0x80, 0x88, 0xb0, 0x90],
    ),
    iid_stats_new(
        IID::IID_3E241977_6237_41E9_8559_102C2D9983F1,
        9,
        [0x40, 0x48, 0x50, 0x58, 0x60, 0x68],
    ),
    iid_stats_new(
        IID::IID_37E56907_2F10_41E8_B72F_36EDB185331A,
        3,
        [0x78, 0x80, 0x88, 0, 0, 0],
    ),
    iid_stats_new(
        IID::IID_E349BD1A_FC20_4E40_B99C_4178CC6B409F,
        2,
        [0x20, 0x28, 0, 0, 0, 0],
    ),
    iid_stats_new(
        IID::IID_7F0FE8B8_E075_49AB_9AA7_A1E065489A9E,
        2,
        [0x18, 0x20, 0, 0, 0, 0],
    ),
    iid_stats_new(
        IID::IID_7D824997_10DC_45AB_86B7_2737767C0BF1,
        1,
        [0x18, 0, 0, 0, 0, 0],
    ),
    iid_stats_new(
        IID::IID_B884675D_B738_4A9C_815D_9A9A1E0C6C9B,
        1,
        [0x18, 0, 0, 0, 0, 0],
    ),
    iid_stats_new(
        IID::IID_8CA467F7_22E8_4096_8456_BB8AA13F79D8,
        1,
        [0x20, 0, 0, 0, 0, 0],
    ),
    iid_stats_new(
        IID::IID_8836FE87_EDB9_4FE3_8DAD_05F0D2CD5B40,
        1,
        [0x18, 0, 0, 0, 0, 0],
    ),
    iid_stats_new(
        IID::IID_1B339674_328D_4283_A200_3171F18D3639,
        1,
        [0x18, 0, 0, 0, 0, 0],
    ),
    iid_stats_new(
        IID::IID_AF406016_E850_4AA8_A88D_2F3DCB9DAC7E,
        1,
        [0x58, 0, 0, 0, 0, 0],
    ),
];

/// Return the 13 IIDs with their thunk counts, ordered by frequency.
pub fn iid_stats() -> &'static [IIDStats] {
    &STATS
}

/// Funções de interposição do XGameRuntime.

/// Initialize the xgameruntime DLL interface.
/// Called once during startup, before any API calls.
pub fn XGameRuntimeInitialize() -> Result<(), std::io::Error> {
    // Stub: returns success to not break game boot.
    Ok(())
}

/// Uninitialize the xgameruntime DLL interface.
/// Called once during shutdown.
pub fn XGameRuntimeUninitialize() -> Result<(), std::io::Error> {
    // Stub: cleanup resources
    Ok(())
}

/// Query an interface by IID.
/// The EXE calls this dispatcher (0x14e9365ac) with IID in RCX.
pub fn XQueryApiImpl(iid: IID, output: *mut ()) -> Result<(), std::io::Error> {
    // Stub: explicit failure with message, never S_OK falsely
    Err(std::io::Error::new(
        std::io::ErrorKind::Unsupported,
        format!("IID não implementada: {:?}. Portabilidade pendente da Fase 4/5.", iid),
    ))
}

/// Get IID statistics (vtable slot positions, thunk count).
/// Used by the loader to understand vtable layout.
pub fn XGetIIDStats(iid: IID) -> Option<&'static IIDStats> {
    let stats = iid_stats();
    stats.iter().find(|s| s.iid == iid)
}

/// Convenience functions for the public API.

/// Initialize the GDK runtime.
pub fn gdk_runtime_init() -> Result<(), String> {
    // Runtime initialization stub
    Ok(())
}

/// Query supported IIDs and their statistics.
pub fn gdk_runtime_query_iids() -> Result<&'static [IIDStats], String> {
    Ok(iid_stats())
}

// Default implementation placeholder - indicates API portability not yet complete

