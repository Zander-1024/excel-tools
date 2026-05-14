# excel-tools

`excel-tools` 是一个面向 Agent 和终端用户的表格文件 CLI 工具，用于安全地读取、预览和更新常规表格数据。

## 目标

- 在终端中以表格样式展示 Excel、CSV、TSV 等常见表格文件。
- 默认只预览最多 10 行、20 列有效数据，避免大文件输出淹没上下文。
- 明确展示当前表的总行数、总列数，以及工作簿中的表数量和表名。
- 支持按行、按列、按区域读取数据。
- 支持更新指定区域的数据。
- 拒绝处理包含图表、图片、多媒体、嵌入对象或控件的复杂 Excel 文件。

## 当前支持范围

| 格式 | 读取 | 更新 | 说明 |
| --- | --- | --- | --- |
| CSV | 支持 | 计划支持 | 视为单表文件 |
| TSV | 支持 | 计划支持 | 视为单表文件 |
| XLSX | 支持 | 计划支持 | 处理前执行复杂对象检测 |
| XLS | 计划支持读取 | 不支持 | 老格式只读 |
| XLSM | 默认拒绝写入 | 不支持 | 后续可设计只读模式 |
| ODS | 计划支持读取 | 暂不支持 | 由读取库能力决定 |

## 安装与开发

```bash
cargo check
cargo test
cargo run -- preview examples/sample.csv
```

## CLI 设计

```bash
excel-tools preview <file> [--sheet <name>] [--rows 10] [--cols 20] [--format table|md|json]
excel-tools sheets <file>
excel-tools read <file> [--sheet <name>] [--rows 1,3,5] [--cols A,C,F]
excel-tools read <file> [--sheet <name>] --range A1:D20 [--format table|md|json]
excel-tools update <file> --sheet Sheet1 --range B2:C3 --values values.csv --output updated.xlsx
```

## 输出约定

预览输出包含三部分：

1. 当前表元信息：表名、总行数、总列数、总表数。
2. 带行号的数据表。
3. 所有表名列表，并标记当前表。

输出格式：

- `table`：适合人类终端阅读，长单元格按 `--max-cell-width` 换行。
- `md`：适合 LLM 直接阅读，使用 Markdown 表格，长单元格用 `<br>` 换行。
- `json`：适合 Agent 精确解析，保留原始单元格内容，并包含行号和合并单元格元数据。

合并单元格处理：

- 数据表保持矩形结构。
- 合并区域的值保留在左上角单元格，区域内其他单元格保持为空。
- `json` 输出包含 `merged_cells` 字段，表达精确合并区域和值。
- `table` 和 `md` 输出在表格后追加 `Merged cells: ...` 摘要，不模拟真正的 rowspan/colspan。

默认预览限制：

- 最多 10 行。
- 最多 20 列。
- 文件中不足对应数量时只展示实际有效数据。

## 安全限制

Excel 文件在读取或写入前必须检查内部结构。发现以下内容时拒绝处理：

- 图表
- 图片
- 音频或视频
- 嵌入对象
- ActiveX 或表单控件
- VML 绘图
- 未知复杂 OOXML 关系

工具采用 fail closed 策略：不能确认是常规表格时，不继续处理。

## 依赖

- `clap`：CLI 参数解析
- `calamine`：读取 Excel/ODS 文件
- `csv`：读取 CSV/TSV 文件
- `comfy-table`：终端表格渲染
- `zip`：检查 XLSX 内部结构
- `umya-spreadsheet`：后续写入 XLSX
- `anyhow` / `thiserror`：错误处理
