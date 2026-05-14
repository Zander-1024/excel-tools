use crate::error::{AppError, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CellRef {
    pub row: usize,
    pub col: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CellRange {
    pub start: CellRef,
    pub end: CellRef,
}

pub fn column_label(mut index: usize) -> String {
    let mut label = String::new();
    index += 1;

    while index > 0 {
        let rem = (index - 1) % 26;
        label.insert(0, (b'A' + rem as u8) as char);
        index = (index - 1) / 26;
    }

    label
}

pub fn parse_a1_range(value: &str) -> Result<CellRange> {
    let (start, end) = value
        .split_once(':')
        .ok_or_else(|| AppError::InvalidRange(value.to_string()))?;
    let start = parse_cell_ref(start)?;
    let end = parse_cell_ref(end)?;

    if start.row > end.row || start.col > end.col {
        return Err(AppError::InvalidRange(value.to_string()));
    }

    Ok(CellRange { start, end })
}

fn parse_cell_ref(value: &str) -> Result<CellRef> {
    let trimmed = value.trim();
    let col_len = trimmed
        .char_indices()
        .take_while(|(_, ch)| ch.is_ascii_alphabetic())
        .map(|(idx, ch)| idx + ch.len_utf8())
        .last()
        .unwrap_or(0);

    if col_len == 0 || col_len == trimmed.len() {
        return Err(AppError::InvalidRange(value.to_string()));
    }

    let (col_part, row_part) = trimmed.split_at(col_len);
    let row_number = row_part
        .parse::<usize>()
        .map_err(|_| AppError::InvalidRange(value.to_string()))?;

    if row_number == 0 {
        return Err(AppError::InvalidRange(value.to_string()));
    }

    Ok(CellRef {
        row: row_number - 1,
        col: parse_column(col_part)?,
    })
}

fn parse_column(value: &str) -> Result<usize> {
    let mut index = 0usize;
    for ch in value.chars() {
        if !ch.is_ascii_alphabetic() {
            return Err(AppError::InvalidRange(value.to_string()));
        }
        index = index * 26 + (ch.to_ascii_uppercase() as usize - 'A' as usize + 1);
    }
    Ok(index - 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_a1_range_to_zero_based_indexes() {
        let range = parse_a1_range("B2:D4").expect("range");
        assert_eq!(range.start, CellRef { row: 1, col: 1 });
        assert_eq!(range.end, CellRef { row: 3, col: 3 });
    }

    #[test]
    fn formats_column_labels() {
        assert_eq!(column_label(0), "A");
        assert_eq!(column_label(25), "Z");
        assert_eq!(column_label(26), "AA");
    }
}
