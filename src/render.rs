use comfy_table::{Cell, Table, presets::UTF8_FULL};

use crate::{model::TableView, range::column_label};

pub fn render_table_view(view: &TableView) -> String {
    let mut output = format!(
        "Sheet: {} | rows: {} | cols: {} | sheets: {}\n",
        view.sheet_name,
        view.total_rows,
        view.total_cols,
        view.sheet_names.len()
    );

    let width = view.rows.iter().map(Vec::len).max().unwrap_or(0);
    let mut table = Table::new();
    table.load_preset(UTF8_FULL);

    if width > 0 {
        let header = (0..width)
            .map(|offset| Cell::new(column_label(view.start_col + offset)))
            .collect::<Vec<_>>();
        table.set_header(header);

        for row in &view.rows {
            table.add_row((0..width).map(|idx| row.get(idx).map_or(String::new(), |cell| cell.display())));
        }

        output.push_str(&table.to_string());
        output.push('\n');
    }

    output.push_str("Sheets: ");
    output.push_str(
        &view
            .sheet_names
            .iter()
            .map(|name| {
                if name == &view.sheet_name {
                    format!("*{name}")
                } else {
                    name.clone()
                }
            })
            .collect::<Vec<_>>()
            .join(", "),
    );
    output.push('\n');
    output
}
