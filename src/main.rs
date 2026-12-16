use std::{
    env,
    ffi::OsString,
    fs::File,
    io::{self, Write},
    process::ExitCode,
};

use dewey::{
    Result, read_catalog, read_count_snapshot, report,
    snapshot::{CountInput, Report, read_metadata},
};

const HELP: &str = "Usage:
  dewey stats <catalog.tsv> [--catalog-meta <snapshot.json>] [--json]
  dewey compare <catalog.tsv> <peer-counts.tsv> [--catalog-meta <snapshot.json>] [--other-meta <snapshot.json>] [--json]
  dewey project <catalog.tsv> <additions.tsv> [--catalog-meta <snapshot.json>] [--other-meta <snapshot.json>] [--json]";

#[derive(Default)]
struct Options {
    catalog_meta: Option<OsString>,
    other_meta: Option<OsString>,
    json: bool,
}

fn options(args: &[OsString]) -> Result<Options> {
    let mut options = Options::default();
    let mut args = args.iter();
    while let Some(flag) = args.next() {
        let slot = match flag.to_str() {
            Some("--catalog-meta") => &mut options.catalog_meta,
            Some("--other-meta") => &mut options.other_meta,
            Some("--json") if !options.json => {
                options.json = true;
                continue;
            }
            _ => return Err(format!("unknown or repeated option {flag:?}\n{HELP}").into()),
        };
        if slot.is_some() {
            return Err(format!("repeated option {flag:?}").into());
        }
        let path = args
            .next()
            .filter(|path| !path.to_string_lossy().starts_with("--"))
            .ok_or_else(|| format!("{flag:?} requires a metadata file"))?;
        *slot = Some(path.clone());
    }
    Ok(options)
}

fn run() -> Result<()> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let output = match args.as_slice() {
        [flag] if flag == "--help" || flag == "-h" => format!("{HELP}\n"),
        [command, catalog, rest @ ..] if command == "stats" => {
            analyze(catalog, None, false, options(rest)?)?
        }
        [command, catalog, counts, rest @ ..] if command == "compare" || command == "project" => {
            analyze(catalog, Some(counts), command == "project", options(rest)?)?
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

fn analyze(
    path: &OsString,
    other: Option<&OsString>,
    project: bool,
    options: Options,
) -> Result<String> {
    if other.is_none() && options.other_meta.is_some() {
        return Err("--other-meta requires compare or project".into());
    }
    let catalog = read_catalog(File::open(path)?)?;
    let catalog_meta = options
        .catalog_meta
        .map(File::open)
        .transpose()?
        .map(read_metadata)
        .transpose()?;
    let other_meta = options
        .other_meta
        .map(File::open)
        .transpose()?
        .map(read_metadata)
        .transpose()?;
    let counts = other
        .map(File::open)
        .transpose()?
        .map(read_count_snapshot)
        .transpose()?;
    let (peer, projected, comparison, projection) = match &counts {
        Some((distribution, supplied)) if project => {
            let unit = catalog_meta
                .as_ref()
                .map_or("entries", |meta| meta.unit.trim());
            if let Some(meta) = &other_meta
                && !unit.eq_ignore_ascii_case(meta.unit.trim())
            {
                return Err(format!("projection requires matching counting units: catalog counts {unit}, additions count {}", meta.unit).into());
            }
            (
                None,
                Some(catalog.distribution.project(distribution)?),
                None,
                Some(CountInput::new(
                    distribution,
                    *supplied,
                    other_meta.as_ref(),
                )),
            )
        }
        Some((distribution, supplied)) => (
            Some(distribution),
            None,
            Some((
                distribution,
                CountInput::new(distribution, *supplied, other_meta.as_ref()),
            )),
            None,
        ),
        None => (None, None, None, None),
    };
    let structured = Report::new(
        &catalog,
        catalog_meta.as_ref(),
        comparison,
        projected.as_ref().zip(projection),
    );
    if options.json {
        Ok(format!("{}\n", serde_json::to_string_pretty(&structured)?))
    } else {
        let mut output = report(&catalog, peer, projected.as_ref());
        structured.append_markdown(&mut output);
        Ok(output)
    }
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
