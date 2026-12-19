use crate::model::{Diagnostic, FileReport};
use std::fs;

pub fn print_terminal(reports: &[FileReport], log_diags: &[Diagnostic]) {
    println!("=== Static Contract Scan ===");
    for r in reports {
        let status = if r.passed { "PASS(static)" } else { "FAIL(static)" };
        println!("[{}] {} ({} issues)", status, r.file, r.diagnostics.len());
        for d in &r.diagnostics {
            println!(
                "  L{} [{}][{}] {} (fn: {})",
                d.line,
                d.severity,
                d.category,
                d.message,
                d.function.as_deref().unwrap_or("-")
            );
        }
    }
    if !log_diags.is_empty() {
        println!("\n=== Verus Log Diagnostics ({}) ===", log_diags.len());
        for d in log_diags {
            println!("  {}:{} [{}] {}", d.file, d.line, d.category, d.message);
        }
    }
}

pub fn write_json(path: &str, reports: &[FileReport], log_diags: &[Diagnostic]) {
    let mut out = String::from("{\n  \"reports\": [\n");
    for (ri, r) in reports.iter().enumerate() {
        out.push_str(&format!(
            "    {{\"file\": \"{}\", \"passed\": {}, \"diagnostics\": [\n",
            esc(&r.file),
            r.passed
        ));
        for (di, d) in r.diagnostics.iter().enumerate() {
            out.push_str(&format!(
                "      {{\"line\": {}, \"severity\": \"{}\", \"category\": \"{}\", \"message\": \"{}\", \"obligation\": {}}}",
                d.line,
                esc(&d.severity),
                esc(&d.category),
                esc(&d.message),
                opt_json(&d.obligation)
            ));
            if di + 1 < r.diagnostics.len() { out.push_str(",\n"); } else { out.push('\n'); }
        }
        out.push_str("    ]}");
        if ri + 1 < reports.len() { out.push_str(",\n"); } else { out.push('\n'); }
    }
    out.push_str("  ],\n  \"log_diagnostics\": [\n");
    for (i, d) in log_diags.iter().enumerate() {
        out.push_str(&format!(
            "    {{\"file\": \"{}\", \"line\": {}, \"message\": \"{}\", \"obligation\": {}}}",
            esc(&d.file), d.line, esc(&d.message), opt_json(&d.obligation)
        ));
        if i + 1 < log_diags.len() { out.push_str(",\n"); } else { out.push('\n'); }
    }
    out.push_str("  ]\n}\n");
    let _ = fs::write(path, out);
}

pub fn write_prompt(path: &str, reports: &[FileReport], log_diags: &[Diagnostic]) {
    let mut out = String::new();
    out.push_str("You are fixing formal verification issues in Rust/Verus code.\n");
    out.push_str("Rules:\n1. Make minimal necessary changes.\n2. Explain changed requires/ensures/invariant/decreases.\n3. Do not alter unrelated logic.\n\n");
    for r in reports {
        if !r.diagnostics.is_empty() {
            out.push_str(&format!("File: {}\n", r.file));
            for d in &r.diagnostics {
                out.push_str(&format!(
                    "- Line {} [{}] {}: {}\n",
                    d.line, d.category, d.obligation.as_deref().unwrap_or("-"), d.message
                ));
            }
            out.push('\n');
        }
    }
    for d in log_diags {
        out.push_str(&format!(
            "- Log {}:{}: {} (obligation: {})\n",
            d.file, d.line, d.message, d.obligation.as_deref().unwrap_or("-")
        ));
    }
    let _ = fs::write(path, out);
}

fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n")
}
fn opt_json(o: &Option<String>) -> String {
    match o { Some(v) => format!("\"{}\"", esc(v)), None => "null".into() }
}