# base

xyq 的共享数据模型层：标的身份、行情数据模型、订单/账户模型、指标与错误类型。
不依赖任何具体数据源（THS / 东财 / 回放），协议相关的解析留在各数据源 crate。

## 模块

| 模块 | 内容 |
|---|---|
| `instrument` | `Market`（交易所枚举）、`StockCode`（市场 + canonical 代码）、`ContractInfo` |
| `data` | 行情模型：`Bar`、`Tick`、`Tick10`、`L2Order`、`OrderBookSnapshot`、`DepthLevel` |
| `account` | `Account`、`Position`、`PositionView`、`Order`、`Transaction`、`CashBalance` 等 |
| `order` | `OrderRequest`、`OrderReport`、`OrderSide` / `OrderType` / `OrderStatus` / `TimeInForce` |
| `traits` | 指标 trait：`Open` / `High` / `Low` / `Close` / `Volume` / `Next` / `Update` 等 |
| `indicators` | 技术指标实现（TA-lib 风格） |
| `errors` | `TaError` |

## 标的身份（`instrument`）

```rust
pub struct StockCode {
    code: String,     // canonical：ASCII、字母大写、数字码按市场宽度左补零
    market: Market,   // SZSE=1 / SSE=2 / BJSE=3 / HKEX=4
}
```

- 字符串形式：`{code}.{TAG}`，标签为 `SH` / `SZ` / `BJ` / `HK`，如 `600519.SH`、`00700.HK`。
- 创建入口：`StockCode::parse(&str)`（`FromStr` 同）或 `StockCode::new(&str, Market)`，
  负责校验与 canonical 化，失败返回 `Result<_, String>`。
- `Display` 与 `parse` 互逆；`code()` 返回 `&str`，`market()` 返回 `Market`。
- 不设长度上限；将来需要 `Copy` / 指针比较时可把 `code` 换成 interned 字符串（如 `Ustr`）。
- `Market` 必须显式指定，没有 `Default`；`StockCode`、`Tick` 等含 `code` 的结构也没有 `Default`。

## 使用

作为 git 依赖引用（`branch = "main"`）：

```toml
[dependencies]
base = { git = "https://github.com/fqhhy/xyq-base.git", branch = "main" }
```

在 xyq 主仓库中它同时是 `crates/base` 子模块，由根 `Cargo.toml` 的
`[patch."https://github.com/fqhhy/xyq-base.git"]` 指向子模块副本。

## 测试

```bash
cargo test
```

## 设计文档

`03-market_data_model.md`（在 xyq 主仓库 `docs/design/` 下）：市场数据模型与身份设计。
