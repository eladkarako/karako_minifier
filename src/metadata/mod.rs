use anyhow::Result;
use std::fs::{self, FileTimes};
use std::path::Path;
use std::time::{Duration, UNIX_EPOCH};

/// Metadata for a file (timestamps).
#[derive(Debug, Clone)]
pub struct FileMetadata {
    pub modified: u64,
    pub accessed: u64,
}

/// Capture file metadata before processing.
pub fn capture_metadata(path: &Path) -> Result<FileMetadata> {
    let metadata = fs::metadata(path)?;
    let modified = metadata
        .modified()?
        .duration_since(std::time::UNIX_EPOCH)?
        .as_secs();
    let accessed = metadata
        .accessed()?
        .duration_since(std::time::UNIX_EPOCH)?
        .as_secs();

    Ok(FileMetadata { modified, accessed })
}

/// Apply captured metadata to an output file.
pub fn apply_metadata(
    path: &Path,
    meta: &FileMetadata,
) -> Result<()> {
    let mtime = UNIX_EPOCH + Duration::from_secs(meta.modified);
    let atime = UNIX_EPOCH + Duration::from_secs(meta.accessed);
    let times = FileTimes::new()
        .set_modified(mtime)
        .set_accessed(atime);

    fs::OpenOptions::new()
        .write(true)
        .open(path)?
        .set_times(times)?;

    Ok(())
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
