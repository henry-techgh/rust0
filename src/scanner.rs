use crate::model::{Diagnostic, FileReport};
use std::fs;
use std::path::Path;

pub fn scan_path(path: &Path) -> Vec<FileReport> {
    let mut reports = Vec::new();
    if path.is_dir() {
        if let Ok(entries) = fs::read_dir(path) {
            let mut paths: Vec<_> = entries.filter_map(|e| e.ok().map(|x| x.path())).collect();
            paths.sort();
            for p in paths {
                if p.is_file() && p.extension().and_then(|s| s.to_str()) == Some("rs") {
                    reports.push(scan_file(&p));
                }
            }
        }
    } else if path.is_file() {
        reports.push(scan_file(path));
    }
    reports
}

fn scan_file(path: &Path) -> FileReport {
    let file_str = path.display().to_string();
    let content = fs::read_to_string(path).unwrap_or_default();
    let lines: Vec<&str> = content.lines().collect();

    let mut diagnostics = Vec::new();
    let mut current_fn: Option<String> = None;
    let mut has_requires_in_fn = false;

    for (i, raw) in lines.iter().enumerate() {
        let line_no = i + 1;
        let line = raw.trim();
        if line.starts_with("//") || line.starts_with("/*") || line.starts_with("*") {
            continue;
        }

        if line.contains("fn ") {
            current_fn = extract_fn_name(line);
            has_requires_in_fn = false;
        }
        if line.starts_with("requires") || line.contains("requires(") {
            has_requires_in_fn = true;
        }

        // 1. 循环缺少 invariant / decreases
        if line.starts_with("while ") || line == "loop {" || line.starts_with("loop ") {
            let lookahead = &lines[i..(i + 6).min(lines.len())];
            let block = lookahead.join("\n");
            if !block.contains("invariant") {
                diagnostics.push(Diagnostic {
                    file: file_str.clone(),
                    line: line_no,
                    function: current_fn.clone(),
                    category: "missing_invariant".into(),
                    severity: "error".into(),
                    message: "循环缺少 invariant，可能导致验证失败或无法归纳".into(),
                    obligation: Some("invariant".into()),
                });
            }
            if !block.contains("decreases") {
                diagnostics.push(Diagnostic {
                    file: file_str.clone(),
                    line: line_no,
                    function: current_fn.clone(),
                    category: "missing_decreases".into(),
                    severity: "warning".into(),
                    message: "循环缺少 decreases，终止性可能无法证明".into(),
                    obligation: Some("decreases".into()),
                });
            }
        }

        // 2. 除零/取模风险
        if (line.contains(" / ") || line.contains(" % ")) && !has_requires_in_fn {
            diagnostics.push(Diagnostic {
                file: file_str.clone(),
                line: line_no,
                function: current_fn.clone(),
                category: "division_risk".into(),
                severity: "warning".into(),
                message: "除法/取模前缺少 requires 约束除数非零".into(),
                obligation: Some("requires".into()),
            });
        }

        // 3. 加减溢出风险（简化过滤箭头等）
        let sanitized = line.replace("->", " ");
        if (sanitized.contains(" + ") || sanitized.contains(" - ") || sanitized.contains(" * "))
            && !has_requires_in_fn
            && !line.contains("ensures")
            && !line.contains("invariant")
        {
            diagnostics.push(Diagnostic {
                file: file_str.clone(),
                line: line_no,
                function: current_fn.clone(),
                category: "overflow_risk".into(),
                severity: "info".into(),
                message: "算术运算缺少边界 requires，建议明确无溢出条件".into(),
                obligation: Some("requires".into()),
            });
        }

        // 4. unwrap
        if line.contains(".unwrap()") {
            diagnostics.push(Diagnostic {
                file: file_str.clone(),
                line: line_no,
                function: current_fn.clone(),
                category: "unwrap_risk".into(),
                severity: "warning".into(),
                message: "发现 unwrap()，在验证/高可靠代码中应显式处理失败分支".into(),
                obligation: None,
            });
        }
    }

    let passed = !diagnostics.iter().any(|d| d.severity == "error");
    FileReport {
        file: file_str,
        diagnostics,
        passed,
    }
}

fn extract_fn_name(line: &str) -> Option<String> {
    let idx = line.find("fn ")?;
    let rest = &line[idx + 3..];
    let end = rest
        .find(|c: char| c == '(' || c == '<' || c == ' ' || c == '{')
        .unwrap_or(rest.len());
    let name = rest[..end].trim();
    if name.is_empty() { None } else { Some(name.to_string()) }
}