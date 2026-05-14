use std::path::PathBuf;

use clap::{Parser, Subcommand};

use crate::{
    error::Result,
    range::parse_a1_range,
    render::render_table_view,
    workbook::open_reader,
};

#[derive(Debug, Parser)]
#[command(name = "excel-tools", version, about = "Safely inspect and edit regular spreadsheet files")]
pub struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    Preview {
        file: PathBuf,
        #[arg(long)]
        sheet: Option<String>,
        #[arg(long, default_value_t = 10)]
        rows: usize,
        #[arg(long, default_value_t = 20)]
        cols: usize,
    },
    Sheets {
        file: PathBuf,
    },
    Read {
        file: PathBuf,
        #[arg(long)]
        sheet: Option<String>,
        #[arg(long)]
        range: Option<String>,
    },
}

pub fn run() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Command::Preview { file, sheet, rows, cols } => {
            let mut workbook = open_reader(&file)?;
            let view = workbook.read_preview(sheet.as_deref(), rows, cols)?;
            print!("{}", render_table_view(&view));
        }
        Command::Sheets { file } => {
            let mut workbook = open_reader(&file)?;
            let meta = workbook.metadata()?;
            for sheet in meta.sheets {
                println!("{}\trows: {}\tcols: {}", sheet.name, sheet.rows, sheet.cols);
            }
        }
        Command::Read { file, sheet, range } => {
            let mut workbook = open_reader(&file)?;
            let view = if let Some(range) = range {
                workbook.read_range(sheet.as_deref(), parse_a1_range(&range)?)?
            } else {
                workbook.read_preview(sheet.as_deref(), 10, 20)?
            };
            print!("{}", render_table_view(&view));
        }
    }

    Ok(())
}
