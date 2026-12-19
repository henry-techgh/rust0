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

/* 原write_json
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
} */
//write_json返回值改为 std::io::Result<()>，让调用者决定怎么处理错误
pub fn write_json(
    path: &str,
    reports: &[FileReport],
    log_diags: &[Diagnostic],
) -> std::io::Result<()> {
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
            if di + 1 < r.diagnostics.len() {
                out.push_str(",\n");
            } else {
                out.push('\n');
            }
        }
        out.push_str("    ]}");
        if ri + 1 < reports.len() {
            out.push_str(",\n");
        } else {
            out.push('\n');
        }
    }
    out.push_str("  ],\n  \"log_diagnostics\": [\n");
    for (i, d) in log_diags.iter().enumerate() {
        out.push_str(&format!(
            "    {{\"file\": \"{}\", \"line\": {}, \"message\": \"{}\", \"obligation\": {}}}",
            esc(&d.file),
            d.line,
            esc(&d.message),
            opt_json(&d.obligation)
        ));
        if i + 1 < log_diags.len() {
            out.push_str(",\n");
        } else {
            out.push('\n');
        }
    }
    out.push_str("  ]\n}\n");
    fs::write(path, out)
}
/* 原write_prompt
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
    let _ = fs::write(path, out);}*/
//write_prompt 返回值改为 std::io::Result<()>，让调用者决定怎么处理错误
pub fn write_prompt(
    path: &str,
    reports: &[FileReport],
    log_diags: &[Diagnostic],
) -> std::io::Result<()> {
    let mut out = String::new();
    out.push_str("You are fixing formal verification issues in Rust/Verus code.\n");
    out.push_str("Rules:\n1. Make minimal necessary changes.\n2. Explain changed requires/ensures/invariant/decreases.\n3. Do not alter unrelated logic.\n\n");
    for r in reports {
        if !r.diagnostics.is_empty() {
            out.push_str(&format!("File: {}\n", r.file));
            for d in &r.diagnostics {
                out.push_str(&format!(
                    "- Line {} [{}] {}: {}\n",
                    d.line,
                    d.category,
                    d.obligation.as_deref().unwrap_or("-"),
                    d.message
                ));
            }
            out.push('\n');
        }
    }
    for d in log_diags {
        out.push_str(&format!(
            "- Log {}:{}: {} (obligation: {})\n",
            d.file,
            d.line,
            d.message,
            d.obligation.as_deref().unwrap_or("-")
        ));
    }
    fs::write(path, out)
}

//原来缺少面向用户的 Markdown 输出，新增 write_markdown 函数，输出摘要 + 表格
pub fn write_markdown(
    path: &str,
    reports: &[FileReport],
    log_diags: &[Diagnostic],
) -> std::io::Result<()> {
    let mut out = String::new();
    out.push_str("# Verification Diagnostic Report\n\n");

    let total_files = reports.len();
    let passed_files = reports.iter().filter(|r| r.passed).count();
    let total_static_issues: usize = reports.iter().map(|r| r.diagnostics.len()).sum();

    out.push_str("## Summary\n\n");
    out.push_str(&format!("- Scanned files: {}\n", total_files));
    out.push_str(&format!("- Static passed files: {} / {}\n", passed_files, total_files));
    out.push_str(&format!("- Static issues: {}\n", total_static_issues));
    out.push_str(&format!("- Parsed log diagnostics: {}\n\n", log_diags.len()));

    out.push_str("## Static Contract Scan\n\n");
    if reports.is_empty() {
        out.push_str("_No source files scanned._\n\n");
    } else {
        for r in reports {
            let status = if r.passed { "PASS" } else { "FAIL" };
            out.push_str(&format!("### [{}] `{}`\n\n", status, r.file));
            if r.diagnostics.is_empty() {
                out.push_str("No issues found.\n\n");
            } else {
                out.push_str("| Line | Severity | Category | Function | Obligation | Message |\n");
                out.push_str("|---:|---|---|---|---|---|\n");
                for d in &r.diagnostics {
                    out.push_str(&format!(
                        "| {} | {} | {} | {} | {} | {} |\n",
                        d.line,
                        md_escape(&d.severity),
                        md_escape(&d.category),
                        md_escape(d.function.as_deref().unwrap_or("-")),
                        md_escape(d.obligation.as_deref().unwrap_or("-")),
                        md_escape(&d.message),
                    ));
                }
                out.push('\n');
            }
        }
    }

    out.push_str("## Verus Log Diagnostics\n\n");
    if log_diags.is_empty() {
        out.push_str("_No log diagnostics parsed._\n");
    } else {
        out.push_str("| File | Line | Obligation | Message |\n");
        out.push_str("|---|---:|---|---|\n");
        for d in log_diags {
            out.push_str(&format!(
                "| {} | {} | {} | {} |\n",
                md_escape(&d.file),
                d.line,
                md_escape(d.obligation.as_deref().unwrap_or("-")),
                md_escape(&d.message),
            ));
        }
    }

    fs::write(path, out)
}

/* 原始的转义函数
fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n")
}*/
fn esc(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

fn md_escape(s: &str) -> String {
    s.replace('|', "\\|").replace('\n', " ")
}

fn opt_json(o: &Option<String>) -> String {
    match o { Some(v) => format!("\"{}\"", esc(v)), None => "null".into() }
}

//在底部增加单元测试
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn esc_handles_quotes_newlines_tabs_and_control_chars() {
        let s = "a\"b\\c\nd\te\r\u{0001}";
        let got = esc(s);
        assert_eq!(got, "a\\\"b\\\\c\\nd\\te\\r\\u0001");
    }

    #[test]
    fn md_escape_escapes_pipes_and_newlines() {
        assert_eq!(md_escape("a|b\nc"), "a\\|b c");
    }
}