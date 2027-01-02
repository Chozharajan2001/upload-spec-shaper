use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::error::{Error, OutputError};
use crate::spec::OutputFormat;

fn target_ext(format: OutputFormat) -> &'static str {
    match format {
        OutputFormat::Jpeg => "jpg",
        OutputFormat::Png => "png",
        OutputFormat::Webp => "webp",
        OutputFormat::Bmp => "bmp",
        OutputFormat::Gif => "gif",
    }
}

/// Preflight an explicit --output path (before any expensive work).
pub fn plan_explicit(input: &Path, explicit: &Path) -> Result<PathBuf, Error> {
    if explicit.exists() {
        let same = std::fs::canonicalize(explicit)
            .ok()
            .zip(std::fs::canonicalize(input).ok())
            .map(|(a, b)| a == b)
            .unwrap_or(false);
        if same {
            return Err(OutputError::OutputIsInput.into());
        }
        return Err(OutputError::OutputExists(explicit.to_path_buf()).into());
    }
    let parent = explicit
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    if !parent.is_dir() {
        return Err(OutputError::OutputUnwritable(parent.display().to_string()).into());
    }
    // Same-file check for a not-yet-existing explicit path spelled differently.
    if let (Ok(input_canon), Some(file_name)) = (std::fs::canonicalize(input), explicit.file_name())
    {
        if let Ok(parent_canon) = std::fs::canonicalize(parent) {
            if parent_canon.join(file_name) == input_canon {
                return Err(OutputError::OutputIsInput.into());
            }
        }
    }
    Ok(explicit.to_path_buf())
}

/// Default output path: `<dir>/<stem>_compliant.<ext>`, suffixing `_1`, `_2`, … (never overwrite).
pub fn plan_default(input: &Path, format: OutputFormat) -> Result<PathBuf, Error> {
    let dir = input
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    if !dir.is_dir() {
        return Err(OutputError::OutputUnwritable(dir.display().to_string()).into());
    }
    let stem = input
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "photo".to_string());
    let ext = target_ext(format);
    let mut candidate = dir.join(format!("{stem}_compliant.{ext}"));
    let mut n = 1;
    while candidate.exists() {
        candidate = dir.join(format!("{stem}_compliant_{n}.{ext}"));
        n += 1;
    }
    Ok(candidate)
}

/// Write via a temp file in the output directory, then rename into place.
/// On any failure the temp file is removed and no partial final file remains.
pub fn write_atomic(final_path: &Path, bytes: &[u8]) -> Result<(), Error> {
    let parent = final_path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let file_name = final_path
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "output".to_string());
    let mut temp_path = parent.join(format!(".{file_name}.tmp"));
    let mut counter = 0;
    let mut file = loop {
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp_path)
        {
            Ok(f) => break f,
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                counter += 1;
                if counter > 1000 {
                    return Err(OutputError::WriteFailed("too many temp collisions".into()).into());
                }
                temp_path = parent.join(format!(".{file_name}.tmp{counter}"));
            }
            Err(e) => {
                return Err(
                    OutputError::OutputUnwritable(format!("{}: {e}", parent.display())).into(),
                )
            }
        }
    };
    let fail = |e: std::io::Error| {
        let _ = std::fs::remove_file(&temp_path);
        Error::from(OutputError::WriteFailed(e.to_string()))
    };
    file.write_all(bytes).map_err(fail)?;
    drop(file);
    std::fs::rename(&temp_path, final_path).map_err(fail)?;
    Ok(())
}
