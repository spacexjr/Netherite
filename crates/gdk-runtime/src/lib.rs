//! GDK runtime Linux implementation
//! Provides the IID identifiers and statistics extracted from the EXE thunks.
//! Provenience: recovered — evidence: analysis/reports/exe-xbl-thunks.tsv,
//!               analysis/reports/exe-gdk-decompilation.md §10

use std::fmt;

/// IID identifiers for the xgameruntime.dll interfaces.
// Collected via deterministic thunk analysis (scripts/xbl-thunks.py).
/// 13 IIDs distintos, 82 pares (thunk, método).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
pub enum IID {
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
}

impl fmt::Display for IID {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self)
    }
}

/// Statistics per IID, from the thunk→IID table.
/// 13 IIDs with thunk counts and typical vtable slot positions.
/// Unused slot positions are 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IIDStats {
    pub iid: IID,
    pub thunk_count: usize,
    pub typical_vtable_slots: [u16; 6],
}

static STATS: &[IIDStats] = &[
    IIDStats {
        iid: IID::IID_0DD112AC_7C24_448C_B92B_3960FB5BD30C,
        thunk_count: 28,
        typical_vtable_slots: [0x18, 0x20, 0x28, 0x30, 0x40, 0x48],
    },
    IIDStats {
        iid: IID::IID_01ACD177_91F9_4763_A38E_CCBB55CE32E0,
        thunk_count: 17,
        typical_vtable_slots: [0x18, 0x20, 0x28, 0x38, 0x40, 0x58],
    },
    IIDStats {
        iid: IID::IID_073B7DCB_1FCF_4030_94BE_E3C9EB623428,
        thunk_count: 15,
        typical_vtable_slots: [0x60, 0x78, 0x80, 0x88, 0xb0, 0x90],
    },
    IIDStats {
        iid: IID::IID_3E241977_6237_41E9_8559_102C2D9983F1,
        thunk_count: 9,
        typical_vtable_slots: [0x40, 0x48, 0x50, 0x58, 0x60, 0x68],
    },
    IIDStats {
        iid: IID::IID_37E56907_2F10_41E8_B72F_36EDB185331A,
        thunk_count: 3,
        typical_vtable_slots: [0x78, 0x80, 0x88, 0, 0, 0],
    },
    IIDStats {
        iid: IID::IID_E349BD1A_FC20_4E40_B99C_4178CC6B409F,
        thunk_count: 2,
        typical_vtable_slots: [0x20, 0x28, 0, 0, 0, 0],
    },
    IIDStats {
        iid: IID::IID_7F0FE8B8_E075_49AB_9AA7_A1E065489A9E,
        thunk_count: 2,
        typical_vtable_slots: [0x18, 0x20, 0, 0, 0, 0],
    },
    IIDStats {
        iid: IID::IID_7D824997_10DC_45AB_86B7_2737767C0BF1,
        thunk_count: 1,
        typical_vtable_slots: [0x18, 0, 0, 0, 0, 0],
    },
    IIDStats {
        iid: IID::IID_B884675D_B738_4A9C_815D_9A9A1E0C6C9B,
        thunk_count: 1,
        typical_vtable_slots: [0x18, 0, 0, 0, 0, 0],
    },
    IIDStats {
        iid: IID::IID_8CA467F7_22E8_4096_8456_BB8AA13F79D8,
        thunk_count: 1,
        typical_vtable_slots: [0x20, 0, 0, 0, 0, 0],
    },
    IIDStats {
        iid: IID::IID_8836FE87_EDB9_4FE3_8DAD_05F0D2CD5B40,
        thunk_count: 1,
        typical_vtable_slots: [0x18, 0, 0, 0, 0, 0],
    },
    IIDStats {
        iid: IID::IID_1B339674_328D_4283_A200_3171F18D3639,
        thunk_count: 1,
        typical_vtable_slots: [0x18, 0, 0, 0, 0, 0],
    },
    IIDStats {
        iid: IID::IID_AF406016_E850_4AA8_A88D_2F3DCB9DAC7E,
        thunk_count: 1,
        typical_vtable_slots: [0x58, 0, 0, 0, 0, 0],
    },
];

/// Return the 13 IIDs with their thunk counts, ordered by frequency.
pub fn iid_stats() -> &'static [IIDStats] {
    STATS
}
