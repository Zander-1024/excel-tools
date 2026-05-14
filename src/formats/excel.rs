use std::path::{Path, PathBuf};

use calamine::{Data, Dimensions, Reader, Sheets, open_workbook_auto};

use crate::{
    error::{AppError, Result},
    formats::guard::ensure_regular_xlsx,
    model::{CellValue, MergedCell, SheetMeta, TableView, WorkbookMeta},
    range::{CellRange, CellRef, column_label},
    workbook::WorkbookReader,
};

pub struct ExcelWorkbook {
    path: PathBuf,
}

struct SheetData {
    name: String,
    rows: Vec<Vec<CellValue>>,
    range_start_row: usize,
    range_start_col: usize,
    total_rows: usize,
    total_cols: usize,
    merged_cells: Vec<MergedCell>,
}

impl ExcelWorkbook {
    pub fn open(path: &Path) -> Result<Self> {
        ensure_regular_xlsx(path)?;
        Ok(Self {
            path: path.to_path_buf(),
        })
    }

    fn read_all_sheets(&self) -> Result<Vec<SheetData>> {
        let mut workbook = open_workbook_auto(&self.path)?;
        let sheet_names = workbook.sheet_names().to_vec();
        let mut sheets = Vec::new();

        for sheet_name in sheet_names {
            let range = workbook.worksheet_range(&sheet_name)?;
            let range_start = range.start().unwrap_or((0, 0));
            let range_end = range.end().unwrap_or((0, 0));
            let rows = range
                .rows()
                .map(|row| row.iter().map(cell_to_value).collect::<Vec<_>>())
                .collect::<Vec<_>>();
            let range_start_row = range_start.0 as usize;
            let range_start_col = range_start.1 as usize;
            let merged_cells = read_merged_cells(
                &mut workbook,
                &sheet_name,
                &rows,
                range_start_row,
                range_start_col,
            )?;
            let total_rows = merged_cells
                .iter()
                .map(|merged_cell| merged_cell.end_row + 1)
                .chain(std::iter::once(range_end.0 as usize + 1))
                .max()
                .unwrap_or(0);
            let total_cols = merged_cells
                .iter()
                .map(|merged_cell| merged_cell.end_col + 1)
                .chain(std::iter::once(range_end.1 as usize + 1))
                .max()
                .unwrap_or(0);
            sheets.push(SheetData {
                name: sheet_name,
                rows,
                range_start_row,
                range_start_col,
                total_rows,
                total_cols,
                merged_cells,
            });
        }

        Ok(sheets)
    }

    fn selected_sheet<'a>(
        sheets: &'a [SheetData],
        requested: Option<&str>,
    ) -> Result<&'a SheetData> {
        if let Some(name) = requested {
            return sheets
                .iter()
                .find(|sheet| sheet.name == name)
                .ok_or_else(|| AppError::SheetNotFound(name.to_string()));
        }

        sheets
            .first()
            .ok_or_else(|| AppError::SheetNotFound("<first sheet>".to_string()))
    }

    fn table_from_bounds(
        sheet: &SheetData,
        sheet_names: Vec<String>,
        start: CellRef,
        end: CellRef,
    ) -> TableView {
        let rows = (start.row..=end.row)
            .map(|row_idx| {
                (start.col..=end.col)
                    .map(|col_idx| cell_at(sheet, row_idx, col_idx))
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>();
        let merged_cells = sheet
            .merged_cells
            .iter()
            .filter(|merged_cell| intersects(merged_cell, start, end))
            .cloned()
            .collect();

        TableView {
            sheet_name: sheet.name.clone(),
            total_rows: sheet.total_rows,
            total_cols: sheet.total_cols,
            sheet_names,
            rows,
            merged_cells,
            start_row: start.row,
            start_col: start.col,
        }
    }
}

impl WorkbookReader for ExcelWorkbook {
    fn metadata(&mut self) -> Result<WorkbookMeta> {
        let sheets = self
            .read_all_sheets()?
            .into_iter()
            .map(|sheet| SheetMeta {
                name: sheet.name,
                rows: sheet.total_rows,
                cols: sheet.total_cols,
            })
            .collect();

        Ok(WorkbookMeta { sheets })
    }

    fn read_preview(
        &mut self,
        sheet: Option<&str>,
        max_rows: usize,
        max_cols: usize,
    ) -> Result<TableView> {
        let sheets = self.read_all_sheets()?;
        let sheet_names = sheets
            .iter()
            .map(|sheet| sheet.name.clone())
            .collect::<Vec<_>>();
        let sheet = Self::selected_sheet(&sheets, sheet)?;

        if sheet.rows.is_empty() || sheet.total_cols == 0 {
            return Ok(TableView {
                sheet_name: sheet.name.clone(),
                total_rows: sheet.total_rows,
                total_cols: sheet.total_cols,
                sheet_names,
                rows: Vec::new(),
                merged_cells: Vec::new(),
                start_row: 0,
                start_col: 0,
            });
        }

        let end_row = sheet
            .range_start_row
            .saturating_add(max_rows)
            .saturating_sub(1)
            .min(sheet.total_rows.saturating_sub(1));
        let end_col = sheet
            .range_start_col
            .saturating_add(max_cols)
            .saturating_sub(1)
            .min(sheet.total_cols.saturating_sub(1));
        Ok(Self::table_from_bounds(
            sheet,
            sheet_names,
            CellRef {
                row: sheet.range_start_row,
                col: sheet.range_start_col,
            },
            CellRef {
                row: end_row,
                col: end_col,
            },
        ))
    }

    fn read_range(&mut self, sheet: Option<&str>, range: CellRange) -> Result<TableView> {
        let sheets = self.read_all_sheets()?;
        let sheet_names = sheets
            .iter()
            .map(|sheet| sheet.name.clone())
            .collect::<Vec<_>>();
        let sheet = Self::selected_sheet(&sheets, sheet)?;
        Ok(Self::table_from_bounds(
            sheet,
            sheet_names,
            range.start,
            range.end,
        ))
    }
}

fn read_merged_cells(
    workbook: &mut Sheets<std::io::BufReader<std::fs::File>>,
    sheet_name: &str,
    rows: &[Vec<CellValue>],
    range_start_row: usize,
    range_start_col: usize,
) -> Result<Vec<MergedCell>> {
    let dimensions = match workbook {
        Sheets::Xlsx(workbook) => match workbook.worksheet_merge_cells(sheet_name) {
            Some(merge_cells) => merge_cells?,
            None => Vec::new(),
        },
        Sheets::Xls(workbook) => workbook
            .worksheet_merge_cells(sheet_name)
            .unwrap_or_default(),
        _ => Vec::new(),
    };

    Ok(dimensions
        .into_iter()
        .map(|dimension| {
            merged_cell_from_dimension(dimension, rows, range_start_row, range_start_col)
        })
        .collect())
}

fn merged_cell_from_dimension(
    dimension: Dimensions,
    rows: &[Vec<CellValue>],
    range_start_row: usize,
    range_start_col: usize,
) -> MergedCell {
    let start_row = dimension.start.0 as usize;
    let start_col = dimension.start.1 as usize;
    let end_row = dimension.end.0 as usize;
    let end_col = dimension.end.1 as usize;
    let value = rows
        .get(start_row.saturating_sub(range_start_row))
        .and_then(|row| row.get(start_col.saturating_sub(range_start_col)))
        .map_or(String::new(), CellValue::display);

    MergedCell {
        range: format!(
            "{}{}:{}{}",
            column_label(start_col),
            start_row + 1,
            column_label(end_col),
            end_row + 1
        ),
        start_row,
        start_col,
        end_row,
        end_col,
        value,
    }
}

fn cell_at(sheet: &SheetData, row_idx: usize, col_idx: usize) -> CellValue {
    if row_idx < sheet.range_start_row || col_idx < sheet.range_start_col {
        return CellValue::Empty;
    }

    sheet
        .rows
        .get(row_idx - sheet.range_start_row)
        .and_then(|row| row.get(col_idx - sheet.range_start_col))
        .cloned()
        .unwrap_or(CellValue::Empty)
}

fn intersects(merged_cell: &MergedCell, start: CellRef, end: CellRef) -> bool {
    merged_cell.start_row <= end.row
        && merged_cell.end_row >= start.row
        && merged_cell.start_col <= end.col
        && merged_cell.end_col >= start.col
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
