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




/// XUser API functions for Xbox User profile and handle management.
/// These functions are called via the XGameRuntime dispatcher with IID_XUser.

/// Retrieve user handle from XAsyncBlock.
/// Used when the EXE needs to get the XUserHandle associated with an async block.
///
/// # Parâmetros
/// * `output` - Ponteiro onde o XUserHandle será escrito
///
/// # Retorna
/// * `Ok(())` se o handle foi recuperado com sucesso
/// * `Err(io::Error)` se o IID não for reconhecido ou falhar
pub fn XUserGetHandle(output: *mut std::ffi::c_void) -> Result<(), std::io::Error> {
    // Stub: explicit failure with message, never S_OK falsely
    Err(std::io::Error::new(
        std::io::ErrorKind::Unsupported,
        "Função XUserGetHandle não implementada. Portabilidade pendente da Fase 5/6.".to_string(),
    ))
}

/// Retrieve user age group.
/// Gets the age group of the Xbox user.
///
/// # Parâmetros
/// * `output` - Ponteiro para onde a idade group será escrita (XalAgeGroup enum)
///
/// # Retorna
/// * `Ok(())` se a idade group foi recuperada com sucesso
/// * `Err(io::Error)` se a API não estiver implementada
pub fn XUserGetAgeGroup(output: *mut std::ffi::c_uint) -> Result<(), std::io::Error> {
    // Stub: explicit failure
    Err(std::io::Error::new(
        std::io::ErrorKind::Unsupported,
        "Função XUserGetAgeGroup não implementada. Portabilidade pendente da Fase 5/6.".to_string(),
    ))
}

/// Retrieve user gamertag size.
/// Gets the size of the gamertag string for the Xbox user.
///
/// # Parâmetros
/// * `output` - Ponteiro para onde o tamanho será escrito
///
/// # Retorna
/// * `Ok(())` se o tamanho foi recuperado com sucesso
/// * `Err(io::Error)` se a API não estiver implementada
pub fn XUserGetGamertagSize(output: *mut u32) -> Result<(), std::io::Error> {
    // Stub: explicit failure
    Err(std::io::Error::new(
        std::io::ErrorKind::Unsupported,
        "Função XUserGetGamertagSize não implementada. Portabilidade pendente da Fase 5/6.".to_string(),
    ))
}

/// Sign out the current Xbox user.
/// Ends the current user session.
///
/// # Retorna
/// * `Ok(())` se o logout foi bem-sucedido
/// * `Err(io::Error)` se falhar
pub fn XUserSignOut() -> Result<(), std::io::Error> {
    // Stub: explicit failure
    Err(std::io::Error::new(
        std::io::ErrorKind::Unsupported,
        "Função XUserSignOut não implementada. Portabilidade pendente da Fase 5/6.".to_string(),
    ))
}

/// Get the current Xbox user's gamertag.
/// Retrieves the gamertag string for the signed-in user.
///
/// # Parâmetros
/// * `output` - Ponteiro para onde a string do gamertag será escrita
///
/// # Retorna
/// * `Ok(())` se o gamertag foi recuperado com sucesso
/// * `Err(io::Error)` se a API não estiver implementada
pub fn XUserGetGamertag(output: *mut std::ffi::c_char) -> Result<(), std::io::Error> {
    // Stub: explicit failure
    Err(std::io::Error::new(
        std::io::ErrorKind::Unsupported,
        "Função XUserGetGamertag não implementada. Portabilidade pendente da Fase 5/6.".to_string(),
    ))
}

/// Duplicate a XUserHandle.
/// Creates a duplicate handle to the same Xbox user.
///
/// # Parâmetros
/// * `output` - Ponteiro para onde o novo handle será escrito
///
/// # Retorna
/// * `Ok(())` se o handle foi duplicado com sucesso
/// * `Err(io::Error)` se falhar
pub fn XUserDuplicateHandle(output: *mut std::ffi::c_void) -> Result<(), std::io::Error> {
    // Stub: explicit failure
    Err(std::io::Error::new(
        std::io::ErrorKind::Unsupported,
        "Função XUserDuplicateHandle não implementada. Portabilidade pendente da Fase 5/6.".to_string(),
    ))
}

/// Close a XUserHandle.
/// Releases resources associated with a Xbox user handle.
///
/// # Parâmetros
/// * `handle` - O handle a ser fechado
///
/// # Retorna
/// * `Ok(())` se o handle foi fechado com sucesso
/// * `Err(io::Error)` se falhar
pub fn XUserCloseHandle(handle: std::ffi::c_void) -> Result<(), std::io::Error> {
    // Stub: explicit failure
    Err(std::io::Error::new(
        std::io::ErrorKind::Unsupported,
        "Função XUserCloseHandle não implementada. Portabilidade pendente da Fase 5/6.".to_string(),
    ))
}

/// XStore API functions for Xbox Store management.
/// These functions are called via the XGameRuntime dispatcher with IID_XStore.

/// Initialize the Xbox Store context.
/// Called once during startup to initialize the store.
///
/// # Parâmetros
/// * `output` - Ponteiro para onde o XStoreContextHandle será escrito
///
/// # Retorna
/// * `Ok(())` se a inicialização foi bem-sucedida
/// * `Err(io::Error)` se falhar
pub fn XStoreInitialize(output: *mut std::ffi::c_void) -> Result<(), std::io::Error> {
    // Stub: explicit failure
    Err(std::io::Error::new(
        std::io::ErrorKind::Unsupported,
        "Função XStoreInitialize não implementada. Portabilidade pendente da Fase 5/6.".to_string(),
    ))
}

/// Get the access token for the store.
/// Gets the access token for the Xbox Store.
///
/// # Parâmetros
/// * `output` - Ponteiro onde o token será escrito
///
/// # Retorna
/// * `Ok(())` se o token foi recuperado com sucesso
/// * `Err(io::Error)` se a API não estiver implementada
pub fn XStoreGetAccessToken(output: *mut std::ffi::c_char) -> Result<(), std::io::Error> {
    // Stub: explicit failure
    Err(std::io::Error::new(
        std::io::ErrorKind::Unsupported,
        "Função XStoreGetAccessToken não implementada. Portabilidade pendente da Fase 5/6.".to_string(),
    ))
}

/// Get the license state for an item.
/// Gets the license state for a specific item in the store.
///
/// # Parâmetros
/// * `output` - Ponteiro onde o estado será escrito
///
/// # Retorna
/// * `Ok(())` se o estado foi recuperado com sucesso
/// * `Err(io::Error)` se a API não estiver implementada
pub fn XStoreGetLicenseState(output: *mut std::ffi::c_char) -> Result<(), std::io::Error> {
    // Stub: explicit failure
    Err(std::io::Error::new(
        std::io::ErrorKind::Unsupported,
        "Função XStoreGetLicenseState não implementada. Portabilidade pendente da Fase 5/6.".to_string(),
    ))
}

/// finalize the Xbox Store context.
/// Called once during shutdown to finalize the store.
///
/// # Retorna
/// * `Ok(())` se a finalização foi bem-sucedida
/// * `Err(io::Error)` se falhar
pub fn XStoreFinalize() -> Result<(), std::io::Error> {
    // Stub: explicit failure
    Err(std::io::Error::new(
        std::io::ErrorKind::Unsupported,
        "Função XStoreFinalize não implementada. Portabilidade pendente da Fase 5/6.".to_string(),
    ))
}


// Default implementation placeholder - indicates API portability not yet complete

