use std::path::Path;

use crate::{
    error::Result,
    formats::{
        csv::DelimitedWorkbook, detect::SpreadsheetFormat, detect::detect_format,
        excel::ExcelWorkbook,
    },
    model::{TableView, WorkbookMeta},
    range::CellRange,
};

pub trait WorkbookReader {
    fn metadata(&mut self) -> Result<WorkbookMeta>;
    fn read_preview(
        &mut self,
        sheet: Option<&str>,
        max_rows: usize,
        max_cols: usize,
    ) -> Result<TableView>;
    fn read_range(&mut self, sheet: Option<&str>, range: CellRange) -> Result<TableView>;
}

pub fn open_reader(path: &Path) -> Result<Box<dyn WorkbookReader>> {
    match detect_format(path)? {
        SpreadsheetFormat::Csv => Ok(Box::new(DelimitedWorkbook::open(path, b',')?)),
        SpreadsheetFormat::Tsv => Ok(Box::new(DelimitedWorkbook::open(path, b'\t')?)),
        SpreadsheetFormat::Xlsx => Ok(Box::new(ExcelWorkbook::open(path)?)),
    }
}
