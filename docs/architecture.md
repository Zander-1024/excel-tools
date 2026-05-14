# excel-tools 架构设计

## 分层

```text
CLI 层
  ↓
应用服务层
  ↓
统一表格模型
  ↓
格式 Adapter 层
  ↓
文件系统 / CSV / Excel / ZIP
```

## 模块规划

```text
src/
  main.rs              # 入口，只调用 cli::run
  cli.rs               # clap 命令定义和命令分发
  error.rs             # AppError 与 Result
  model.rs             # WorkbookMeta、SheetMeta、TableView、CellValue
  range.rs             # CellRef、CellRange、行列选择解析
  render.rs            # 终端表格渲染
  workbook.rs          # WorkbookReader / WorkbookWriter trait
  formats/
    mod.rs
    detect.rs          # 根据扩展名识别格式
    csv.rs             # CSV/TSV adapter
    excel.rs           # Excel adapter
    guard.rs           # XLSX 复杂对象检测
```

## 数据模型

```rust
pub struct WorkbookMeta {
    pub sheets: Vec<SheetMeta>,
}

pub struct SheetMeta {
    pub name: String,
    pub rows: usize,
    pub cols: usize,
}

pub struct TableView {
    pub sheet_name: String,
    pub total_rows: usize,
    pub total_cols: usize,
    pub sheet_names: Vec<String>,
    pub rows: Vec<Vec<CellValue>>,
}

pub enum CellValue {
    Empty,
    Text(String),
    Number(String),
    Bool(bool),
}
```

内部数据保持简单字符串化表示，CLI 第一阶段不承担公式计算和类型推断职责。

## 核心 trait

```rust
pub trait WorkbookReader {
    fn metadata(&self) -> Result<WorkbookMeta>;
    fn read_preview(&mut self, sheet: Option<&str>, max_rows: usize, max_cols: usize) -> Result<TableView>;
    fn read_range(&mut self, sheet: Option<&str>, range: CellRange) -> Result<TableView>;
}

pub trait WorkbookWriter {
    fn update_range(&mut self, sheet: Option<&str>, start: CellRef, values: Vec<Vec<CellValue>>) -> Result<()>;
    fn save_as(&mut self, output: &Path) -> Result<()>;
}
```

## 调用链

### `preview`

```text
main
  -> cli::run
  -> detect::detect_format
  -> formats::<adapter>::open
  -> adapter.read_preview
  -> render::render_table_view
```

### `read --range`

```text
main
  -> cli::run
  -> range::parse_a1_range
  -> detect::detect_format
  -> formats::<adapter>::open
  -> adapter.read_range
  -> render::render_table_view
```

### `update`

```text
main
  -> cli::run
  -> range::parse_a1_range
  -> read values csv
  -> detect::detect_format
  -> formats::<adapter>::open_mut
  -> adapter.update_range
  -> atomic save_as
```

## Adapter 约束

- Adapter 对外只返回统一模型。
- Adapter 内部负责格式细节和库调用。
- CSV/TSV adapter 的 sheet name 固定为文件名或 `Sheet1`。
- XLSX adapter 打开前必须调用 guard。
- 写入 adapter 必须优先输出到新文件，只有显式 `--in-place` 才允许覆盖。

## Guard 设计

`formats::guard` 提供：

```rust
pub fn ensure_regular_xlsx(path: &Path) -> Result<()>;
pub fn is_blocked_ooxml_path(path: &str) -> Option<&'static str>;
```

`ensure_regular_xlsx` 使用 `zip` 枚举 XLSX 内部文件路径。一旦命中复杂对象路径，返回明确错误。

## 渲染设计

`render` 只接收 `TableView`，不读文件、不解析命令参数。

输出格式：

```text
Sheet: Sheet1 | rows: 100 | cols: 12 | sheets: 3
┌────┬────┐
│ A  │ B  │
├────┼────┤
│ .. │ .. │
└────┴────┘
Sheets: *Sheet1, Sheet2, Sheet3
```

## 安全约束

- 不处理复杂 Excel 对象。
- 不自动覆盖输入文件。
- 不跟随外部链接。
- 不解压文件到磁盘。
- ZIP 只枚举条目，不释放内容。
- 错误默认不暴露系统敏感路径之外的信息。

## 演进路线

1. CSV/TSV preview、sheets、range read。
2. XLSX preview、sheets、range read、guard。
3. CSV/TSV update。
4. XLSX update with output file。
5. 更多格式只读支持。
