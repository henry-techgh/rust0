# Contract & Log Diagnostic CLI (`my_project`)

> A zero-dependency Rust CLI prototype for static Verus-style contract scanning, offline Verus log parsing, and AI-assisted repair prompt generation.

仓库地址：https://github.com/henry-techgh/rust0

## 1. 项目定位

面向形式化验证/Rust 契约代码的轻量诊断工具，解决三个实际工作流问题：
1. **环境重、上手慢**：在 Windows/受限网络下完整部署 WSL + Verus + SMT 成本高，缺少先行的轻量静态预检;
2. **原始输出不结构化**：Verus/rustc 风格日志以多行人类可读文本为主，难以直接进入 CI 或自动修复流程;
3. **AI 修复缺最小上下文**：直接把整文件丢给 AI 容易乱改无关逻辑

本项目采用**零外部 crate 依赖**（纯 `std`）实现，保证秒级编译和离线可运行；重点展示 Rust 工程基础、契约/验证概念理解、以及 AI Coding 产出质量把控。

## 2. 核心功能

- **静态契约扫描 (`scan`)**
  - 递归扫描目录下所有 `.rs` 文件
  - 识别 `requires` / `ensures` / `invariant` / `decreases`
  - 按大括号配对提取完整循环块，仅检查循环头
  - 去除行注释，按标识符边界匹配关键字（避免 `// invariant`、`my_invariant` 误报）
  - 风险检查：循环缺不变量/终止性、除零/取模缺 `requires`、算术溢出风险、`.unwrap()`
- **Verus 风格日志解析 (`parse-log`)**
  - 轻量 `Pending` 状态机，聚合多行错误块
  - 将 `--> file.rs:line:col` 绑定到对应 `error/warning` 头部
  - 合并 `= note:` / `= help:`，从代码片段提取 `fn` 函数名
  - 过滤 `aborting due to`、`verification results` 等噪声
- **多形态报告输出**
  - 终端摘要
  - 结构化 JSON（完整转义 `\r \t` 与控制字符，写文件失败返回非零退出码）
  - Markdown 报告（`--md`，摘要 + 表格，`md_escape` 处理竖线/换行）
  - AI 修复 Prompt（`--prompt`，强调最小修改与规约说明）

## 3. 架构

```text
CLI args (src/main.rs)
   ├── scan <path>       ──> scanner.rs ──> Vec<FileReport> (model.rs)
   └── parse-log <file>  ──> log_parser.rs ──> Vec<Diagnostic> (model.rs)
                                   │
                                   ▼
                 report.rs: terminal / JSON / Markdown / AI Prompt
```
### 各文件详情
| 文件 | 职责 |
|---|---|
| `src/model.rs` | 数据协议：`Diagnostic`、`FileReport` |
| `src/scanner.rs` | 递归找 `.rs`、静态契约与风险启发式扫描、循环头大括号配对 |
| `src/log_parser.rs` | `Pending` 状态机解析多行 Verus 风格日志 |
| `src/report.rs` | 终端 / JSON / Markdown / AI Prompt 输出与错误传播 |
| `src/main.rs` | 命令行路由与参数解析（`--json` / `--md` / `--prompt`） |
| `examples/` | 通过/失败样本与离线日志 fixture |

## 4.快速开始
### 4.1 环境要求

- Rust stable（`rustc` / `cargo` 已加入 PATH）
- Windows / Linux / macOS 均可，**无需 WSL、Docker 或外部 crate 依赖**
- 无需提前安装 Verus：日志解析支持离线 fixture，静态扫描直接读取 `.rs` 源码

### 4.2 运行测试
```powershell
cargo test
```
### 4.3 静态扫描 + 三种输出

```powershell
cargo run -- scan examples --json report.json --md report.md --prompt fix_prompt.txt
```

- 递归扫描 examples/ 下所有 .rs 文件（含 examples/nested/）；
- 检查循环缺少 invariant / decreases、除零/取模、溢出风险、.unwrap() 等；

### 4.4 解析离线 Verus 风格错误日志

- 预期将 sample_verus_error.log 解析为 2 条独立诊断（分别对应 fail_loop_invariant.rs:4 和 fail_overflow.rs:7）
```powershell

cargo run -- parse-log examples/sample_verus_error.log --json log_report.json --md log_report.md --prompt log_prompt.txt
```

### 4.5 输出示例（终端摘要）

=== Static Contract Scan ===
[FAIL(static)] examples\fail_loop_invariant.rs (2 issues)
  L8 [error][missing_invariant] 循环缺少 invariant，可能导致验证失败或无法归纳 (fn: sum_to)
  L8 [warning][missing_decreases] 循环缺少 decreases，终止性可能无法证明 (fn: sum_to)

=== Verus Log Diagnostics (2) ===
  examples/fail_loop_invariant.rs:4 [verus_log] postcondition not satisfied | note: invariant missing in loop at line 8
  examples/fail_overflow.rs:7 [verus_log] possible arithmetic overflow

## 5. 迭代记录
- v0.1.0-prototype：零依赖可运行原型（固定窗口启发式 + 简单日志解析 + 终端/JSON/Prompt）
-  后续迭代：
	1. scanner: 递归目录扫描（跳 symlink）+ 大括号配对循环头 + 注释清理 + 标识符边界关键字
	2. report: JSON 完整转义 + io::Result 错误传播 + --md Markdown 报告
	3. log_parser: Pending 多行状态机 + note 合并 + 函数名提取 + 汇总行过滤 + 单测修复
- 详细过程见 AI_REVIEW_LOG.md

## 6. AI Coding 质量把控
- 本项目使用 AI 编程工具（Cursor/Claude Code 等）加速初稿与样板生成，但所有数据契约、解析边界、状态机不变式和错误处理均经过人工 Review 与回归测试。典型翻车与修复记录见：
- AI_REVIEW_LOG.md
- PRODUCT_FEEDBACK.md

## 7. 已知限制与下一步
- 当前静态扫描为行级 + 简单括号配对启发式，不是完整 Rust AST；原始字符串、跨行块注释、宏展开仍属边界情况。
- 尚未直接拉起真实 verus 二进制；设计上可在 runner 层通过 std::process::Command 封装并复用现有日志解析器。
- 下一步：引入 AST（syn/tree-sitter）、可选真实 Verus runner。

## 8. 演示截图

### 单元测试全部通过
![scan report](docs/screenshots/01-cargo-test.png)

### 静态契约扫描与 Markdown 报告
![scan report](docs/screenshots/02-scan-report.png)

### Verus 风格日志解析
![parse log](docs/screenshots/03-parse-log-report.png)
