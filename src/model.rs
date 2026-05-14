#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CellValue {
    Empty,
    Text(String),
}

impl CellValue {
    pub fn display(&self) -> String {
        match self {
            CellValue::Empty => String::new(),
            CellValue::Text(value) => value.clone(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SheetMeta {
    pub name: String,
    pub rows: usize,
    pub cols: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkbookMeta {
    pub sheets: Vec<SheetMeta>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MergedCell {
    pub range: String,
    pub start_row: usize,
    pub start_col: usize,
    pub end_row: usize,
    pub end_col: usize,
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableView {
    pub sheet_name: String,
    pub total_rows: usize,
    pub total_cols: usize,
    pub sheet_names: Vec<String>,
    pub rows: Vec<Vec<CellValue>>,
    pub merged_cells: Vec<MergedCell>,
    pub start_row: usize,
    pub start_col: usize,
}
