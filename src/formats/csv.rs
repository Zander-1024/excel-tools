use std::path::Path;

use crate::{
    error::Result,
    model::{CellValue, SheetMeta, TableView, WorkbookMeta},
    range::{CellRange, CellRef},
    workbook::WorkbookReader,
};

pub struct DelimitedWorkbook {
    sheet_name: String,
    rows: Vec<Vec<CellValue>>,
}

impl DelimitedWorkbook {
    pub fn open(path: &Path, delimiter: u8) -> Result<Self> {
        let mut reader = csv::ReaderBuilder::new()
            .has_headers(false)
            .delimiter(delimiter)
            .from_path(path)?;
        let rows = reader
            .records()
            .map(|record| {
                record.map(|record| {
                    record
                        .iter()
                        .map(|value| {
                            if value.is_empty() {
                                CellValue::Empty
                            } else {
                                CellValue::Text(value.to_string())
                            }
                        })
                        .collect::<Vec<_>>()
                })
            })
            .collect::<std::result::Result<Vec<_>, _>>()?;

        let sheet_name = path
            .file_stem()
            .and_then(|value| value.to_str())
            .filter(|value| !value.is_empty())
            .unwrap_or("Sheet1")
            .to_string();

        Ok(Self { sheet_name, rows })
    }

    fn total_cols(&self) -> usize {
        self.rows.iter().map(Vec::len).max().unwrap_or(0)
    }

    fn table_from_bounds(&self, start: CellRef, end: CellRef) -> TableView {
        let rows = (start.row..=end.row)
            .filter_map(|row_idx| self.rows.get(row_idx))
            .map(|row| {
                (start.col..=end.col)
                    .map(|col_idx| row.get(col_idx).cloned().unwrap_or(CellValue::Empty))
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>();

        TableView {
            sheet_name: self.sheet_name.clone(),
            total_rows: self.rows.len(),
            total_cols: self.total_cols(),
            sheet_names: vec![self.sheet_name.clone()],
            rows,
            merged_cells: Vec::new(),
            start_row: start.row,
            start_col: start.col,
        }
    }
}

impl WorkbookReader for DelimitedWorkbook {
    fn metadata(&mut self) -> Result<WorkbookMeta> {
        Ok(WorkbookMeta {
            sheets: vec![SheetMeta {
                name: self.sheet_name.clone(),
                rows: self.rows.len(),
                cols: self.total_cols(),
            }],
        })
    }

    fn read_preview(
        &mut self,
        _sheet: Option<&str>,
        max_rows: usize,
        max_cols: usize,
    ) -> Result<TableView> {
        let end_row = self.rows.len().min(max_rows).saturating_sub(1);
        let end_col = self.total_cols().min(max_cols).saturating_sub(1);

        if self.rows.is_empty() || self.total_cols() == 0 {
            return Ok(TableView {
                sheet_name: self.sheet_name.clone(),
                total_rows: self.rows.len(),
                total_cols: self.total_cols(),
                sheet_names: vec![self.sheet_name.clone()],
                rows: Vec::new(),
                merged_cells: Vec::new(),
                start_row: 0,
                start_col: 0,
            });
        }

        Ok(self.table_from_bounds(
            CellRef { row: 0, col: 0 },
            CellRef {
                row: end_row,
                col: end_col,
            },
        ))
    }

    fn read_range(&mut self, _sheet: Option<&str>, range: CellRange) -> Result<TableView> {
        Ok(self.table_from_bounds(range.start, range.end))
    }
}
