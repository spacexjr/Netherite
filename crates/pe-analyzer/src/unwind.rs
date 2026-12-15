//! Bounds-checked parser for the Windows x64 exception directory.
//!
//! Decodes RUNTIME_FUNCTION and UNWIND_INFO metadata. It intentionally does
//! not execute unwind opcodes or language-specific exception handlers.

const RUNTIME_FUNCTION_SIZE: usize = 12;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeFunction {
    pub begin_address: u32,
    pub end_address: u32,
    pub unwind_info_rva: u32,
    pub unwind_info: UnwindInfo,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnwindInfo {
    pub version: u8,
    pub flags: u8,
    pub prolog_size: u8,
    pub code_count: u8,
    pub frame_register: u8,
    pub frame_offset: u8,
    /// Raw 16-bit slots, including operand slots used by multi-slot opcodes.
    pub codes: Vec<u16>,
    /// RVA of the language-specific handler when EHANDLER/UHANDLER is set.
    pub handler_rva: Option<u32>,
    pub chained_function: Option<ChainedRuntimeFunction>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChainedRuntimeFunction {
    pub begin_address: u32,
    pub end_address: u32,
    pub unwind_info_rva: u32,
}

fn u16_at(bytes: &[u8], offset: usize, what: &str) -> Result<u16, String> {
    let end = offset
        .checked_add(2)
        .ok_or_else(|| format!("{what}: offset overflow"))?;
    let b = bytes
        .get(offset..end)
        .ok_or_else(|| format!("{what}: truncated at {offset:#x}"))?;
    Ok(u16::from_le_bytes([b[0], b[1]]))
}

fn u32_at(bytes: &[u8], offset: usize, what: &str) -> Result<u32, String> {
    let end = offset
        .checked_add(4)
        .ok_or_else(|| format!("{what}: offset overflow"))?;
    let b = bytes
        .get(offset..end)
        .ok_or_else(|| format!("{what}: truncated at {offset:#x}"))?;
    Ok(u32::from_le_bytes(
        b.try_into().expect("four-byte slice"),
    ))
}

fn offset_for<F>(rva: u32, map: &F, what: &str) -> Result<usize, String>
where
    F: Fn(u32) -> Option<usize>,
{
    map(rva).ok_or_else(|| format!("{what} RVA {rva:#x} is not backed by file data"))
}

/// Require the complete RVA range to be file-backed and contiguous in the file.
/// Checking the last byte catches records that begin in a section but run into
/// an unmapped/virtual-only tail or another non-contiguous raw region.
fn validate_mapped_range<F>(
    bytes: &[u8],
    rva: u32,
    offset: usize,
    len: usize,
    map: &F,
    what: &str,
) -> Result<(), String>
where
    F: Fn(u32) -> Option<usize>,
{
    if len == 0 {
        return Ok(());
    }
    let file_end = offset
        .checked_add(len)
        .ok_or_else(|| format!("{what}: file range overflow"))?;
    if file_end > bytes.len() {
        return Err(format!("{what}: range extends past end of file"));
    }
    let last_delta = u32::try_from(len - 1)
        .map_err(|_| format!("{what}: RVA range is too large"))?;
    let last_rva = rva
        .checked_add(last_delta)
        .ok_or_else(|| format!("{what}: RVA range overflow"))?;
    let expected_last = file_end - 1;
    if map(last_rva) != Some(expected_last) {
        return Err(format!(
            "{what}: complete RVA range {rva:#x}..={last_rva:#x} is not backed by contiguous file data"
        ));
    }
    Ok(())
}

fn parse_unwind_info<F>(bytes: &[u8], rva: u32, map: &F) -> Result<UnwindInfo, String>
where
    F: Fn(u32) -> Option<usize>,
{
    let off = offset_for(rva, map, "UNWIND_INFO")?;
    validate_mapped_range(bytes, rva, off, 4, map, "UNWIND_INFO header")?;

    let header = bytes[off];
    let version = header & 0x07;
    let flags = header >> 3;
    if !matches!(version, 1 | 2) {
        return Err(format!(
            "unsupported UNWIND_INFO version {version} at {rva:#x}"
        ));
    }
    // EHANDLER and UHANDLER are mutually exclusive. CHAININFO cannot coexist
    // with either handler flag, and no other flag bits are defined.
    if flags & !0x07 != 0 || flags & 0x03 == 0x03 || (flags & 0x04 != 0 && flags & 0x03 != 0) {
        return Err(format!(
            "invalid UNWIND_INFO flags {flags:#x} at {rva:#x}"
        ));
    }

    let prolog_size = bytes[off + 1];
    let code_count = bytes[off + 2];
    let frame = bytes[off + 3];
    let frame_register = frame & 0x0f;
    let frame_offset = frame >> 4;
    if frame_register == 0 && frame_offset != 0 {
        return Err(format!(
            "UNWIND_INFO has frame offset without a frame register at {rva:#x}"
        ));
    }

    let code_bytes_len = usize::from(code_count)
        .checked_mul(2)
        .ok_or_else(|| "UNWIND_INFO code size overflow".to_string())?;
    let code_start = off
        .checked_add(4)
        .ok_or_else(|| "UNWIND_INFO offset overflow".to_string())?;
    let code_end = code_start
        .checked_add(code_bytes_len)
        .ok_or_else(|| "UNWIND_INFO range overflow".to_string())?;
    let raw = bytes
        .get(code_start..code_end)
        .ok_or_else(|| format!("truncated UNWIND_INFO codes at {rva:#x}"))?;
    let codes = raw
        .chunks_exact(2)
        .map(|b| u16::from_le_bytes([b[0], b[1]]))
        .collect();

    let aligned_count = (usize::from(code_count) + 1) & !1;
    let trailer_delta = 4usize
        .checked_add(aligned_count * 2)
        .ok_or_else(|| "UNWIND_INFO trailer offset overflow".to_string())?;
    let trailer_rva = rva
        .checked_add(
            u32::try_from(trailer_delta)
                .map_err(|_| "UNWIND_INFO trailer RVA overflow".to_string())?,
        )
        .ok_or_else(|| "UNWIND_INFO trailer RVA overflow".to_string())?;
    let trailer = off
        .checked_add(trailer_delta)
        .ok_or_else(|| "UNWIND_INFO trailer offset overflow".to_string())?;

    let trailer_len = if flags & 0x03 != 0 {
        4
    } else if flags & 0x04 != 0 {
        RUNTIME_FUNCTION_SIZE
    } else {
        0
    };
    let total_len = trailer_delta
        .checked_add(trailer_len)
        .ok_or_else(|| "UNWIND_INFO total size overflow".to_string())?;
    validate_mapped_range(bytes, rva, off, total_len, map, "UNWIND_INFO")?;

    let handler_rva = if flags & 0x03 != 0 {
        let handler = u32_at(bytes, trailer, "UNWIND_INFO handler")?;
        if handler == 0 {
            return Err(format!("zero UNWIND_INFO handler RVA at {rva:#x}"));
        }
        Some(handler)
    } else {
        None
    };

    let chained_function = if flags & 0x04 != 0 {
        let chain = ChainedRuntimeFunction {
            begin_address: u32_at(bytes, trailer, "chained BeginAddress")?,
            end_address: u32_at(bytes, trailer + 4, "chained EndAddress")?,
            unwind_info_rva: u32_at(bytes, trailer + 8, "chained UnwindInfoAddress")?,
        };
        if chain.begin_address >= chain.end_address || chain.unwind_info_rva == 0 {
            return Err(format!("invalid chained RUNTIME_FUNCTION at {rva:#x}"));
        }
        Some(chain)
    } else {
        None
    };

    // Keep the computed trailer RVA in the validation path so overflow is
    // checked even for records without a trailer.
    let _ = trailer_rva;

    Ok(UnwindInfo {
        version,
        flags,
        prolog_size,
        code_count,
        frame_register,
        frame_offset,
        codes,
        handler_rva,
        chained_function,
    })
}

/// Parse a PE32+ exception directory. RVAs must resolve to file-backed bytes.
pub fn parse_exception_directory<F>(
    bytes: &[u8],
    directory_rva: u32,
    directory_size: u32,
    rva_to_offset: &F,
) -> Result<Vec<RuntimeFunction>, String>
where
    F: Fn(u32) -> Option<usize>,
{
    if directory_size as usize % RUNTIME_FUNCTION_SIZE != 0 {
        return Err(format!(
            "exception directory size {directory_size:#x} is not a multiple of 12"
        ));
    }
    let table = offset_for(directory_rva, rva_to_offset, "exception directory")?;
    let size = directory_size as usize;
    validate_mapped_range(
        bytes,
        directory_rva,
        table,
        size,
        rva_to_offset,
        "exception directory",
    )?;

    let count = size / RUNTIME_FUNCTION_SIZE;
    let mut out = Vec::with_capacity(count);
    let mut last_begin = 0;
    for i in 0..count {
        let at = table + i * RUNTIME_FUNCTION_SIZE;
        let begin_address = u32_at(bytes, at, "RUNTIME_FUNCTION.BeginAddress")?;
        let end_address = u32_at(bytes, at + 4, "RUNTIME_FUNCTION.EndAddress")?;
        let unwind_info_rva = u32_at(bytes, at + 8, "RUNTIME_FUNCTION.UnwindInfoAddress")?;
        if begin_address >= end_address || unwind_info_rva == 0 {
            return Err(format!(
                "invalid RUNTIME_FUNCTION entry {i}: [{begin_address:#x}, {end_address:#x}), unwind {unwind_info_rva:#x}"
            ));
        }
        if i != 0 && begin_address < last_begin {
            return Err(format!(
                "RUNTIME_FUNCTION table is not sorted at entry {i}"
            ));
        }
        last_begin = begin_address;
        let unwind_info = parse_unwind_info(bytes, unwind_info_rva, rva_to_offset)?;
        out.push(RuntimeFunction {
            begin_address,
            end_address,
            unwind_info_rva,
            unwind_info,
        });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn identity_map(base_rva: u32, base_offset: usize) -> impl Fn(u32) -> Option<usize> {
        move |rva| {
            rva.checked_sub(base_rva)
                .and_then(|delta| base_offset.checked_add(delta as usize))
        }
    }

    #[test]
    fn parses_handler_and_chained_records() {
        let mut b = vec![0u8; 128];
        // UNWIND_INFO at offset 0: version 1, EHANDLER, zero codes.
        b[0] = 1 | (1 << 3);
        b[4..8].copy_from_slice(&0x40u32.to_le_bytes());
        let map = |rva: u32| match rva {
            0x1000..=0x107f => Some((rva - 0x1000) as usize),
            _ => None,
        };
        let parsed = parse_unwind_info(&b, 0x1000, &map).unwrap();
        assert_eq!(parsed.handler_rva, Some(0x40));

        // Chained info has a 12-byte RUNTIME_FUNCTION trailer.
        b[0] = 1 | (4 << 3);
        b[4..8].fill(0);
        b[4..8].copy_from_slice(&0x1100u32.to_le_bytes());
        b[8..12].copy_from_slice(&0x1200u32.to_le_bytes());
        b[12..16].copy_from_slice(&0x1040u32.to_le_bytes());
        let parsed = parse_unwind_info(&b, 0x1000, &map).unwrap();
        assert_eq!(parsed.chained_function.unwrap().end_address, 0x1200);
    }

    #[test]
    fn rejects_handler_and_unwind_ranges_truncated_by_mapping() {
        let mut b = vec![0u8; 32];
        b[0] = 1 | (1 << 3);
        b[4..8].copy_from_slice(&0x40u32.to_le_bytes());
        // Header and handler are present in the byte slice, but the mapping
        // ends before the final byte of the handler trailer.
        let map = |rva: u32| match rva {
            0x1000..=0x1006 => Some((rva - 0x1000) as usize),
            _ => None,
        };
        assert!(parse_unwind_info(&b, 0x1000, &map)
            .unwrap_err()
            .contains("contiguous file data"));
    }

    #[test]
    fn rejects_invalid_flags_and_frame_encoding() {
        let mut b = vec![0u8; 32];
        let map = identity_map(0x1000, 0);
        b[0] = 1 | (3 << 3); // EHANDLER | UHANDLER
        assert!(parse_unwind_info(&b, 0x1000, &map)
            .unwrap_err()
            .contains("invalid UNWIND_INFO flags"));

        b[0] = 1;
        b[3] = 0x10; // frame offset without frame register
        assert!(parse_unwind_info(&b, 0x1000, &map)
            .unwrap_err()
            .contains("frame offset without"));
    }

    #[test]
    fn rejects_exception_table_crossing_unmapped_range() {
        let mut b = vec![0u8; 32];
        let map = |rva: u32| match rva {
            0x2000..=0x2007 => Some((rva - 0x2000) as usize),
            0x2008..=0x200b => Some(16 + (rva - 0x2008) as usize),
            _ => None,
        };
        assert!(parse_exception_directory(&b, 0x2000, 12, &map)
            .unwrap_err()
            .contains("contiguous file data"));
    }

    #[test]
    fn rejects_unsorted_and_invalid_runtime_function_entries() {
        let mut b = vec![0u8; 64];
        // Two entries; the second starts before the first.
        b[0..4].copy_from_slice(&0x200u32.to_le_bytes());
        b[4..8].copy_from_slice(&0x300u32.to_le_bytes());
        b[8..12].copy_from_slice(&0x1040u32.to_le_bytes());
        b[12..16].copy_from_slice(&0x100u32.to_le_bytes());
        b[16..20].copy_from_slice(&0x180u32.to_le_bytes());
        b[20..24].copy_from_slice(&0x1040u32.to_le_bytes());
        b[32] = 1; // valid version-1 UNWIND_INFO for the first entry
        let map = |rva: u32| match rva {
            0x1000..=0x103f => Some((rva - 0x1000) as usize),
            0x1040..=0x107f => Some(32 + (rva - 0x1040) as usize),
            _ => None,
        };
        assert!(parse_exception_directory(&b, 0x1000, 24, &map)
            .unwrap_err()
            .contains("not sorted"));
    }
}
