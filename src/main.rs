use std::{
    env,
    fs::File,
    io::{self, Write},
    process::ExitCode,
};

use dewey::{Result, read_catalog, read_counts, report};

const HELP: &str = "Usage:
  dewey stats <catalog.tsv>
  dewey compare <catalog.tsv> <peer-counts.tsv>
  dewey project <catalog.tsv> <additions.tsv>";

fn run() -> Result<()> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let output = match args.as_slice() {
        [flag] if flag == "--help" || flag == "-h" => format!("{HELP}\n"),
        [command, catalog] if command == "stats" => {
            report(&read_catalog(File::open(catalog)?)?, None, None)
        }
        [command, catalog, counts] if command == "compare" || command == "project" => {
            let catalog = read_catalog(File::open(catalog)?)?;
            let counts = read_counts(File::open(counts)?)?;
            if command == "compare" {
                report(&catalog, Some(&counts), None)
            } else {
                let projected = catalog.distribution.project(&counts)?;
                report(&catalog, None, Some(&projected))
            }
        }
        _ => return Err(HELP.into()),
    };
    match io::stdout().lock().write_all(output.as_bytes()) {
        Ok(()) => {}
        Err(error) if error.kind() == io::ErrorKind::BrokenPipe => {}
        Err(error) => return Err(error.into()),
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("dewey: {error}");
            ExitCode::FAILURE
        }
    }
}
