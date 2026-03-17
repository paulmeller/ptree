use std::path::PathBuf;
use std::time::SystemTime;

/// Metadata for a file entry displayed in the file panel
#[derive(Debug, Clone)]
pub struct FileEntry {
    pub path: PathBuf,
    pub name: String,
    pub size: u64,
    pub modified: Option<SystemTime>,
    pub is_dir: bool,
    pub is_symlink: bool,
    pub is_hidden: bool,
    pub permissions: FilePermissions,
}

#[derive(Debug, Clone)]
pub struct FilePermissions {
    pub readonly: bool,
    #[cfg(unix)]
    pub mode: u32,
}

impl FilePermissions {
    pub fn display(&self) -> String {
        #[cfg(unix)]
        {
            format_unix_mode(self.mode)
        }
        #[cfg(not(unix))]
        {
            if self.readonly {
                "r-".to_string()
            } else {
                "rw".to_string()
            }
        }
    }
}

#[cfg(unix)]
fn format_unix_mode(mode: u32) -> String {
    let mut s = String::with_capacity(9);
    let flags = [
        (0o400, 'r'),
        (0o200, 'w'),
        (0o100, 'x'),
        (0o040, 'r'),
        (0o020, 'w'),
        (0o010, 'x'),
        (0o004, 'r'),
        (0o002, 'w'),
        (0o001, 'x'),
    ];
    for (bit, ch) in flags {
        if mode & bit != 0 {
            s.push(ch);
        } else {
            s.push('-');
        }
    }
    s
}

impl FileEntry {
    pub fn size_display(&self) -> String {
        if self.is_dir {
            return String::new();
        }
        format_size(self.size)
    }

    pub fn date_display(&self) -> String {
        self.modified
            .and_then(|t| {
                t.duration_since(SystemTime::UNIX_EPOCH).ok().map(|d| {
                    let secs = d.as_secs();
                    // Simple date formatting without chrono
                    let days = secs / 86400;
                    let years_approx = 1970 + days / 365;
                    let day_of_year = days % 365;
                    let month = day_of_year / 30 + 1;
                    let day = day_of_year % 30 + 1;
                    format!("{years_approx}-{month:02}-{day:02}")
                })
            })
            .unwrap_or_default()
    }
}

pub fn format_size(bytes: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = 1024 * KB;
    const GB: u64 = 1024 * MB;
    const TB: u64 = 1024 * GB;

    if bytes >= TB {
        format!("{:.1}T", bytes as f64 / TB as f64)
    } else if bytes >= GB {
        format!("{:.1}G", bytes as f64 / GB as f64)
    } else if bytes >= MB {
        format!("{:.1}M", bytes as f64 / MB as f64)
    } else if bytes >= KB {
        format!("{:.1}K", bytes as f64 / KB as f64)
    } else {
        format!("{bytes}B")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_size() {
        assert_eq!(format_size(0), "0B");
        assert_eq!(format_size(512), "512B");
        assert_eq!(format_size(1024), "1.0K");
        assert_eq!(format_size(1536), "1.5K");
        assert_eq!(format_size(1048576), "1.0M");
        assert_eq!(format_size(1073741824), "1.0G");
    }
}
