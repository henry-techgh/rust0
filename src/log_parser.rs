use crate::model::Diagnostic;
use std::fs;
use std::path::Path;

//读取一个日志文件，把里面的错误行转成 Diagnostic 列表
pub fn parse_verus_log(path: &Path) -> Vec<Diagnostic> {
    let file_str = path.display().to_string();
    let content = fs::read_to_string(path).unwrap_or_default();
    let lines: Vec<&str> = content.lines().collect();
    let mut diagnostics = Vec::new();
    let mut current_file = file_str.clone();
    let mut current_line = 0usize;

    for raw in lines {
        let line = raw.trim();
        if line.is_empty() { continue; }

        // 粗提取 file.rs:line:col
        if let Some(pos) = line.find(".rs:") {
            let before = &line[..pos + 3];
            let file_part = before.split_whitespace().last().unwrap_or(before);
            current_file = file_part.to_string();
            let rest = &line[pos + 4..];
            let line_num: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
            if let Ok(n) = line_num.parse::<usize>() {
                current_line = n;
            }
        }

        if line.contains("error") || line.contains("postcondition") || line.contains("invariant") || line.contains("assertion failed") {
            let obligation = if line.contains("postcondition") || line.contains("ensures") {
                Some("ensures".into())
            } else if line.contains("precondition") || line.contains("requires") {
                Some("requires".into())
            } else if line.contains("invariant") {
                Some("invariant".into())
            } else if line.contains("assert") {
                Some("assert".into())
            } else {
                None
            };

            diagnostics.push(Diagnostic {
                file: current_file.clone(),
                line: current_line,
                function: None,
                category: "verus_log".into(),
                severity: "error".into(),
                message: line.to_string(),
                obligation,
            });
        }
    }
    diagnostics
}