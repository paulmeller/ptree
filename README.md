# ptree

A modern terminal file manager inspired by XTreeGold, built in Rust.

ptree provides a keyboard-driven, dual-panel interface for navigating and managing files — with a classic mode faithful to the original XTree aesthetic and a modern side-by-side layout.

## Install

```bash
cargo install --path .
```

Or build from source:

```bash
cargo build --release
# binary at target/release/ptree
```

## Usage

```bash
ptree           # open current directory
ptree ~/src     # open specific directory
```

## Layouts

**Classic** (default) — directories in the top panel, files in the bottom, stats on the right. Toggle with `F2`.

**Modern** — tree on the left, file list on the right.

## Keybindings

### Navigation

| Key | Action |
|---|---|
| `j` / `↓` | Move down |
| `k` / `↑` | Move up |
| `h` / `←` | Collapse / go to parent |
| `l` / `→` | Expand |
| `Space` / `Enter` | Toggle folder |
| `Home` / `End` | Jump to first / last |
| `PgUp` / `PgDn` | Page up / down |
| `Tab` | Switch panels |

### File Operations

| Key | Action |
|---|---|
| `Space` (file panel) | Tag / untag file |
| `T` | Tag all files |
| `U` | Untag all files |
| `Ctrl+I` | Invert tags |
| `*` | Calculate branch stats |

### Sorting (file panel)

| Key | Action |
|---|---|
| `F5` | Sort by name |
| `F6` | Sort by size |
| `F7` | Sort by date |
| `F8` | Sort by extension |
| `r` | Reverse sort direction |
| `D` | Toggle directories first |

### Other

| Key | Action |
|---|---|
| `.` | Toggle hidden files |
| `F2` | Toggle layout mode |
| `q` / `Ctrl+C` | Quit |

## Configuration

Config file: `~/.config/ptree/config.toml`

```toml
version = 1
theme = "modern"  # "modern", "classic", or "highcontrast"

[display]
layout = "classic"       # "classic" or "modern"
show_hidden = true
unicode_tree = true
mouse_support = true

[behavior]
sort_by = "name"         # "name", "size", "date", or "extension"
sort_dirs_first = false
follow_symlinks = true
use_trash = true
```

## Features

- Two layout modes (Classic XTree / Modern split)
- File tagging with batch operations
- Multiple sort modes with direction toggle
- Lazy-loaded branch statistics (file counts, sizes)
- Real-time file system watching
- Symlink handling (follows or shows broken)
- Mouse support
- Configurable themes

## License

[MIT](LICENSE)
