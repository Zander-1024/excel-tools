use std::path::{Path, PathBuf};

use calamine::{Data, Reader, open_workbook_auto};

use crate::{
    error::{AppError, Result},
    formats::guard::ensure_regular_xlsx,
    model::{CellValue, SheetMeta, TableView, WorkbookMeta},
    range::{CellRange, CellRef},
    workbook::WorkbookReader,
};

pub struct ExcelWorkbook {
    path: PathBuf,
}

impl ExcelWorkbook {
    pub fn open(path: &Path) -> Result<Self> {
        ensure_regular_xlsx(path)?;
        Ok(Self { path: path.to_path_buf() })
    }

    fn read_all_sheets(&self) -> Result<Vec<(String, Vec<Vec<CellValue>>)>> {
        let mut workbook = open_workbook_auto(&self.path)?;
        let sheet_names = workbook.sheet_names().to_vec();
        let mut sheets = Vec::new();

        for sheet_name in sheet_names {
            let range = workbook.worksheet_range(&sheet_name)?;
            let rows = range
                .rows()
                .map(|row| row.iter().map(cell_to_value).collect::<Vec<_>>())
                .collect::<Vec<_>>();
            sheets.push((sheet_name, rows));
        }

        Ok(sheets)
    }

    fn selected_sheet<'a>(
        sheets: &'a [(String, Vec<Vec<CellValue>>)],
        requested: Option<&str>,
    ) -> Result<(&'a str, &'a [Vec<CellValue>])> {
        if let Some(name) = requested {
            return sheets
                .iter()
                .find(|(sheet_name, _)| sheet_name == name)
                .map(|(sheet_name, rows)| (sheet_name.as_str(), rows.as_slice()))
                .ok_or_else(|| AppError::SheetNotFound(name.to_string()));
        }

        sheets
            .first()
            .map(|(sheet_name, rows)| (sheet_name.as_str(), rows.as_slice()))
            .ok_or_else(|| AppError::SheetNotFound("<first sheet>".to_string()))
    }

    fn total_cols(rows: &[Vec<CellValue>]) -> usize {
        rows.iter().map(Vec::len).max().unwrap_or(0)
    }

    fn table_from_bounds(
        sheet_name: &str,
        sheet_names: Vec<String>,
        all_rows: &[Vec<CellValue>],
        start: CellRef,
        end: CellRef,
    ) -> TableView {
        let rows = (start.row..=end.row)
            .filter_map(|row_idx| all_rows.get(row_idx))
            .map(|row| {
                (start.col..=end.col)
                    .map(|col_idx| row.get(col_idx).cloned().unwrap_or(CellValue::Empty))
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>();

        TableView {
            sheet_name: sheet_name.to_string(),
            total_rows: all_rows.len(),
            total_cols: Self::total_cols(all_rows),
            sheet_names,
            rows,
            start_col: start.col,
        }
    }
}

impl WorkbookReader for ExcelWorkbook {
    fn metadata(&mut self) -> Result<WorkbookMeta> {
        let sheets = self
            .read_all_sheets()?
            .into_iter()
            .map(|(name, rows)| SheetMeta {
                name,
                rows: rows.len(),
                cols: Self::total_cols(&rows),
            })
            .collect();

        Ok(WorkbookMeta { sheets })
    }

    fn read_preview(&mut self, sheet: Option<&str>, max_rows: usize, max_cols: usize) -> Result<TableView> {
        let sheets = self.read_all_sheets()?;
        let sheet_names = sheets.iter().map(|(name, _)| name.clone()).collect::<Vec<_>>();
        let (sheet_name, rows) = Self::selected_sheet(&sheets, sheet)?;

        if rows.is_empty() || Self::total_cols(rows) == 0 {
            return Ok(TableView {
                sheet_name: sheet_name.to_string(),
                total_rows: rows.len(),
                total_cols: Self::total_cols(rows),
                sheet_names,
                rows: Vec::new(),
                start_col: 0,
            });
        }

        let end_row = rows.len().min(max_rows).saturating_sub(1);
        let end_col = Self::total_cols(rows).min(max_cols).saturating_sub(1);
        Ok(Self::table_from_bounds(
            sheet_name,
            sheet_names,
            rows,
            CellRef { row: 0, col: 0 },
            CellRef { row: end_row, col: end_col },
        ))
    }

    fn read_range(&mut self, sheet: Option<&str>, range: CellRange) -> Result<TableView> {
        let sheets = self.read_all_sheets()?;
        let sheet_names = sheets.iter().map(|(name, _)| name.clone()).collect::<Vec<_>>();
        let (sheet_name, rows) = Self::selected_sheet(&sheets, sheet)?;
        Ok(Self::table_from_bounds(sheet_name, sheet_names, rows, range.start, range.end))
    }
}

fn cell_to_value(cell: &Data) -> CellValue {
    match cell {
        Data::Empty => CellValue::Empty,
        Data::String(value) => CellValue::Text(value.clone()),
        Data::Float(value) => CellValue::Text(value.to_string()),
        Data::Int(value) => CellValue::Text(value.to_string()),
        Data::Bool(value) => CellValue::Text(value.to_string()),
        Data::DateTime(value) => CellValue::Text(value.to_string()),
        Data::DateTimeIso(value) => CellValue::Text(value.clone()),
        Data::DurationIso(value) => CellValue::Text(value.clone()),
        Data::Error(value) => CellValue::Text(value.to_string()),
    }
}
