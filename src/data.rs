use crate::instrument::StockCode;
use crate::{Close, High, Low, Open, Volume};

/// K线数据 (不可变结构体)
#[derive(Debug, Default, Clone)]
pub struct Bar {
    /// 时间戳 1
    pub time: i64,
    /// 开盘价 7
    pub open: f64,
    /// 最高价 8
    pub high: f64,
    /// 最低价 9
    pub low: f64,
    /// 收盘价 11
    pub close: f64,
    /// 成交量 13
    pub volume: f64,
    /// 成交额 19
    pub amount: f64,
}

impl Open for Bar {
    fn open(&self) -> f64 {
        self.open
    }
}

impl High for Bar {
    fn high(&self) -> f64 {
        self.high
    }
}

impl Low for Bar {
    fn low(&self) -> f64 {
        self.low
    }
}

impl Close for Bar {
    fn close(&self) -> f64 {
        self.close
    }
}

impl Volume for Bar {
    fn volume(&self) -> f64 {
        self.volume
    }
}

/// 上海/深圳证券交易所 股票标准 Tick 数据
#[derive(Debug, Clone)]
pub struct Tick {
    /// 标的代码
    pub code: StockCode,
    /// 时间戳 北京时间 UTC+8 "1"
    pub time: i64,
    /// 昨收盘价 "6"
    pub prev_close: f64,
    /// 开盘价 "7"
    pub open: f64,
    /// 最高价 当日截至该时刻 "8"
    pub high: f64,
    /// 最低价 当日截至该时刻 "9"
    pub low: f64,

    /// 价格  "10"
    pub price: f64,
    /// 成交方向 key=12 value: 1   5   0   15
    pub bs: i32,
    /// 当前量 "49"
    pub live_vol: f64,

    /// 总成交量  "13"
    pub volume: f64,
    /// 总成交额 "19"
    pub amount: f64,
    /// 交易笔数 "18"
    pub trade_num: f64,
    /// 外盘成交量  "14"
    pub outer_volume: f64,
    /// 内盘成交量  "15"
    pub inner_volume: f64,

    /// 买1价 "20"
    pub b1_p: f64,
    /// 买1量 "25"
    pub b1_v: f64,
    /// 卖1价 "21"
    pub a1_p: f64,
    /// 卖1量 "31"
    pub a1_v: f64,
    /// 买2价 "26"
    pub b2_p: f64,
    /// 买2量  "27"
    pub b2_v: f64,
    /// 卖2价 "32"
    pub a2_p: f64,
    /// 卖2量 "33"
    pub a2_v: f64,
    /// 卖3价  "34"
    pub a3_p: f64,
    /// 卖3量 "35"
    pub a3_v: f64,
    /// 买3价  "28"
    pub b3_p: f64,
    /// 买3量 "29"
    pub b3_v: f64,
    /// 买4价  "150"
    pub b4_p: f64,
    /// 买4量 "151"
    pub b4_v: f64,
    /// 卖4价 "152"
    pub a4_p: f64,
    /// 卖4量 "153"
    pub a4_v: f64,
    /// 买5价 "154"
    pub b5_p: f64,
    /// 买5量 "155"
    pub b5_v: f64,
    /// 卖5价 "156"
    pub a5_p: f64,
    /// 卖5量 "157"
    pub a5_v: f64,
}

/// L2 10档 Tick 数据结构
#[derive(Debug, Clone)]
pub struct Tick10 {
    /// 标的代码
    pub code: StockCode,
    /// 时间戳 北京时间 UTC+8 "1"
    pub time: i64,
    /// 价格 "10"
    pub price: f64,
    /// 成交方向 "12"
    pub bs: i32,
    /// 成交量 "13"
    pub volume: f64,
    /// 外盘成交量 "14"
    pub outer_volume: f64,
    /// 交易笔数 "18"
    pub trade_num: f64,
    /// 总金额 "19"
    pub amount: f64,
    /// 买1价 "24"
    pub b1_p: f64,
    /// 买1量 "25"
    pub b1_v: f64,
    /// 买2价 "26"
    pub b2_p: f64,
    /// 买2量 "27"
    pub b2_v: f64,
    /// 买3价 "28"
    pub b3_p: f64,
    /// 买3量 "29"
    pub b3_v: f64,
    /// 卖1价 "30"
    pub a1_p: f64,
    /// 卖1量 "31"
    pub a1_v: f64,
    /// 卖2价 "32"
    pub a2_p: f64,
    /// 卖2量 "33"
    pub a2_v: f64,
    /// 卖3价 "34"
    pub a3_p: f64,
    /// 卖3量 "35"
    pub a3_v: f64,
    /// 当前量 "49"
    pub live_vol: f64,
    /// 板块总市值 "92"
    pub total_market_value: f64,
    /// 买6价 "102"
    pub b6_p: f64,
    /// 买6量 "103"
    pub b6_v: f64,
    /// 卖6价 "104"
    pub a6_p: f64,
    /// 卖6量 "105"
    pub a6_v: f64,
    /// 买7价 "106"
    pub b7_p: f64,
    /// 买7量 "107"
    pub b7_v: f64,
    /// 卖7价 "108"
    pub a7_p: f64,
    /// 卖7量 "109"
    pub a7_v: f64,
    /// 买8价 "110"
    pub b8_p: f64,
    /// 买8量 "111"
    pub b8_v: f64,
    /// 卖8价 "112"
    pub a8_p: f64,
    /// 卖8量 "113"
    pub a8_v: f64,
    /// 买9价 "114"
    pub b9_p: f64,
    /// 买9量 "115"
    pub b9_v: f64,
    /// 卖9价 "116"
    pub a9_p: f64,
    /// 卖9量 "117"
    pub a9_v: f64,
    /// 买10价 "118"
    pub b10_p: f64,
    /// 买10量 "119"
    pub b10_v: f64,
    /// 卖10价 "120"
    pub a10_p: f64,
    /// 卖10量 "121"
    pub a10_v: f64,
    /// 加权平均买价 "122"
    pub weighted_avg_bid_price: f64,
    /// 总委买量 "123"
    pub total_bid_volume: f64,
    /// 加权平均卖价 "124"
    pub weighted_avg_ask_price: f64,
    /// 总委卖量 "125"
    pub total_ask_volume: f64,
    /// 买4价 "150"
    pub b4_p: f64,
    /// 买4量 "151"
    pub b4_v: f64,
    /// 卖4价 "152"
    pub a4_p: f64,
    /// 卖4量 "153"
    pub a4_v: f64,
    /// 买5价 "154"
    pub b5_p: f64,
    /// 买5量 "155"
    pub b5_v: f64,
    /// 卖5价 "156"
    pub a5_p: f64,
    /// 卖5量 "157"
    pub a5_v: f64,
}

/// 逐笔成交数据
#[derive(Debug, Clone)]
pub struct L2Order {
    /// 合约代码（协议本身不带，由各数据源从附加字段回填）
    pub code: StockCode,
    /// 顺序号 "1"
    pub seq: i64,
    /// 挂单时间 "56"
    pub time: i64,
    /// 价格 "10"
    pub price: f64,
    /// 成交方向 "12"
    pub bs: i32,
    /// 成交量 "13"
    pub volume: f64,
    /// 买单订单ID "74"
    pub bid_order_id: i64,
    /// 卖单订单ID "75"
    pub ask_order_id: i64,
    /// 交易笔数 "18"
    pub trade_num: f64,
}

/// 订阅盘口数据
#[derive(Debug)]
pub struct OrderBookSnapshot {
    /// 合约代码
    pub code: StockCode,
    /// 时间戳
    pub time: i64,
    pub whole_pankou: bool,
    pub ask_count: i32,
    pub bid_count: i32,
    pub ticks: Vec<DepthLevel>,
}

#[derive(Debug, Default)]
pub struct DepthLevel {
    /// 12 ask bid标志,1买ask   2 卖bid
    pub side: i32,
    /// 10 委托价格
    pub price: f64,
    /// 13 盘口数量
    pub volume: f64,
    /// 53 顺序号, 相同价格的数据包, 按时间排序的顺序号
    pub seq: i64,
    /// 54 均价, 沪深品种没有值
    pub avg_price: f64,
}
