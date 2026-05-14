# excel-tools 设计文档

## 背景

Agent 在处理表格文件时经常需要先理解文件结构，再读取少量样本数据，最后对局部区域执行精确操作。直接把完整 Excel 或 CSV 内容展开到上下文中会造成输出过大、定位困难，并可能误处理包含图表、图片或嵌入对象的复杂文件。

`excel-tools` 的目标是提供一个可脚本化、输出稳定、默认安全的 CLI 工具，让 Agent 能用少量命令完成表格探查、读取和更新。

## 设计目标

1. 默认安全：只处理常规二维表格。
2. 输出克制：默认最多展示 10 行、20 列。
3. 结构明确：始终展示表名、表数量、当前表行列统计。
4. 可组合：命令输出适合 Agent 和终端用户阅读。
5. 可扩展：文件格式通过 adapter 扩展，不把格式细节泄露到 CLI 层。

## 非目标

- 不作为完整 Excel 编辑器。
- 不渲染图表、图片、批注或富文本样式。
- 不保留复杂工作簿对象。
- 不计算复杂公式。
- 不自动修复损坏文件。

## 用户场景

### 快速预览

```bash
excel-tools preview budget.xlsx
```

用于了解默认表的前几行和前几列，同时知道完整行列规模和有哪些表。

### 查看工作簿表名

```bash
excel-tools sheets budget.xlsx
```

用于选择后续命令要操作的表。

### 精确读取

```bash
excel-tools read budget.xlsx --sheet Summary --range A1:F20
```

用于读取局部区域，避免输出整张表。

### 局部更新

```bash
excel-tools update budget.xlsx --sheet Summary --range B2:C3 --values patch.csv --output budget.updated.xlsx
```

用于将小块数据写回目标区域。默认不覆盖原文件。

## 文件格式策略

CSV/TSV 被抽象为单表工作簿。Excel/ODS 被抽象为多表工作簿。CLI 层只处理统一模型，不感知底层文件格式。

第一阶段优先支持：

- CSV/TSV 读取。
- XLSX 读取。
- 表名查询。
- 区域读取。
- 终端表格渲染。

后续支持：

- CSV/TSV 更新。
- XLSX 更新。
- XLS/ODS 只读能力。

## 安全策略

XLSX 是 ZIP 容器。读取前先扫描内部路径，若发现复杂对象路径则拒绝处理。

拒绝路径包括：

```text
xl/charts/
xl/drawings/
xl/media/
xl/embeddings/
xl/ctrlProps/
xl/activeX/
xl/vmlDrawings/
```

拒绝原因必须直接展示给调用方，方便 Agent 决定是否换用人工处理或其他工具。

## 展示策略

输出分为：

1. 元信息文本。
2. `comfy-table` 渲染的表格。
3. 表列表文本。

默认限制：

- `--rows` 默认 10。
- `--cols` 默认 20。
- 只展示实际有效数据。
- 总行数和总列数按当前表有效区域计算。

## 错误策略

错误信息需要满足：

- 清楚说明失败阶段。
- 清楚说明文件路径或表名。
- 清楚说明是否由于安全限制拒绝。
- 不输出 Rust backtrace，除非用户设置调试环境变量。

## 测试策略

- 单元测试覆盖区域解析、列名转换、格式识别、安全路径检测。
- 集成测试覆盖 CLI 输出。
- 使用临时 CSV 文件构造最小可重复场景。
- XLSX 安全检测通过构造 ZIP 路径测试，不依赖复杂 fixture。
