# AGENTS.md（xyq-base）

`base` 是 xyq 的共享数据模型 crate（独立仓库，在主仓库里作为 `crates/base` 子模块）。
本文件只约定本仓库内的协作方式；设计讨论与改动纪律同样遵循 xyq 主仓库的 `AGENTS.md`。

## 构建与测试

```bash
cargo test
```

## 模块职责

| 文件 | 放什么 | 不放什么 |
|---|---|---|
| `src/instrument.rs` | `Market`、`StockCode`、`ContractInfo` | 源前缀解析（THS `USHA`/`USZA`、东财 `stockId` 等留在各数据源 crate） |
| `src/data.rs` | 行情模型 `Bar`/`Tick`/`Tick10`/`L2Order`/`OrderBookSnapshot`/`DepthLevel` | 协议字段解析（在 `data-ths` / `feed-em` 等） |
| `src/account.rs` | 账户、持仓、`Order`、`Transaction` | 撮合/订单状态机（执行引擎范围） |
| `src/order.rs` | 订单请求/回报契约与枚举 | 同上 |
| `src/traits.rs`、`src/indicators/` | 指标 trait 与指标实现 | 业务策略 |
| `src/errors.rs` | `TaError` | — |

## 约定

- **`Market` 必须显式指定**：`Market` 不实现 `Default`；`StockCode`、`Tick`、`Tick10`、
  `L2Order`、`OrderBookSnapshot`、`Position` 等含 `code` 的结构也不实现 `Default`。
  构造时显式给 `code`；解析器里用局部变量收字段、最后一次性构造结构体。
- **`StockCode` 是唯一身份**：
  - 字符串形式 `{code}.{TAG}`，标签 `SH`/`SZ`/`BJ`/`HK`；
  - 唯一创建入口 `StockCode::parse` / `StockCode::new`，负责校验 + canonical 化
    （大写、数字码按市场补零：沪深京 6 位、港股 5 位）；
  - `Display` 与 `parse` 严格互逆；
  - `Market` 判别值：`SZSE=1`、`SSE=2`、`BJSE=3`、`HKEX=4`（`#[repr(u8)]`，serde 线上编码）。
- **源特有前缀解析不进 base**：THS/东财/通达信各自在源包内剥前缀后调 `StockCode::new`。
- **不要随意给结构加 `Default`**：没有"无标的"的行情/持仓对象；需要初始值就显式写。
- **最小改动**：只改用户明确要求的部分；新增 struct/enum/字段/方法/测试前先问。
- 字段注释里的 `"1"`/`"10"` 等编号对应 THS 协议 field_id，改动时保持可对照。

## 与主仓库文档的关系

- 市场数据模型与标的身份设计见主仓库 `docs/design/03-market_data_model.md`。
- `model` 模块已改名为 `data`（`base::data`）；`StockCode` 已从 `[u8; 6]` + u64 打包演进为
  `{ code: String, market: Market }`，不要再按旧布局写注释或代码。
