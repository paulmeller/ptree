use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("failed to read directory {path}: {source}")]
    ReadDir {
        path: PathBuf,
        source: std::io::Error,
    },

    #[error("permission denied: {0}")]
    PermissionDenied(PathBuf),

    #[error("symlink cycle detected at {0}")]
    SymlinkCycle(PathBuf),

    #[error("broken symlink at {0}")]
    BrokenSymlink(PathBuf),

    #[error("config error: {0}")]
    Config(String),

    #[error("terminal too small: need at least {min_cols}x{min_rows}, got {cols}x{rows}")]
    TerminalTooSmall {
        cols: u16,
        rows: u16,
        min_cols: u16,
        min_rows: u16,
    },
}

pub type Result<T> = std::result::Result<T, Error>;
