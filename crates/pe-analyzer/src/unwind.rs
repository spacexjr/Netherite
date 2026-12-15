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
    let end = offset.checked_add(2).ok_or_else(|| format!("{what}: offset overflow"))?;
    let b = bytes.get(offset..end).ok_or_else(|| format!("{what}: truncated at {offset:#x}"))?;
    Ok(u16::from_le_bytes([b[0], b[1]]))
}

fn u32_at(bytes: &[u8], offset: usize, what: &str) -> Result<u32, String> {
    let end = offset.checked_add(4).ok_or_else(|| format!("{what}: offset overflow"))?;
    let b = bytes.get(offset..end).ok_or_else(|| format!("{what}: truncated at {offset:#x}"))?;
    Ok(u32::from_le_bytes(b.try_into().expect("four-byte slice")))
}

fn offset_for<F>(rva: u32, map: &F, what: &str) -> Result<usize, String>
where F: Fn(u32) -> Option<usize> {
    map(rva).ok_or_else(|| format!("{what} RVA {rva:#x} is not backed by file data"))
}

fn parse_unwind_info<F>(bytes: &[u8], rva: u32, map: &F) -> Result<UnwindInfo, String>
where F: Fn(u32) -> Option<usize> {
    let off = offset_for(rva, map, "UNWIND_INFO")?;
    let header = *bytes.get(off).ok_or_else(|| "truncated UNWIND_INFO header".to_string())?;
    let version = header & 0x07;
    let flags = header >> 3;
    if !matches!(version, 1 | 2) {
        return Err(format!("unsupported UNWIND_INFO version {version} at {rva:#x}"));
    }
    if flags & !0x07 != 0 || (flags & 0x04 != 0 && flags & 0x03 != 0) {
        return Err(format!("invalid UNWIND_INFO flags {flags:#x} at {rva:#x}"));
    }
    let prolog_size = *bytes.get(off + 1).ok_or_else(|| "truncated UNWIND_INFO prolog size".to_string())?;
    let code_count = *bytes.get(off + 2).ok_or_else(|| "truncated UNWIND_INFO code count".to_string())?;
    let frame = *bytes.get(off + 3).ok_or_else(|| "truncated UNWIND_INFO frame register".to_string())?;
    let code_bytes_len = usize::from(code_count).checked_mul(2).ok_or_else(|| "UNWIND_INFO code size overflow".to_string())?;
    let code_start = off.checked_add(4).ok_or_else(|| "UNWIND_INFO offset overflow".to_string())?;
    let code_end = code_start.checked_add(code_bytes_len).ok_or_else(|| "UNWIND_INFO range overflow".to_string())?;
    let raw = bytes.get(code_start..code_end).ok_or_else(|| format!("truncated UNWIND_INFO codes at {rva:#x}"))?;
    let codes = raw.chunks_exact(2).map(|b| u16::from_le_bytes([b[0], b[1]])).collect();
    let aligned_count = (usize::from(code_count) + 1) & !1;
    let trailer = off.checked_add(4 + aligned_count * 2).ok_or_else(|| "UNWIND_INFO trailer overflow".to_string())?;
    let handler_rva = if flags & 0x03 != 0 {
        Some(u32_at(bytes, trailer, "UNWIND_INFO handler")?)
    } else { None };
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
    } else { None };
    Ok(UnwindInfo {
        version, flags, prolog_size, code_count,
        frame_register: frame & 0x0f,
        frame_offset: frame >> 4,
        codes, handler_rva, chained_function,
    })
}

/// Parse a PE32+ exception directory. RVAs must resolve to file-backed bytes.
pub fn parse_exception_directory<F>(
    bytes: &[u8], directory_rva: u32, directory_size: u32, rva_to_offset: &F,
) -> Result<Vec<RuntimeFunction>, String>
where F: Fn(u32) -> Option<usize> {
    if directory_size as usize % RUNTIME_FUNCTION_SIZE != 0 {
        return Err(format!("exception directory size {directory_size:#x} is not a multiple of 12"));
    }
    let table = offset_for(directory_rva, rva_to_offset, "exception directory")?;
    let size = directory_size as usize;
    let end = table.checked_add(size).ok_or_else(|| "exception directory range overflow".to_string())?;
    if end > bytes.len() { return Err("exception directory extends past end of file".into()); }
    let count = size / RUNTIME_FUNCTION_SIZE;
    let mut out = Vec::with_capacity(count);
    let mut last_begin = 0;
    for i in 0..count {
        let at = table + i * RUNTIME_FUNCTION_SIZE;
        let begin_address = u32_at(bytes, at, "RUNTIME_FUNCTION.BeginAddress")?;
        let end_address = u32_at(bytes, at + 4, "RUNTIME_FUNCTION.EndAddress")?;
        let unwind_info_rva = u32_at(bytes, at + 8, "RUNTIME_FUNCTION.UnwindInfoAddress")?;
        if begin_address >= end_address || unwind_info_rva == 0 {
            return Err(format!("invalid RUNTIME_FUNCTION entry {i}: [{begin_address:#x}, {end_address:#x}), unwind {unwind_info_rva:#x}"));
        }
        if i != 0 && begin_address < last_begin {
            return Err(format!("RUNTIME_FUNCTION table is not sorted at entry {i}"));
        }
        last_begin = begin_address;
        let unwind_info = parse_unwind_info(bytes, unwind_info_rva, rva_to_offset)?;
        out.push(RuntimeFunction { begin_address, end_address, unwind_info_rva, unwind_info });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_handler_and_chained_records() {
        let mut b = vec![0u8; 128];
        // UNWIND_INFO at offset 0: version 1, EHANDLER, zero codes.
        b[0] = 1 | (1 << 3);
        b[4..8].copy_from_slice(&0x40u32.to_le_bytes());
        let map = |rva: u32| match rva { 0x1000 => Some(0), 0x1040 => Some(64), _ => None };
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
}
