use std::path::PathBuf;

pub type Result<T> = std::result::Result<T, AppError>;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("unsupported spreadsheet format: {0}")]
    UnsupportedFormat(String),
    #[error("invalid cell range: {0}")]
    InvalidRange(String),
    #[error("sheet not found: {0}")]
    SheetNotFound(String),
    #[error("refusing to process complex workbook {path}: {reason}")]
    ComplexWorkbook { path: PathBuf, reason: String },
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("CSV error: {0}")]
    Csv(#[from] csv::Error),
    #[error("Excel error: {0}")]
    Calamine(#[from] calamine::Error),
    #[error("XLSX error: {0}")]
    Xlsx(#[from] calamine::XlsxError),
    #[error("ZIP error: {0}")]
    Zip(#[from] zip::result::ZipError),
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
}
