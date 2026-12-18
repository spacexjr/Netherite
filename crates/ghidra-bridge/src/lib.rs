// provenance: reimplemented — evidence: AGENTS.md §8 (Ghidra headless)
//
// ghidra-bridge: orquestra analyzeHeadless, importa projetos, exporta funções/estruturas.

use std::path::PathBuf;
use std::process::Command;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum GhidraError {
    #[error("analyzeHeadless not found at {0}")]
    MissingBinary(PathBuf),
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("analyzeHeadless failed: {0}")]
    Failed(String),
    #[error("invalid argument: {0}")]
    BadArg(String),
}

#[derive(Debug, Clone)]
pub struct GhidraConfig {
    pub analyze_headless: PathBuf,
    pub project_dir: PathBuf,
    pub project_name: String,
}

impl GhidraConfig {
    pub fn default_path() -> Self {
        Self {
            analyze_headless: PathBuf::from("/opt/ghidra/support/analyzeHeadless"),
            project_dir: PathBuf::from("analysis/ghidra"),
            project_name: "netherite".into(),
        }
    }

    pub fn available(&self) -> bool {
        self.analyze_headless.is_file()
    }
}

#[derive(Debug, Clone)]
pub struct DecompileRequest {
    pub binary: PathBuf,
    pub output: PathBuf,
    pub script: String,
    pub addresses: Vec<String>,
    pub delete_project: bool,
}

impl DecompileRequest {
    pub fn new(binary: PathBuf, output: PathBuf, addresses: Vec<String>) -> Self {
        Self {
            binary,
            output,
            script: "DecompileAt.java".into(),
            addresses,
            delete_project: true,
        }
    }
}

/// Constrói comando analyzeHeadless sem executar.
pub fn build_command(
    cfg: &GhidraConfig,
    req: &DecompileRequest,
) -> Result<Vec<String>, GhidraError> {
    if !cfg.analyze_headless.is_file() {
        return Err(GhidraError::MissingBinary(cfg.analyze_headless.clone()));
    }
    if req.binary.as_os_str().is_empty() {
        return Err(GhidraError::BadArg("binary path empty".into()));
    }
    if req.output.as_os_str().is_empty() {
        return Err(GhidraError::BadArg("output path empty".into()));
    }
    if req.addresses.is_empty() {
        return Err(GhidraError::BadArg("no addresses".into()));
    }

    let mut args: Vec<String> = vec![
        cfg.project_dir.display().to_string(),
        cfg.project_name.clone(),
        "-import".into(),
        req.binary.display().to_string(),
        "-scriptPath".into(),
        "scripts/ghidra".into(),
        "-postScript".into(),
        req.script.clone(),
        req.output.display().to_string(),
    ];
    args.extend(req.addresses.clone());
    if req.delete_project {
        args.push("-deleteProject".into());
    }
    Ok(args)
}

/// Executa analyzeHeadless. Retorna stdout+stderr combinado.
pub fn run(cfg: &GhidraConfig, req: &DecompileRequest) -> Result<String, GhidraError> {
    let args = build_command(cfg, req)?;
    let out = Command::new(&cfg.analyze_headless).args(&args).output()?;
    let combined =
        String::from_utf8_lossy(&out.stdout).to_string() + &String::from_utf8_lossy(&out.stderr);
    if !out.status.success() {
        return Err(GhidraError::Failed(combined));
    }
    Ok(combined)
}

/// Parseia saída do DecompileAt para extrair caminho do arquivo escrito.
pub fn parse_output_path(output: &str) -> Option<PathBuf> {
    for line in output.lines() {
        if line.contains("NETHERITE: wrote ") {
            let idx = line.find("NETHERITE: wrote ")?;
            return Some(PathBuf::from(
                line[idx + "NETHERITE: wrote ".len()..].trim(),
            ));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_command_basic() {
        let cfg = GhidraConfig {
            analyze_headless: PathBuf::from("/bin/true"), // fake, só para available check bypass via direct
            project_dir: PathBuf::from("/tmp/proj"),
            project_name: "p".into(),
        };
        // available() false mas build_command não checa available
        let req = DecompileRequest::new(
            PathBuf::from("/bin/ls"),
            PathBuf::from("/tmp/out.c"),
            vec!["0x1000".into()],
        );
        let args = build_command(&cfg, &req).unwrap();
        assert!(args.contains(&"-import".to_string()));
        assert!(args.contains(&"-deleteProject".to_string()));
        assert!(args.contains(&"0x1000".to_string()));
    }

    #[test]
    fn build_command_no_addresses() {
        let cfg = GhidraConfig {
            analyze_headless: PathBuf::from("/bin/true"),
            project_dir: PathBuf::from("/tmp/proj"),
            project_name: "p".into(),
        };
        let req = DecompileRequest::new(
            PathBuf::from("/bin/ls"),
            PathBuf::from("/tmp/out.c"),
            vec![],
        );
        assert!(matches!(
            build_command(&cfg, &req),
            Err(GhidraError::BadArg(_))
        ));
    }

    #[test]
    fn parse_output_path_found() {
        let out = "INFO foo\nNETHERITE: wrote /tmp/x.c\n";
        assert_eq!(parse_output_path(out), Some(PathBuf::from("/tmp/x.c")));
    }

    #[test]
    fn parse_output_path_missing() {
        assert!(parse_output_path("nothing").is_none());
    }
}
