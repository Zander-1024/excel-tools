use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;
use tempfile::tempdir;

fn write_sample_csv() -> (tempfile::TempDir, std::path::PathBuf) {
    let dir = tempdir().expect("temp dir");
    let path = dir.path().join("sample.csv");
    fs::write(&path, "name,age,city\nAlice,30,Paris\nBob,25,Tokyo\n").expect("write csv");
    (dir, path)
}

fn write_merged_xlsx() -> (tempfile::TempDir, std::path::PathBuf) {
    let dir = tempdir().expect("temp dir");
    let path = dir.path().join("merged.xlsx");
    let mut book = umya_spreadsheet::new_file();
    let sheet = book.get_sheet_by_name_mut("Sheet1").expect("sheet");
    sheet.get_cell_mut("A1").set_value("Department Info");
    sheet.get_cell_mut("D1").set_value("Note");
    sheet.add_merge_cells("A1:C1");
    umya_spreadsheet::writer::xlsx::write(&book, &path).expect("write xlsx");
    (dir, path)
}

fn write_offset_xlsx() -> (tempfile::TempDir, std::path::PathBuf) {
    let dir = tempdir().expect("temp dir");
    let path = dir.path().join("offset.xlsx");
    let mut book = umya_spreadsheet::new_file();
    let sheet = book.get_sheet_by_name_mut("Sheet1").expect("sheet");
    sheet.get_cell_mut("B16").set_value("Education");
    sheet.get_cell_mut("C16").set_value("Start Date");
    sheet.add_merge_cells("B16:B20");
    umya_spreadsheet::writer::xlsx::write(&book, &path).expect("write xlsx");
    (dir, path)
}

#[test]
fn preview_csv_renders_metadata_table_and_sheet_list() {
    let (_dir, path) = write_sample_csv();

    Command::cargo_bin("excel-tools")
        .expect("binary")
        .args(["preview", path.to_str().expect("path")])
        .assert()
        .success()
        .stdout(predicate::str::contains("Sheet: sample"))
        .stdout(predicate::str::contains("rows: 3"))
        .stdout(predicate::str::contains("cols: 3"))
        .stdout(predicate::str::contains("#"))
        .stdout(predicate::str::contains("Alice"))
        .stdout(predicate::str::contains("Sheets: *sample"));
}

#[test]
fn preview_csv_can_render_markdown_with_row_numbers() {
    let (_dir, path) = write_sample_csv();

    Command::cargo_bin("excel-tools")
        .expect("binary")
        .args(["preview", path.to_str().expect("path"), "--format", "md"])
        .assert()
        .success()
        .stdout(predicate::str::contains("| # | A | B | C |"))
        .stdout(predicate::str::contains("| 1 | name | age | city |"))
        .stdout(predicate::str::contains("| 2 | Alice | 30 | Paris |"));
}

#[test]
fn preview_csv_can_render_json_for_agents() {
    let (_dir, path) = write_sample_csv();

    Command::cargo_bin("excel-tools")
        .expect("binary")
        .args(["preview", path.to_str().expect("path"), "--format", "json"])
        .assert()
        .success()
        .stdout(predicate::str::contains("\"sheet_name\": \"sample\""))
        .stdout(predicate::str::contains("\"row_number\": 2"))
        .stdout(predicate::str::contains(
            "\"cells\": [\"Alice\", \"30\", \"Paris\"]",
        ));
}

#[test]
fn json_output_includes_merged_cells() {
    let (_dir, path) = write_merged_xlsx();

    Command::cargo_bin("excel-tools")
        .expect("binary")
        .args([
            "read",
            path.to_str().expect("path"),
            "--range",
            "A1:D1",
            "--format",
            "json",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains(
            "\"cells\": [\"Department Info\", \"\", \"\", \"Note\"]",
        ))
        .stdout(predicate::str::contains("\"merged_cells\": ["))
        .stdout(predicate::str::contains("\"range\": \"A1:C1\""))
        .stdout(predicate::str::contains("\"value\": \"Department Info\""));
}

#[test]
fn markdown_output_lists_merged_cells() {
    let (_dir, path) = write_merged_xlsx();

    Command::cargo_bin("excel-tools")
        .expect("binary")
        .args([
            "read",
            path.to_str().expect("path"),
            "--range",
            "A1:D1",
            "--format",
            "md",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains(
            "| 1 | Department Info |  |  | Note |",
        ))
        .stdout(predicate::str::contains(
            "Merged cells: A1:C1=\"Department Info\"",
        ));
}

#[test]
fn table_output_lists_merged_cells() {
    let (_dir, path) = write_merged_xlsx();

    Command::cargo_bin("excel-tools")
        .expect("binary")
        .args(["read", path.to_str().expect("path"), "--range", "A1:D1"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Department Info"))
        .stdout(predicate::str::contains(
            "Merged cells: A1:C1=\"Department Info\"",
        ));
}

#[test]
fn xlsx_range_uses_absolute_excel_coordinates_when_used_range_is_offset() {
    let (_dir, path) = write_offset_xlsx();

    Command::cargo_bin("excel-tools")
        .expect("binary")
        .args([
            "read",
            path.to_str().expect("path"),
            "--range",
            "A16:D16",
            "--format",
            "md",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains(
            "| 16 |  | Education | Start Date |  |",
        ))
        .stdout(predicate::str::contains(
            "Merged cells: B16:B20=\"Education\"",
        ));
}

#[test]
fn markdown_output_wraps_long_cells_at_configured_width() {
    let dir = tempdir().expect("temp dir");
    let path = dir.path().join("long.csv");
    fs::write(&path, "description\nabcdefghijklmnopqrstuvwxyz\n").expect("write csv");

    Command::cargo_bin("excel-tools")
        .expect("binary")
        .args([
            "preview",
            path.to_str().expect("path"),
            "--format",
            "md",
            "--max-cell-width",
            "8",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains(
            "abcdefgh<br>ijklmnop<br>qrstuvwx<br>yz",
        ));
}

#[test]
fn sheets_csv_lists_single_sheet() {
    let (_dir, path) = write_sample_csv();

    Command::cargo_bin("excel-tools")
        .expect("binary")
        .args(["sheets", path.to_str().expect("path")])
        .assert()
        .success()
        .stdout(predicate::str::contains("sample"));
}

#[test]
fn read_csv_range_outputs_only_requested_cells() {
    let (_dir, path) = write_sample_csv();

    Command::cargo_bin("excel-tools")
        .expect("binary")
        .args(["read", path.to_str().expect("path"), "--range", "B2:C3"])
        .assert()
        .success()
        .stdout(predicate::str::contains("30"))
        .stdout(predicate::str::contains("Paris"))
        .stdout(predicate::str::contains("25"))
        .stdout(predicate::str::contains("Tokyo"))
        .stdout(predicate::str::contains("name").not());
}
