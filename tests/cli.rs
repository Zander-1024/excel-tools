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
        .stdout(predicate::str::contains("Alice"))
        .stdout(predicate::str::contains("Sheets: *sample"));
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
