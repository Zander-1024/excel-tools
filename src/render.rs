use clap::ValueEnum;
use comfy_table::{Cell, Table, presets::UTF8_FULL};

use crate::{error::Result, model::TableView, range::column_label};

#[derive(Clone, Copy, Debug, ValueEnum)]
pub enum OutputFormat {
    Table,
    Md,
    Json,
}

#[derive(Clone, Copy, Debug)]
pub struct RenderOptions {
    pub format: OutputFormat,
    pub max_cell_width: usize,
}

pub fn render_table_view(view: &TableView, options: RenderOptions) -> Result<String> {
    match options.format {
        OutputFormat::Table => Ok(render_terminal_table(view, options.max_cell_width)),
        OutputFormat::Md => Ok(render_markdown(view, options.max_cell_width)),
        OutputFormat::Json => Ok(render_json(view)?),
    }
}

fn render_terminal_table(view: &TableView, max_cell_width: usize) -> String {
    let mut output = metadata_line(view);
    let width = view.rows.iter().map(Vec::len).max().unwrap_or(0);
    let mut table = Table::new();
    table.load_preset(UTF8_FULL);

    if width > 0 {
        let mut header = vec![Cell::new("#")];
        header.extend((0..width).map(|offset| Cell::new(column_label(view.start_col + offset))));
        table.set_header(header);

        for (row_offset, row) in view.rows.iter().enumerate() {
            let mut rendered_row = vec![Cell::new(view.start_row + row_offset + 1)];
            rendered_row.extend((0..width).map(|idx| {
                Cell::new(wrap_for_table(
                    &row.get(idx).map_or(String::new(), |cell| cell.display()),
                    max_cell_width,
                ))
            }));
            table.add_row(rendered_row);
        }

        output.push_str(&table.to_string());
        output.push('\n');
    }

    output.push_str(&merged_cells_summary(view));
    output.push_str(&sheet_list(view));
    output
}

fn render_markdown(view: &TableView, max_cell_width: usize) -> String {
    let mut output = metadata_line(view);
    let width = view.rows.iter().map(Vec::len).max().unwrap_or(0);

    if width > 0 {
        let mut headers = vec!["#".to_string()];
        headers.extend((0..width).map(|offset| column_label(view.start_col + offset)));
        output.push_str(&markdown_row(&headers));
        output.push_str(&markdown_separator(headers.len()));

        for (row_offset, row) in view.rows.iter().enumerate() {
            let mut values = vec![(view.start_row + row_offset + 1).to_string()];
            values.extend((0..width).map(|idx| {
                wrap_for_markdown(
                    &row.get(idx).map_or(String::new(), |cell| cell.display()),
                    max_cell_width,
                )
            }));
            output.push_str(&markdown_row(&values));
        }
    }

    output.push_str(&merged_cells_summary(view));
    output.push_str(&sheet_list(view));
    output
}

fn render_json(view: &TableView) -> Result<String> {
    let width = view.rows.iter().map(Vec::len).max().unwrap_or(0);
    let columns = (0..width)
        .map(|offset| column_label(view.start_col + offset))
        .collect::<Vec<_>>();

    let mut output = String::new();
    output.push_str("{\n");
    output.push_str(&format!(
        "  \"sheet_name\": {},\n",
        serde_json::to_string(&view.sheet_name)?
    ));
    output.push_str(&format!("  \"total_rows\": {},\n", view.total_rows));
    output.push_str(&format!("  \"total_cols\": {},\n", view.total_cols));
    output.push_str(&format!(
        "  \"sheet_names\": {},\n",
        json_string_array(&view.sheet_names)?
    ));
    output.push_str(&format!("  \"start_row\": {},\n", view.start_row + 1));
    output.push_str(&format!("  \"start_col\": {},\n", view.start_col + 1));
    output.push_str(&format!(
        "  \"columns\": {},\n",
        json_string_array(&columns)?
    ));
    output.push_str(&format!(
        "  \"merged_cells\": {},\n",
        json_merged_cells(view)?
    ));
    output.push_str("  \"rows\": [\n");

    for (row_offset, row) in view.rows.iter().enumerate() {
        let cells = (0..width)
            .map(|idx| row.get(idx).map_or(String::new(), |cell| cell.display()))
            .collect::<Vec<_>>();
        let suffix = if row_offset + 1 == view.rows.len() {
            ""
        } else {
            ","
        };
        output.push_str(&format!(
            "    {{ \"row_number\": {}, \"cells\": {} }}{}\n",
            view.start_row + row_offset + 1,
            json_string_array(&cells)?,
            suffix
        ));
    }

    output.push_str("  ]\n");
    output.push_str("}\n");
    Ok(output)
}

fn json_string_array(values: &[String]) -> Result<String> {
    let items = values
        .iter()
        .map(serde_json::to_string)
        .collect::<std::result::Result<Vec<_>, _>>()?;

    Ok(format!("[{}]", items.join(", ")))
}

fn json_merged_cells(view: &TableView) -> Result<String> {
    if view.merged_cells.is_empty() {
        return Ok("[]".to_string());
    }

    let mut output = String::from("[\n");
    for (index, merged_cell) in view.merged_cells.iter().enumerate() {
        let suffix = if index + 1 == view.merged_cells.len() {
            ""
        } else {
            ","
        };
        output.push_str(&format!(
            "    {{ \"range\": {}, \"start_row\": {}, \"start_col\": {}, \"end_row\": {}, \"end_col\": {}, \"value\": {} }}{}\n",
            serde_json::to_string(&merged_cell.range)?,
            merged_cell.start_row + 1,
            serde_json::to_string(&column_label(merged_cell.start_col))?,
            merged_cell.end_row + 1,
            serde_json::to_string(&column_label(merged_cell.end_col))?,
            serde_json::to_string(&merged_cell.value)?,
            suffix
        ));
    }
    output.push_str("  ]");
    Ok(output)
}

fn metadata_line(view: &TableView) -> String {
    format!(
        "Sheet: {} | rows: {} | cols: {} | sheets: {}\n",
        view.sheet_name,
        view.total_rows,
        view.total_cols,
        view.sheet_names.len()
    )
}

fn sheet_list(view: &TableView) -> String {
    format!(
        "Sheets: {}\n",
        view.sheet_names
            .iter()
            .map(|name| {
                if name == &view.sheet_name {
                    format!("*{name}")
                } else {
                    name.clone()
                }
            })
            .collect::<Vec<_>>()
            .join(", ")
    )
}

fn merged_cells_summary(view: &TableView) -> String {
    if view.merged_cells.is_empty() {
        return String::new();
    }

    format!(
        "Merged cells: {}\n",
        view.merged_cells
            .iter()
            .map(|merged_cell| format!(
                "{}=\"{}\"",
                merged_cell.range,
                merged_cell.value.replace('"', "\\\"")
            ))
            .collect::<Vec<_>>()
            .join(", ")
    )
}

fn markdown_row(values: &[String]) -> String {
    format!("| {} |\n", values.join(" | "))
}

fn markdown_separator(width: usize) -> String {
    format!("|{}|\n", vec!["---"; width].join("|"))
}

fn wrap_for_table(value: &str, max_width: usize) -> String {
    wrap_segments(value, max_width).join("\n")
}

fn wrap_for_markdown(value: &str, max_width: usize) -> String {
    wrap_segments(value, max_width)
        .into_iter()
        .map(|segment| segment.replace('|', "\\|"))
        .collect::<Vec<_>>()
        .join("<br>")
}

fn wrap_segments(value: &str, max_width: usize) -> Vec<String> {
    let max_width = max_width.max(1);
    let mut segments = Vec::new();

    for line in value.replace("\r\n", "\n").split('\n') {
        let chars = line.chars().collect::<Vec<_>>();
        if chars.is_empty() {
            segments.push(String::new());
            continue;
        }

        for chunk in chars.chunks(max_width) {
            segments.push(chunk.iter().collect());
        }
    }

    if segments.is_empty() {
        segments.push(String::new());
    }

    segments
}
