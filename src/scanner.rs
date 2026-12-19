use crate::model::{Diagnostic, FileReport};
use std::fs;
//修改顶部导入 use std::path::Path;
use std::path::{Path, PathBuf};

//入口函数，接收文件或目录，并返回多个文件
//原函数只扫描目录第一层，而不递归子目录
pub fn scan_path(path: &Path) -> Vec<FileReport> {
    let mut files: Vec<PathBuf> = Vec::new();

    if path.is_dir() {
        collect_rs_files(path, &mut files);
        files.sort(); // 跨子目录保持输出顺序稳定
    } else if path.is_file() {
        files.push(path.to_path_buf());
    }

    files
        .into_iter()
        .map(|p| scan_file(&p))
        .collect::<Vec<FileReport>>()
}
/*原函数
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
}*/

//递归收集目录下所有 .rs 文件
//使用迭代器链 + Option/Result，并跳过符号链接避免目录环
//添加的辅助函数
fn collect_rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(_) => return,
    };

    let mut paths: Vec<PathBuf> = entries
        .filter_map(|e| e.ok())
        .filter_map(|entry| match entry.file_type() {
            Ok(ft) if ft.is_symlink() => None, //避免符号链接死循环
            Ok(_) => Some(entry.path()),
            Err(_) => None,
        })
        .collect();

    paths.sort();

    for p in paths {
        if p.is_dir() {
            collect_rs_files(&p, out);
        } else if p.is_file()
            && p.extension().and_then(|s| s.to_str()) == Some("rs")
        {
            out.push(p);
        }
    }
}

//扫描单个文件，并生成filereport
//字符串/注释里的关键字可能干扰，后续可优化
fn scan_file(path: &Path) -> FileReport {
    let file_str = path.display().to_string();
    let content = fs::read_to_string(path).unwrap_or_default();
    //fs::read_to_string 读整个文件，失败时用 unwrap_or_default() 变成空字符串,此处待优化
    let lines: Vec<&str> = content.lines().collect();

    let mut diagnostics = Vec::new();
    let mut current_fn: Option<String> = None;
    let mut has_requires_in_fn = false;

    for (i, raw) in lines.iter().enumerate() {
        let line_no = i + 1;
        let line = raw.trim();
        if line.starts_with("//") || line.starts_with("/*") || line.starts_with("*") {
            continue;//重复代码，可优化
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
            //用 &lines[i..(i + 6).min(lines.len())] 往后看最多 6 行，这无法真正解决问题，待优化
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
            //是否有 invariant / decreases 的判断仅仅是看后续几行是否包含关键字，这可能会误报或漏报，待优化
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

//从一行代码里提取函数名
fn extract_fn_name(line: &str) -> Option<String> {
    let idx = line.find("fn ")?;
    let rest = &line[idx + 3..];
    let end = rest
        .find(|c: char| c == '(' || c == '<' || c == ' ' || c == '{')
        .unwrap_or(rest.len());
    let name = rest[..end].trim();
    if name.is_empty() { None } else { Some(name.to_string()) }
}