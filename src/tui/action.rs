/// UI-level actions produced by input handling
#[derive(Debug, Clone)]
pub enum UiAction {
    /// Quit the application
    Quit,

    // Tree navigation
    TreeUp,
    TreeDown,
    TreeHome,
    TreeEnd,
    TreePageUp,
    TreePageDown,
    TreeToggle,
    TreeExpand,
    TreeCollapse,
    TreeClick {
        row: u16,
    },
    TreeScroll {
        delta: i16,
    },

    // Panel switching
    SwitchPanel,

    // File panel navigation
    FileUp,
    FileDown,
    FileHome,
    FileEnd,
    FilePageUp,
    FilePageDown,
    FileClick {
        row: u16,
    },
    FileScroll {
        delta: i16,
    },

    // Sorting
    SortByName,
    SortBySize,
    SortByDate,
    SortByExtension,
    ToggleSortDirection,
    ToggleDirsFirst,

    // Tagging
    TagCurrent,
    TagAll,
    UntagAll,
    InvertTags,

    // Other
    LogBranch,
    Refresh,
    ToggleHidden,
    ToggleLayout,
    None,

    // Agent panel
    ToggleAgent,
    AgentInput { key: crossterm::event::KeyEvent },
}
