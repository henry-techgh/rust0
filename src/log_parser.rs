use crate::model::Diagnostic;
use std::fs;
use std::path::Path;

//读取一个日志文件，把里面的错误行转成 Diagnostic 列表
/*本次解决的问题：
1. error: 出现时行号还没解析，导致位置挂错；
2. --> file.rs:line:col 在下一行；
3. 多行错误块里的 = note: / 代码片段被拆散；
4. warning 被标成 error；
5. aborting due to... 这类汇总行误报*/
/*原fn parse_verus_log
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
}*/

pub fn parse_verus_log(path: &Path) -> Vec<Diagnostic> {
    let default_file = path.display().to_string();
    let content = fs::read_to_string(path).unwrap_or_default();
    parse_verus_log_text(&content, &default_file)
}

//暂存一条“正在解析中的错误块”，等 --> 位置行到了再补全
#[derive(Default)]
struct Pending {
    severity: String,
    message: String,
    note: Option<String>,
    file: Option<String>,
    line: Option<usize>,
    function: Option<String>,
}

//核心状态机：按行扫描，遇到新头部/汇总行/普通行就 flush 上一条
fn parse_verus_log_text(content: &str, default_file: &str) -> Vec<Diagnostic> {
    let mut diags = Vec::new();
    let mut cur_file = default_file.to_string();
    let mut cur_line = 0usize;
    let mut pending: Option<Pending> = None;

    for raw in content.lines() {
        let t = raw.trim();
        if t.is_empty() {
            continue;
        }

        // 1. 汇总噪声行：结束当前块，但不产生诊断
        if is_summary(t) {
            flush(&mut pending, &mut diags, &cur_file, cur_line);
            continue;
        }

        // 2. 新的 error / warning 头部
        if let Some((sev, msg)) = parse_header(t) {
            flush(&mut pending, &mut diags, &cur_file, cur_line);
            pending = Some(Pending {
                severity: sev.into(),
                message: msg,
                ..Default::default()
            });
            continue;
        }

        // 3. 位置行：--> file.rs:line:col 或裸 file.rs:line
        if let Some((f, l)) = parse_location(t) {
            if t.starts_with("-->") || !t.contains('|') {
                cur_file = f.clone();
                cur_line = l;
                if let Some(p) = pending.as_mut() {
                    p.file.get_or_insert(f);
                    p.line.get_or_insert(l);
                }
                continue;
            }
        }

        // 4. 延续行：代码片段 / note / help / caret
        if let Some(p) = pending.as_mut() {
            if let Some(name) = extract_fn(t) {
                p.function.get_or_insert(name);
            }

            let is_note = t.starts_with("= note:")
                || t.starts_with("= help:")
                || t.starts_with("note:")
                || t.starts_with("help:");

            if is_note {
                let note = t.trim_start_matches('=').trim().to_string();
                if p.note.is_none() {
                    p.note = Some(note);
                }
                continue; // 关键：note 行属于当前错误块，不要落入兜底分支
            }

            if raw.contains('|') || t.starts_with('^') || t.starts_with('~') {
                continue;
            }
        }

        // 5. 没有标准头部的兜底错误行
        if looks_like_error(t){
            flush(&mut pending, &mut diags, &cur_file, cur_line);
            diags.push(Diagnostic {
                file: cur_file.clone(),
                line: cur_line,
                function: extract_fn(t),
                category: "verus_log".into(),
                severity: "error".into(),
                obligation: infer_obligation(t),
                message: t.to_string(),
            });
            continue;
        }

        // 6. 其他普通行：结束当前块，避免串到无关日志
        flush(&mut pending, &mut diags, &cur_file, cur_line);
    }

    flush(&mut pending, &mut diags, &cur_file, cur_line);
    diags
}

/// 把暂存块落成最终 Diagnostic：合并 note，推断 obligation。
fn flush(
    pending: &mut Option<Pending>,
    diags: &mut Vec<Diagnostic>,
    fallback_file: &str,
    fallback_line: usize,
) {
    let Some(mut p) = pending.take() else {
        return;
    };

    if let Some(note) = p.note.take() {
        if !p.message.contains(&note) {
            p.message.push_str(" | ");
            p.message.push_str(&note);
        }
    }

    let obligation = infer_obligation(&p.message);
    diags.push(Diagnostic {
        file: p.file.unwrap_or_else(|| fallback_file.to_string()),
        line: p.line.unwrap_or(fallback_line),
        function: p.function,
        category: "verus_log".into(),
        severity: p.severity,
        obligation,
        message: p.message,
    });
}

fn parse_header(t: &str) -> Option<(&'static str, String)> {
    let (sev, rest) = if let Some(r) = t.strip_prefix("error") {
        ("error", r)
    } else if let Some(r) = t.strip_prefix("warning") {
        ("warning", r)
    } else {
        return None;
    };
    if !(rest.starts_with(':') || rest.starts_with('[')) {
        return None;
    }
    let msg = t.split_once(':')?.1.trim();
    if msg.is_empty() || is_summary(msg) {
        return None;
    }
    Some((sev, msg.to_string()))
}

fn parse_location(t: &str) -> Option<(String, usize)> {
    let s = t
        .trim_start_matches("-->")
        .trim_start_matches(":::")
        .trim();
    let idx = s.rfind(".rs:")?;
    let file = s[..idx + 3].split_whitespace().last()?.to_string();
    let digits: String = s[idx + 4..]
        .chars()
        .take_while(|c| c.is_ascii_digit())
        .collect();
    let line = digits.parse::<usize>().ok()?;
    Some((file, line))
}

fn is_summary(t: &str) -> bool {
    let l = t.to_ascii_lowercase();
    l.starts_with("error: aborting")
        || l.starts_with("error: could not compile")
        || l.starts_with("verification results")
}

fn extract_fn(t: &str) -> Option<String> {
    let rest = t.split("fn ").nth(1)?;
    let end = rest
        .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .unwrap_or(rest.len());
    (end > 0).then(|| rest[..end].to_string())
}

fn looks_like_error(t: &str) -> bool {
    // 防御性过滤：片段、note、help 行绝不是独立的兜底错误行
    if t.starts_with('=')
        || t.starts_with('|')
        || t.starts_with('^')
        || t.starts_with('~')
        || t.starts_with("note:")
        || t.starts_with("help:")
    {
        return false;
    }

    let l = t.to_ascii_lowercase();
    !is_summary(t)
        && (l.contains("error")
            || l.contains("postcondition")
            || l.contains("precondition")
            || l.contains("invariant")
            || l.contains("violated")
            || l.contains("assertion"))
}

fn infer_obligation(t: &str) -> Option<String> {
    let l = t.to_ascii_lowercase();
    if l.contains("postcondition") || l.contains("ensures") {
        Some("ensures".into())
    } else if l.contains("precondition")
        || l.contains("requires")
        || l.contains("overflow")
    {
        Some("requires".into())
    } else if l.contains("invariant") {
        Some("invariant".into())
    } else if l.contains("decreases") || l.contains("termination") {
        Some("decreases".into())
    } else if l.contains("assert") {
        Some("assert".into())
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]//多行错误 + --> 绑定 + note 合并 + 函数名
    fn parses_multiline_error_with_location_and_note() {
        let log = r#"
error: postcondition not satisfied
  --> examples/fail_loop_invariant.rs:4:5
   |
4  |     fn sum_to(n: u32) -> (s: u32) {
   |     ^^^^^^^
   = note: invariant missing in loop at line 8
"#;
        let diags = parse_verus_log_text(log, "fallback.log");
        assert_eq!(diags.len(), 1);
        let d = &diags[0];
        assert_eq!(d.file, "examples/fail_loop_invariant.rs");
        assert_eq!(d.line, 4);
        assert_eq!(d.severity, "error");
        assert_eq!(d.obligation.as_deref(), Some("ensures"));
        assert_eq!(d.function.as_deref(), Some("sum_to"));
        assert!(d.message.contains("postcondition not satisfied"));
        assert!(d.message.contains("invariant missing in loop at line 8"));
    }

    #[test]//两条连续错误不串台
    fn parses_consecutive_errors_without_cross_contamination() {
        let log = r#"
error: postcondition not satisfied
  --> examples/a.rs:4:5
   = note: missing loop invariant
error: possible arithmetic overflow
  --> examples/b.rs:7:22
"#;
        let diags = parse_verus_log_text(log, "fallback.log");
        assert_eq!(diags.len(), 2);
        assert_eq!(diags[0].file, "examples/a.rs");
        assert_eq!(diags[1].file, "examples/b.rs");
        assert_eq!(diags[1].line, 7);
        assert_eq!(diags[1].obligation.as_deref(), Some("requires"));
    }

    #[test]//两条连续错误不串台
    fn parses_warning_and_assertion_and_ignores_summary() {
        let log = r#"
warning: unused variable
  --> src/lib.rs:10:9
error[E0308]: assertion failed
  --> src/lib.rs:12:5
   = note: assert(x > 0)
error: aborting due to 1 previous error
"#;
        let diags = parse_verus_log_text(log, "fallback.log");
        assert_eq!(diags.len(), 2);
        assert_eq!(diags[0].severity, "warning");
        assert_eq!(diags[1].obligation.as_deref(), Some("assert"));
    }

    #[test]//裸位置兜底
    fn bare_location_and_error_line_fallback() {
        let log = r#"
examples/raw.rs:3:1
error: invariant violated
error: aborting due to 1 previous error
"#;
        let diags = parse_verus_log_text(log, "fallback.log");
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].file, "examples/raw.rs");
        assert_eq!(diags[0].line, 3);
        assert_eq!(diags[0].obligation.as_deref(), Some("invariant"));
    }
}
