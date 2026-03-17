use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    #[serde(default = "default_version")]
    pub version: u32,

    #[serde(default)]
    pub display: DisplayConfig,

    #[serde(default)]
    pub behavior: BehaviorConfig,

    #[serde(default)]
    pub theme: ThemeChoice,

    #[serde(default)]
    pub agent: AgentConfig,
}

fn default_version() -> u32 {
    1
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DisplayConfig {
    #[serde(default = "default_true")]
    pub show_hidden: bool,

    #[serde(default = "default_true")]
    pub show_git_status: bool,

    #[serde(default = "default_true")]
    pub unicode_tree: bool,

    #[serde(default = "default_true")]
    pub mouse_support: bool,

    #[serde(default)]
    pub layout: LayoutMode,
}

impl Default for DisplayConfig {
    fn default() -> Self {
        Self {
            show_hidden: true,
            show_git_status: true,
            unicode_tree: true,
            mouse_support: true,
            layout: LayoutMode::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BehaviorConfig {
    #[serde(default = "default_true")]
    pub use_trash: bool,

    #[serde(default = "default_true")]
    pub follow_symlinks: bool,

    #[serde(default = "default_sort_by")]
    pub sort_by: SortField,

    #[serde(default)]
    pub sort_dirs_first: bool,
}

impl Default for BehaviorConfig {
    fn default() -> Self {
        Self {
            use_trash: true,
            follow_symlinks: true,
            sort_by: SortField::Name,
            sort_dirs_first: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SortField {
    Name,
    Size,
    Date,
    Extension,
}

fn default_sort_by() -> SortField {
    SortField::Name
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ThemeChoice {
    Classic,
    #[default]
    Modern,
    HighContrast,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum LayoutMode {
    #[default]
    Classic,
    Modern,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum AgentCommand {
    #[default]
    Claude,
    OpenCode,
}

impl AgentCommand {
    pub fn binary_name(self) -> &'static str {
        match self {
            AgentCommand::Claude => "claude",
            AgentCommand::OpenCode => "opencode",
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            AgentCommand::Claude => "Claude Code",
            AgentCommand::OpenCode => "OpenCode",
        }
    }

    pub fn install_hint(self) -> &'static str {
        match self {
            AgentCommand::Claude => "Install: npm install -g @anthropic-ai/claude-code",
            AgentCommand::OpenCode => "Install: go install github.com/opencode-ai/opencode@latest",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentConfig {
    #[serde(default)]
    pub command: AgentCommand,
}

impl Default for AgentConfig {
    fn default() -> Self {
        Self {
            command: AgentCommand::default(),
        }
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            version: 1,
            display: DisplayConfig::default(),
            behavior: BehaviorConfig::default(),
            theme: ThemeChoice::default(),
            agent: AgentConfig::default(),
        }
    }
}

impl Config {
    pub fn load() -> Self {
        Self::config_path()
            .and_then(|path| {
                if path.exists() {
                    let content = std::fs::read_to_string(&path).ok()?;
                    toml::from_str(&content).ok()
                } else {
                    None
                }
            })
            .unwrap_or_default()
    }

    pub fn config_path() -> Option<PathBuf> {
        dirs::config_dir().map(|d| d.join("ptree").join("config.toml"))
    }
}
