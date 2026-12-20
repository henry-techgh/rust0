# Product Feedback

记录在搭建/使用 Verus 验证与自研诊断工具过程中的真实痛点与改进建议。

---

## 1. Windows 下 WSL / Verus 环境门槛高

- **真实体验**：
  - 在 Windows PowerShell 中执行 `wsl --install -d Ubuntu` 返回 `已禁止 (403)`，网络/策略限制导致环境起不来；
  - Verus 原生 Windows 工具链配置成本高，源码编译耗时长，依赖 Z3/LLVM 较重；
  - 由于这是刚开始两天的项目，大量时间会消耗在装环境而不是理解验证/做工具。
- **建议**：
  - 提供**零配置预编译包**（Windows 原生或一键 Docker/Codespaces 镜像）；
  - 区分“完整 SMT 验证”和“轻量离线契约预检”，允许先用静态规则跑通学习/CI 闭环；
  - 文档给出最快 5 分钟可复现路径（明确推荐 WSL/Docker/云环境）。

---

## 2. Verus 输出缺少轻量结构化诊断

- **真实体验**：
  - 原始输出以多行可读文本为主：`error:` 与 `--> file:line:col` 分离，`= note:`、代码片段、caret 混在一起；
  - 缺少稳定的 `severity / file / line / function / obligation` 字段。
- **建议**：
  - 提供官方或稳定的 JSON / short diagnostic 输出格式；
  - 检测中显式区分 `requires / ensures / invariant / decreases / assert` 等 obligation 类型；

---

## 3. AI 修复缺少最小上下文 Prompt

- **真实体验**：
  - 直接把整个文件贴给 AI，容易乱改无关逻辑、编造不变量，甚至只改表面语法；
  - 真正需要给 AI 的是：失败函数的最小片段、错误类型/行号、以及“最小修改 + 说明改了哪些规约”的约束。
- **建议**：
  - 工具自动生成**最小上下文 Prompt**（只含失败函数 + 相关诊断 + 禁止改动范围）；
  - 修复后自动重新跑验证/静态检查并对比 diff；
  - 对 AI 输出做基本门禁：是否新增 `unwrap`、是否删改无关函数、是否真的声明了 `invariant/decreases`。

---

## 4. 对当前自研原型 `my_project` 自身的体验反馈

- 目前是行级 + 大括号配对启发式，不是完整 AST；字符串原始字面量、跨行块注释仍有边界误判风险；
- 尚未直接调用真实 `verus` 子进程，日志解析用离线 fixture 验证；
- **下一步改进**：
  1. 用 `syn` 或 tree-sitter 做 AST 级循环/规约定位；
  2. 增加 `runner` 封装真实 `verus` 命令并复用 `log_parser`；
  3. 增加 `--baseline` 对比上次报告，突出新增诊断；