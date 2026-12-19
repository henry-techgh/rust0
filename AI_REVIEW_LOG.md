## Iteration 2: Recursive scanning + loop invariant detection

- 原实现问题 1：`scan_path` 只扫目录第一层，遗漏 `examples/nested/*.rs`。
  - 修复：新增 `collect_rs_files` 递归收集 `.rs`，过滤 symlink 防环，结果排序后用迭代器链映射为 `Vec<FileReport>`。
- 原实现问题 2：循环检测固定向后看 6 行，且 `contains("invariant")` 会被注释/标识符误导，嵌套循环还可能串扰。
  - 修复：按大括号配对确定循环范围，只提取循环头检查 `invariant`/`invariant_except_break`/`decreases`；增加行注释剥离与标识符边界关键字匹配。
- 验证：`cargo run -- scan examples` 能递归扫描 `examples/nested/fail_nested.rs`；注释里的 `invariant` 不再被误认为有效规约。
- 已知限制：尚未做完整字符串/跨行块注释状态机与 Rust AST 解析，复杂宏/原始字符串仍属边界情况。