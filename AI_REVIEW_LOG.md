# AI Review Log

记录本项目中使用 AI 编程工具（Vibe Coding）生成初稿后，我自己发现的问题、修复方式与验证结果。原则：**不盲目接受 AI 输出，所有关键边界必须有可复现测试或命令验证。**

---

## Iteration 2 / Case 1: 递归扫描与循环不变量检测

- **位置**：`src/scanner.rs`
- **原实现/AI 初版问题**：
  1. `scan_path` 只扫描目录第一层，遗漏 `examples/nested/*.rs` 等子目录样本；
  2. 循环检测仅从 `while/loop` 行向后看固定 6 行，并用 `block.contains("invariant")` 做子串匹配。
- **实际风险**：
  - 多行 `while` 条件 + 规约写在第 7 行以后会误报缺失；
  - `// invariant i <= n` 注释或 `my_invariant` 标识符会被当成有效规约，造成漏报；
  - 固定窗口可能越界，把后续函数的 `invariant` 算到当前循环头上；
  - 不递归目录导致覆盖率不足。
- **发现方式**：人工 Review 固定窗口与 `contains` 逻辑；补充“长循环头”“注释欺骗”“后续函数串扰”及嵌套目录扫描场景。
- **人工修复**：
  - 新增 `collect_rs_files` 递归收集 `.rs`，跳过 symlink 防目录环，结果排序后用迭代器链映射为 `Vec<FileReport>`；
  - 新增 `strip_line_comment` 剥离行注释（避免字符串中的 `//` 误判）；
  - 新增 `contains_keyword` 按标识符边界匹配关键字；
  - 新增 `is_loop_start` 支持带标签循环；
  - 新增 `extract_loop_scope` 按大括号配对确定循环范围，只取循环体 `{` 之前的循环头做检查；
  - 同时支持 `invariant_except_break`。
- **验证**：`cargo run -- scan examples` 能递归扫描 `examples/nested/fail_nested.rs`；长循环头不再误报；注释里的 `invariant` 不再生效；嵌套/后续函数不串扰。
- **已知限制**：尚未做完整字符串/跨行块注释状态机与 Rust AST 解析，复杂宏/原始字符串仍属边界情况。

---

## Iteration 3 / Case 2: 报告加固与 Markdown 输出

- **位置**：`src/report.rs`、`src/main.rs`
- **AI 初版问题**：
  1. `esc()` 仅转义 `\`、`"`、`\n`，遇到 `\t`、`\r` 或控制字符会生成非法 JSON；
  2. `write_json` / `write_prompt` 使用 `let _ = fs::write(...)` 静默吞错，路径错误时 CLI 仍显示成功；
  3. 缺少面向人类评审的 Markdown 报告输出。
- **实际风险**：
  - Windows 换行或日志缩进进入 JSON 后可能变成非法 JSON；
  - CI/自动化调用无法感知报告写入失败；
  - 只有终端/JSON/Prompt，不便于直接贴到 PR 或文档里。
- **发现方式**：Review 手写 JSON 拼接与写入路径；补转义单元测试和非法路径验证。
- **人工修复**：
  - `esc()` 改为逐字符匹配，补齐 `\r`、`\t`、`\uXXXX` 控制字符转义及单元测试；
  - `write_json` / `write_prompt` / `write_markdown` 统一返回 `std::io::Result<()>`；
  - `main.rs` 捕获错误，打印到 stderr 并 `std::process::exit(1)`；
  - 新增 `write_markdown` 与 `--md` 参数，输出摘要 + 诊断表格；
  - 新增 `md_escape` 处理 Markdown 表格中的 `|` 与换行。
- **验证**：`cargo test` 通过；`--md report.md` 可生成可读报告；非法输出路径返回非零退出码。

---

## Iteration 4 / Case 3: 多行 Verus 日志解析与 note 行误判修复

- **位置**：`src/log_parser.rs`
- **AI 初版问题**：
  1. 看到 `error:` 立即生成诊断，但 `--> file.rs:line:col` 在下一行，导致诊断挂错文件/行号；
  2. 多行错误块中的 `= note:`、代码片段被拆散，`warning` 被一律标成 `error`，`error: aborting due to ...` 汇总行可能误报。
- **第一轮修复**：改为 `Pending` 状态机，先暂存头部，等 `-->` 绑定位置后再 `flush`，合并 `note` 并从代码片段提取 `fn` 名称，过滤汇总噪声行。
- **精简改造后再次翻车**：
  - 为压缩代码，延续行分支处理完 `= note:` 后未立即 `continue`；
  - 遇到 `= note: invariant missing in loop at line 8` 时，该行掉入 `looks_like_error`（因为包含 `invariant`），被误判成独立错误；
  - `cargo test` 失败：`left: 2, right: 1`；`left: 3, right: 2`。
- **定位与人工修复**：
  - 根据单测期望条数与实际差异，定位到 note 分支缺少 `continue`；
  - 在 `is_note` 分支写入 `p.note` 后立刻 `continue`；
  - 在 `looks_like_error` 开头增加防御性前缀过滤（`=` / `|` / `^` / `~` / `note:` / `help:` 一律返回 `false`）。
- **验证**：`cargo test` 6/6 通过；`sample_verus_error.log` 稳定解析为 2 条独立诊断，行号分别绑定到 4 和 7。

---

## 总结：我如何把控 AI Coding 产出

1. **AI 负责提速**：样板、CLI 参数循环、Markdown 表格拼接、初版启发式快速起稿。
2. **人工负责关键判断**：数据契约（`model.rs`）、解析状态机、边界条件、错误传播、去误报规则。
3. **测试作为护栏**：每次重构后跑 `cargo test`；新增边界必须补回归测试。
4. **记录翻车**：把 AI 偷懒/遗漏的地方写下来，避免“看起来能跑”但边界失真。