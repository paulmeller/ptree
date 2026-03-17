# Plan: Add Agent Panel for Claude Code / OpenCode CLI

## Overview
Add a third panel (`Agent`) to ptree that embeds an interactive terminal running either Claude Code (`claude`) or OpenCode (`opencode`) CLI from the current working directory. The panel is toggled via a keybinding and takes over the file panel area (or full main area) while active.

## Architecture Approach

Use the `portable-pty` crate to spawn a PTY subprocess and the `vt100` crate to parse its terminal output into a renderable screen buffer. This gives us a fully interactive embedded terminal within the ratatui TUI.

When the Agent panel is active, all keyboard input (except the escape/toggle key) is forwarded directly to the PTY subprocess. The PTY output is read on a background thread, parsed through `vt100`, and the resulting screen state is rendered as a ratatui widget.

---

## Step-by-step Plan

### Step 1: Add dependencies
**File: `Cargo.toml`**
- Add `portable-pty = "0.9"` — cross-platform PTY spawning
- Add `vt100 = "0.15"` — terminal state parsing (ANSI escape code handling)

### Step 2: Add `Agent` variant to `Panel` enum
**File: `src/tui/state/mod.rs`**
- Add `Agent` to the `Panel` enum
- Add agent-related state fields to `AppState`:
  - `agent_pty`: `Option<AgentPty>` — holds the PTY master, child process, and vt100 parser
  - `agent_command`: `AgentCommand` enum (`ClaudeCode` | `OpenCode`) for which CLI to launch
- Update `SwitchPanel` logic to cycle: `Tree → FileList → Agent → Tree`

### Step 3: Create the Agent PTY module
**New file: `src/tui/agent.rs`**
- Define `AgentCommand` enum with methods to resolve the CLI binary path (`claude` or `opencode`)
- Define `AgentPty` struct holding:
  - `master: Box<dyn portable_pty::MasterPty>` — for writing input
  - `parser: vt100::Parser` — for parsing output into screen state
  - `child: Box<dyn portable_pty::Child>` — the subprocess
  - `reader_active: bool` — whether the background reader thread is running
- `AgentPty::spawn(cmd: &AgentCommand, cwd: &Path, size: (u16, u16))` — spawns the PTY process
- `AgentPty::write_input(&mut self, bytes: &[u8])` — forwards keystrokes to the PTY
- `AgentPty::resize(&mut self, cols: u16, rows: u16)` — notifies PTY of terminal resize
- `AgentPty::screen(&self) -> &vt100::Screen` — returns current parsed screen for rendering

### Step 4: Add background PTY reader thread
**File: `src/tui/agent.rs`** (continued) and **`src/tui/app.rs`**
- Add `Event::AgentOutput(Vec<u8>)` variant to `src/tui/event.rs`
- When agent is spawned, start a background thread that reads from the PTY master's reader and sends `Event::AgentOutput` chunks to the main event channel
- In the event loop (`event_loop.rs`), handle `Event::AgentOutput` by feeding bytes into `AgentPty.parser` and triggering a re-render

### Step 5: Add Agent panel rendering widget
**New file: `src/tui/widgets/agent_widget.rs`**
- `AgentWidget` implements `ratatui::widgets::Widget`
- Reads from `vt100::Screen`:
  - Iterates rows/cols of the screen
  - Converts each `vt100::Cell` into a ratatui `Cell` with appropriate foreground/background colors and modifiers (bold, italic, underline, etc.)
  - Maps vt100 colors → ratatui colors
- Register in `src/tui/widgets/mod.rs`

### Step 6: Add Agent panel component
**New file: `src/tui/components/agent_panel.rs`**
- `AgentPanel` struct with reference to `AppState` and `Theme`
- Renders a border/header showing the active agent command name ("Claude Code" or "OpenCode")
- Renders the `AgentWidget` inside the content area
- Shows a "not running" placeholder if `agent_pty` is `None`
- Register in `src/tui/components/mod.rs`

### Step 7: Integrate into the render pipeline
**File: `src/tui/render.rs`**
- In `render_modern()`:
  - When `active_panel == Panel::Agent`, replace the file panel area (right 70%) with the agent panel
  - Tree panel remains visible on the left for context
- In `render_classic()`:
  - When `active_panel == Panel::Agent`, replace the file list area (lower half) with the agent panel

### Step 8: Add input handling for Agent panel
**File: `src/tui/input/mod.rs`**
- Add `Panel::Agent` match arm in `handle_key_event()`:
  - `Escape` → switch back to Tree panel and keep agent running in background
  - `Ctrl+C` → forward to PTY (not quit app), or double-press to quit
  - All other keys → produce new `UiAction::AgentInput { key }` action
- Global keybinding: `F3` or `Ctrl+A` → `UiAction::ToggleAgent` to open/focus the agent panel

### Step 9: Add new UiAction variants and event loop handling
**File: `src/tui/action.rs`**
- Add `ToggleAgent` — opens agent panel (spawns PTY if needed)
- Add `AgentInput { key: KeyEvent }` — forwards a keystroke to the agent PTY

**File: `src/tui/event_loop.rs`**
- Handle `UiAction::ToggleAgent`:
  - If no agent running: spawn PTY via `AgentPty::spawn()`, start reader thread, set `active_panel = Agent`
  - If agent running: toggle focus to/from Agent panel
- Handle `UiAction::AgentInput`:
  - Convert `KeyEvent` → byte sequence (handle special keys: Enter, arrows, Ctrl+X, etc.)
  - Write to `AgentPty.write_input()`
- Handle `Event::AgentOutput`:
  - Feed bytes into `state.agent_pty.parser`
- Handle terminal resize: also call `agent_pty.resize()` if active

### Step 10: Add config option for agent command
**File: `src/config.rs`**
- Add `AgentConfig` struct:
  ```rust
  pub struct AgentConfig {
      pub command: AgentCommand,  // default: ClaudeCode
  }
  ```
- Add `agent: AgentConfig` field to `Config`
- `AgentCommand` enum: `ClaudeCode`, `OpenCode` with serde rename to `"claude"`, `"opencode"`

### Step 11: Update command bar
**File: `src/tui/components/command_bar.rs`**
- Add `Panel::Agent` match arm showing agent-specific keybindings:
  - `Esc:Back`, `F3:Agent`, etc.
- Update Tree/FileList command bars to show `F3:Agent` hint

### Step 12: Cleanup on exit
**File: `src/tui/event_loop.rs`** and **`src/tui/agent.rs`**
- When the app quits, kill the agent child process if still running
- Drop the PTY master to close the connection
- Add `AgentPty::shutdown()` method

---

## Key Design Decisions

1. **PTY + vt100 approach** — This is the standard way to embed a terminal in a TUI. It handles all ANSI escape codes, cursor positioning, colors, and scrollback correctly. Both Claude Code and OpenCode use rich terminal output that requires full terminal emulation.

2. **Agent stays alive when unfocused** — Switching away from the agent panel doesn't kill the process. The user can toggle back to see the ongoing session. This is important for long-running AI coding sessions.

3. **F3 keybinding** — Follows the XTreeGold tradition of function keys. F1 (help), F2 (layout) are taken; F3 is the natural next choice. Also supports `Ctrl+A` as an alternative.

4. **Replaces file panel area** — The agent panel takes over the file panel's space rather than creating a new split. This keeps the tree visible for context while giving the agent maximum screen real estate.

5. **Configurable CLI** — Users can choose between `claude` and `opencode` in their config.toml via `[agent] command = "claude"` or `command = "opencode"`.

---

## Files Modified (existing)
- `Cargo.toml` — new dependencies
- `src/config.rs` — AgentConfig, AgentCommand
- `src/tui/state/mod.rs` — Panel::Agent, agent state fields
- `src/tui/event.rs` — Event::AgentOutput
- `src/tui/action.rs` — ToggleAgent, AgentInput
- `src/tui/input/mod.rs` — agent key handling, F3 global binding
- `src/tui/event_loop.rs` — agent action processing, PTY lifecycle
- `src/tui/render.rs` — agent panel rendering in both layouts
- `src/tui/components/command_bar.rs` — agent hints
- `src/tui/components/mod.rs` — register agent_panel
- `src/tui/widgets/mod.rs` — register agent_widget

## Files Created (new)
- `src/tui/agent.rs` — AgentPty, AgentCommand, PTY management
- `src/tui/widgets/agent_widget.rs` — vt100 screen → ratatui rendering
- `src/tui/components/agent_panel.rs` — agent panel component
