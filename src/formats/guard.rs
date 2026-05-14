use std::{fs::File, path::Path};

use zip::ZipArchive;

use crate::error::{AppError, Result};

const BLOCKED_OOXML_PREFIXES: &[(&str, &str)] = &[
    ("xl/charts/", "contains charts"),
    ("xl/drawings/", "contains drawings or images"),
    ("xl/media/", "contains media files"),
    ("xl/embeddings/", "contains embedded objects"),
    ("xl/ctrlProps/", "contains controls"),
    ("xl/activeX/", "contains ActiveX controls"),
    ("xl/vmlDrawings/", "contains VML drawings"),
];

pub fn ensure_regular_xlsx(path: &Path) -> Result<()> {
    let file = File::open(path)?;
    let mut archive = ZipArchive::new(file)?;

    for index in 0..archive.len() {
        let entry = archive.by_index(index)?;
        if let Some(reason) = blocked_ooxml_path_reason(entry.name()) {
            return Err(AppError::ComplexWorkbook {
                path: path.to_path_buf(),
                reason: format!("{} at {}", reason, entry.name()),
            });
        }
    }

    Ok(())
}

pub fn blocked_ooxml_path_reason(path: &str) -> Option<&'static str> {
    let normalized = path.trim_start_matches('/');
    BLOCKED_OOXML_PREFIXES
        .iter()
        .find_map(|(prefix, reason)| normalized.starts_with(prefix).then_some(*reason))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_media_paths() {
        assert_eq!(
            blocked_ooxml_path_reason("xl/media/image1.png"),
            Some("contains media files")
        );
    }

    #[test]
    fn allows_plain_worksheet_paths() {
        assert_eq!(blocked_ooxml_path_reason("xl/worksheets/sheet1.xml"), None);
    }
}
