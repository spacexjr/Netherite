// provenance: reimplemented — evidence: AGENTS.md §3 (elf-builder), ELF System V ABI
//
// elf-builder: link final do ELF64, rpath, versionamento de .so.

use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ElfBuildError {
    #[error("missing output path")]
    MissingOutput,
    #[error("invalid rpath entry: {0}")]
    BadRpath(String),
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ElfKind {
    Executable,
    SharedObject,
}

#[derive(Debug, Clone)]
pub struct LinkInput {
    pub objects: Vec<PathBuf>,
    pub libraries: Vec<String>,
    pub library_paths: Vec<PathBuf>,
    pub output: PathBuf,
    pub kind: ElfKind,
    pub soname: Option<String>,
    pub rpath: Vec<String>,
    pub entry: Option<String>,
}

impl LinkInput {
    pub fn new(output: PathBuf, kind: ElfKind) -> Self {
        Self {
            objects: Vec::new(),
            libraries: Vec::new(),
            library_paths: Vec::new(),
            output,
            kind,
            soname: None,
            rpath: Vec::new(),
            entry: None,
        }
    }
}

/// Valida rpath: não pode conter espaços ou caracteres de controle; $ORIGIN permitido.
pub fn validate_rpath(entry: &str) -> Result<(), ElfBuildError> {
    if entry.is_empty() {
        return Err(ElfBuildError::BadRpath("empty".into()));
    }
    if entry.chars().any(|c| c.is_control() || c == ' ') {
        return Err(ElfBuildError::BadRpath(entry.into()));
    }
    Ok(())
}

/// Gera argumentos de link para clang/gcc.
pub fn link_args(input: &LinkInput) -> Result<Vec<String>, ElfBuildError> {
    if input.output.as_os_str().is_empty() {
        return Err(ElfBuildError::MissingOutput);
    }
    for r in &input.rpath {
        validate_rpath(r)?;
    }

    let mut args: Vec<String> = Vec::new();
    match input.kind {
        ElfKind::Executable => {
            args.push("-pie".into());
        }
        ElfKind::SharedObject => {
            args.push("-shared".into());
        }
    }
    args.push("-o".into());
    args.push(input.output.display().to_string());

    for obj in &input.objects {
        args.push(obj.display().to_string());
    }

    for lp in &input.library_paths {
        args.push(format!("-L{}", lp.display()));
    }

    if let Some(soname) = &input.soname {
        args.push(format!("-Wl,-soname,{}", soname));
    }

    if !input.rpath.is_empty() {
        let joined = input.rpath.join(":");
        args.push(format!("-Wl,-rpath,{}", joined));
    }

    for lib in &input.libraries {
        args.push(format!("-l{}", lib));
    }

    if let Some(entry) = &input.entry {
        args.push(format!("-Wl,-e,{}", entry));
    }

    // Sempre adicionar rpath $ORIGIN para libs adjacentes (instalação aditiva).
    if !input.rpath.iter().any(|r| r.contains("$ORIGIN")) {
        args.push("-Wl,-rpath,$ORIGIN".into());
    }

    Ok(args)
}

/// Verifica se um arquivo ELF é ELF64 little-endian.
pub fn is_elf64_le(bytes: &[u8]) -> bool {
    bytes.len() >= 6
        && bytes[0] == 0x7f
        && bytes[1] == b'E'
        && bytes[2] == b'L'
        && bytes[3] == b'F'
        && bytes[4] == 2 // ELF64
        && bytes[5] == 1 // little endian
}

/// Extrai soname de um ELF (lê .dynamic). Retorna None se não encontrado.
pub fn read_soname(bytes: &[u8]) -> Option<String> {
    // Implementação mínima: procura string "libnetherite_" no .dynstr.
    // Para uso real, usar readelf/elf parser. Aqui apenas sanity.
    let needle = b"libnetherite_";
    if let Some(pos) = bytes.windows(needle.len()).position(|w| w == needle) {
        // lê até NUL
        let mut end = pos;
        while end < bytes.len() && bytes[end] != 0 {
            end += 1;
        }
        return String::from_utf8(bytes[pos..end].to_vec()).ok();
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validate_rpath_ok() {
        assert!(validate_rpath("$ORIGIN").is_ok());
        assert!(validate_rpath("/usr/lib").is_ok());
    }

    #[test]
    fn validate_rpath_bad() {
        assert!(validate_rpath("").is_err());
        assert!(validate_rpath("a b").is_err());
    }

    #[test]
    fn link_args_executable() {
        let mut input = LinkInput::new(PathBuf::from("out"), ElfKind::Executable);
        input.objects.push(PathBuf::from("a.o"));
        input.libraries.push("c".into());
        input.rpath.push("$ORIGIN".into());
        let args = link_args(&input).unwrap();
        assert!(args.contains(&"-pie".to_string()));
        assert!(args.contains(&"-o".to_string()));
        assert!(args.iter().any(|a| a.contains("-rpath,$ORIGIN")));
        assert!(args.iter().any(|a| a == "-lc"));
    }

    #[test]
    fn link_args_shared() {
        let mut input = LinkInput::new(PathBuf::from("libfoo.so"), ElfKind::SharedObject);
        input.soname = Some("libfoo.so.1".into());
        let args = link_args(&input).unwrap();
        assert!(args.contains(&"-shared".to_string()));
        assert!(args.iter().any(|a| a.contains("-soname,libfoo.so.1")));
        // $ORIGIN adicionado automaticamente
        assert!(args.iter().any(|a| a.contains("$ORIGIN")));
    }

    #[test]
    fn missing_output() {
        let input = LinkInput::new(PathBuf::new(), ElfKind::Executable);
        assert!(matches!(
            link_args(&input),
            Err(ElfBuildError::MissingOutput)
        ));
    }

    #[test]
    fn is_elf64_le_magic() {
        let bytes = [0x7f, b'E', b'L', b'F', 2, 1, 0, 0];
        assert!(is_elf64_le(&bytes));
        let bad = [0x7f, b'E', b'L', b'F', 1, 1];
        assert!(!is_elf64_le(&bad));
    }
}
