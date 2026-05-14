use std::path::Path;

use crate::error::{AppError, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpreadsheetFormat {
    Csv,
    Tsv,
    Xlsx,
}

pub fn detect_format(path: &Path) -> Result<SpreadsheetFormat> {
    let extension = path
        .extension()
        .and_then(|value| value.to_str())
        .map(str::to_ascii_lowercase)
        .ok_or_else(|| AppError::UnsupportedFormat(path.display().to_string()))?;

    match extension.as_str() {
        "csv" => Ok(SpreadsheetFormat::Csv),
        "tsv" => Ok(SpreadsheetFormat::Tsv),
        "xlsx" => Ok(SpreadsheetFormat::Xlsx),
        _ => Err(AppError::UnsupportedFormat(extension)),
    }
}
