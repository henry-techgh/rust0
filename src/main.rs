mod model;
mod scanner;
mod log_parser;
mod report;

use std::env;
use std::path::Path;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 3 {
        eprintln!("Usage:");
        eprintln!("  my_project scan <path> [--json out.json] [--md out.md] [--prompt out.txt]");
        eprintln!("  my_project parse-log <logfile> [--json out.json] [--md out.md] [--prompt out.txt]");
        return;
    }

    let cmd = args[1].as_str();
    let target = &args[2];

    if cmd != "scan" && cmd != "parse-log" {
        eprintln!("Unknown command: {}", cmd);
        eprintln!("Supported commands: scan, parse-log");
        std::process::exit(2);
    }

    let mut json_out: Option<String> = None;
    let mut md_out: Option<String> = None;
    let mut prompt_out: Option<String> = None;
    let mut i = 3;
    while i < args.len() {
        match args[i].as_str() {
            "--json" if i + 1 < args.len() => {
                json_out = Some(args[i + 1].clone());
                i += 2;
            }
            "--md" if i + 1 < args.len() => {
                md_out = Some(args[i + 1].clone());
                i += 2;
            }
            "--prompt" if i + 1 < args.len() => {
                prompt_out = Some(args[i + 1].clone());
                i += 2;
            }
            _ => i += 1,
        }
    }

    let reports = if cmd == "scan" {
        scanner::scan_path(Path::new(target))
    } else {
        Vec::new()
    };

    let log_diags = if cmd == "parse-log" {
        log_parser::parse_verus_log(Path::new(target))
    } else {
        Vec::new()
    };

    report::print_terminal(&reports, &log_diags);

    if let Some(p) = json_out {
        if let Err(e) = report::write_json(&p, &reports, &log_diags) {
            eprintln!("Failed to write JSON report to {}: {}", p, e);
            std::process::exit(1);
        }
    }
    //此处新增write_markdown
    if let Some(p) = md_out {
        if let Err(e) = report::write_markdown(&p, &reports, &log_diags) {
            eprintln!("Failed to write Markdown report to {}: {}", p, e);
            std::process::exit(1);
        }
    }
    if let Some(p) = prompt_out {
        if let Err(e) = report::write_prompt(&p, &reports, &log_diags) {
            eprintln!("Failed to write prompt to {}: {}", p, e);
            std::process::exit(1);
        }
    }
}