//! 标的基础信息：市场、标的身份、合约属性。
//!
//! 与 `data.rs`（行情数据）分工：这里放"标的是谁、有什么交易属性"，不参与
//! 行情推送。设计见 `docs/design/03-market_data_model.md` 3.4 / 5。

use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use std::fmt;
use std::str::FromStr;
use ustr::Ustr;

/// 交易所，标点所在交易所：上海证券交易所、深圳证券交易所、北京证券交易所、香港证券交易所
///
/// 判别值即 [`StockCode`] 的 `market` 字段（见 `docs/design/03-market_data_model.md`
/// 3.4 的编号表）：1=深、2=沪、3=北、4=港。其余为预留未定义市场，接入时再登记。
#[repr(u8)]
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub enum Market {
    /// 深圳（SZSE）
    SZSE = 1,
    /// 上海（SSE）
    SSE = 2,
    /// 北京/北交所（BJSE）
    BJSE = 3,
    /// 香港（HKEX）
    HKEX = 4,
}

/// 标的身份 = 市场 + 代码字符串。
///
/// - `market`：所属交易所（[`Market`]）；
/// - `code`：canonical 代码（ASCII、字母大写、数字码按市场宽度左补零，如 `"600519"`、
///   `"000001"`；不带市场后缀）。
///
/// 字符串形式（落盘/日志/跨进程）为 `{code}.{TAG}`，如 `"600519.SH"`、`"000001.SZ"`。
/// **唯一创建入口**是 [`StockCode::parse`]（或 `FromStr`）：负责校验 + canonical 化，
/// 失败返回错误、不兜底。各数据源的**源特有前缀**（THS `USHA`/`USZA` 等）在各自包内
/// 剥掉后调本入口；base 不解析源前缀。
///
/// 不设长度上限；`code` 是 interned 字符串（`Ustr`，8 字节、`Copy`、比较是
/// 指针相等、哈希用预计算值），同一代码全局只存一份。
#[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct StockCode {
    /// canonical 代码（ASCII，字母大写，interned）。
    code: Ustr,
    /// 所属交易所。
    market: Market,
}

impl StockCode {
    /// 唯一创建 API：校验 + 规范化。
    ///
    /// 规则：
    /// - `code` 非空、仅 ASCII 字母/数字/`.`/`-`；空白与 `:` 拒绝；
    /// - 字母统一大写；
    /// - 纯数字码按市场宽度左补零（沪深京 6 位、港股 5 位）；
    /// - `market` 任意 [`Market`] 合法。
    pub fn new(code: &str, market: Market) -> Result<Self, String> {
        let code = code.trim();
        if code.is_empty() {
            return Err("stock code is empty".to_string());
        }
        if let Some(b) = code.bytes().find(|b| !(b.is_ascii_alphanumeric() || *b == b'.' || *b == b'-')) {
            return Err(format!("invalid char in stock code: {b:?}"));
        }
        let code = if code.bytes().any(|b| b.is_ascii_lowercase()) { Cow::Owned(code.to_ascii_uppercase()) } else { Cow::Borrowed(code) };
        if code.bytes().all(|b| b.is_ascii_digit()) {
            let width = match market { Market::HKEX => 5, _ => 6 };
            if code.len() > width {
                return Err(format!("stock code too long: {} > {width}", code.len()));
            }
            if code.len() < width {
                let padded = format!("{}{}", "0".repeat(width - code.len()), code);
                return Ok(Self { code: Ustr::from(&padded), market });
            }
        }
        Ok(Self { code: Ustr::from(code.as_ref()), market })
    }

    /// 解析 `{code}.{TAG}`（按**最后一个** `.` 切分，支持 `BRK.B.NYSE` 这类代码）。
    pub fn parse(s: &str) -> Result<Self, String> {
        let s = s.trim();
        let (code, tag) = s.rsplit_once('.').ok_or_else(|| "missing market suffix".to_string())?;
        let market = if tag.eq_ignore_ascii_case("SZ") {
            Market::SZSE
        } else if tag.eq_ignore_ascii_case("SH") {
            Market::SSE
        } else if tag.eq_ignore_ascii_case("BJ") {
            Market::BJSE
        } else if tag.eq_ignore_ascii_case("HK") {
            Market::HKEX
        } else {
            return Err(format!("unknown market tag: {tag}"));
        };
        Self::new(code, market)
    }

    /// 所属交易所。
    pub fn market(&self) -> Market {
        self.market
    }

    /// canonical 代码。
    pub fn code(&self) -> &str {
        self.code.as_str()
    }
}

impl FromStr for StockCode {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        StockCode::parse(s)
    }
}

impl fmt::Display for StockCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let tag = match self.market {
            Market::SZSE => "SZ",
            Market::SSE => "SH",
            Market::BJSE => "BJ",
            Market::HKEX => "HK",
        };
        write!(f, "{}.{}", self.code.as_str(), tag)
    }
}

impl fmt::Debug for StockCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

/// 标的基础信息。
#[derive(Clone, Copy, Debug, Default)]
pub struct ContractInfo {
    /// 是否 T+0（true=T+0, false=T+1）。
    pub is_t0: bool,
    /// 整手（A股 100）。
    pub lot_size: f64,
    /// 最小变动价位。
    pub price_tick: f64,
}

#[cfg(test)]
mod market_tests {
    use super::Market;

    #[test]
    fn discriminants() {
        assert_eq!(Market::SZSE as u8, 1);
        assert_eq!(Market::SSE as u8, 2);
        assert_eq!(Market::BJSE as u8, 3);
        assert_eq!(Market::HKEX as u8, 4);
        assert_eq!(std::mem::size_of::<Market>(), 1);
    }
}

#[cfg(test)]
mod stock_code_tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn new_and_display() {
        assert_eq!(StockCode::parse("600519.SH").unwrap().to_string(), "600519.SH");
        assert_eq!(StockCode::parse("000001.SZ").unwrap().to_string(), "000001.SZ");
        assert_eq!(StockCode::parse("830001.BJ").unwrap().to_string(), "830001.BJ");
        assert_eq!(StockCode::parse("700.HK").unwrap().to_string(), "00700.HK");
    }

    #[test]
    fn accessors() {
        let c = StockCode::parse("600519.SH").unwrap();
        assert_eq!(c.market(), Market::SSE);
        assert_eq!(c.code(), "600519");
        assert_eq!(StockCode::parse("000001.SZ").unwrap().market(), Market::SZSE);
        assert_eq!(StockCode::parse("830001.BJ").unwrap().market(), Market::BJSE);
        assert_eq!(StockCode::parse("920001.BJ").unwrap().market(), Market::BJSE);
        assert_eq!(StockCode::parse("00700.HK").unwrap().market(), Market::HKEX);
        assert_eq!(StockCode::parse("00700.HK").unwrap().code(), "00700");
    }

    #[test]
    fn contract_info_t0_default_and_lookup() {
        let mut contracts: HashMap<StockCode, ContractInfo> = HashMap::new();
        let sse = StockCode::parse("600519.SH").unwrap();

        // 未收录默认 T+1
        assert!(!contracts.get(&sse).map(|i| i.is_t0).unwrap_or(false));

        contracts.insert(sse.clone(), ContractInfo { is_t0: false, lot_size: 100.0, price_tick: 0.01 });
        assert!(!contracts.get(&sse).unwrap().is_t0);
        assert_eq!(contracts.get(&sse).unwrap().lot_size, 100.0);
    }
}
