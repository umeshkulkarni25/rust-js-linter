use std::{env, path::Path, process::ExitCode};

use js_linter::files::{find_files, read_file};

fn main() -> ExitCode {
    let args: Vec<String> = env::args().collect();
    let mut did_error = false;

    if args.len() < 2 {
        eprintln!("Too few arguments");
        return ExitCode::FAILURE;
    } else if args.len() > 2 {
        eprintln!("Too many arguments");
        return ExitCode::FAILURE;
    }

    let root = &args[1];
    let file_extraction_report = find_files(Path::new(root));

    for file_path in &file_extraction_report.valid_files {
        match read_file(file_path.as_path()) {
            Ok(c) => println!("{} : {} bytes", file_path.display(), c.len()),
            Err(err) => {
                did_error = true;
                eprintln!("{} : {}", file_path.display(), err)
            }
        };
    }

    for f in &file_extraction_report.failures {
        eprintln!("{} : {}", f.path.display(), f.error);
    }

    did_error |= !file_extraction_report.failures.is_empty();

    if did_error {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}
