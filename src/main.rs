mod cli;
mod error;
mod formats;
mod model;
mod range;
mod render;
mod workbook;

fn main() {
    if let Err(error) = cli::run() {
        eprintln!("error: {error}");
        std::process::exit(1);
    }
}
