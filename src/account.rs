use crate::instrument::StockCode;
use std::collections::HashMap;
use std::collections::hash_map::Entry;

/// 现金余额视图（策略只读，`01` §1.1.3）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CashBalance {
    /// 总资金。
    pub total: f64,
    /// 可用资金。
    pub available: f64,
    /// 冻结资金。
    pub frozen: f64,
}

/// 持仓视图（策略只读，`01` §1.1.3）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PositionView {
    /// 总持仓。
    pub quantity: f64,
    /// 可卖（T+1：今买不算）。
    pub available_quantity: f64,
    /// 成本价。
    pub avg_cost: f64,
    /// 市值。
    pub market_value: f64,
}

// 账户主体
#[derive(Debug, Default)]
pub struct Account {
    pub name: String,
    // 记录资金、盈亏
    // pub assets: Assets,
    /// 总资产 = 总市值 + 可用金额 + 冻结金额
    pub balance: f64,
    /// 冻结金额 （未成交的委托占用）
    pub freeze_balance: f64,
    /// 可用金额
    pub available_balance: f64,

    /// 总市值
    pub portfolio_value: f64,
    /// 总盈亏
    pub profit: f64,
    /// 持仓
    pub hold: HashMap<StockCode, Position>,

    /// 交割单
    pub transactions: Vec<Transaction>,
    /// 订单记录
    pub orders: Vec<Order>,

    // 佣金费率
    pub commission_tax: CommissionTax,
}

impl Account {
    /// 买入操作
    pub fn buy(&mut self, order: &Order) -> bool {
        let turnover = order.price * order.volume as f64;
        // 资金检查
        if self.available_balance < turnover {
            return false;
        }
        // 更新资产
        self.available_balance = self.available_balance - turnover;

        // let position:&mut Position = self.get_position(&order.code);
        // 计算新成本价（考虑浮点精度）
        // let total_cost = position.volume as f64 * position.cost_price + turnover;
        // let total_volume = position.volume + order.volume;
        // position.cost_price =   total_cost / total_volume as f64;
        // 更新持仓
        // position.volume = total_volume;
        // position.available_vol += order.volume; // T+1 市场需移除这行

        // 先处理position，提取需要的数据
        let (total_volume, cost_price) = {
            let position = self.get_position(order.code.clone());
            // 买入成交后，花费总资金
            let total_cost = position.volume as f64 * position.cost_price + turnover;
            // 更新持仓，买入成交后，持仓数量
            position.volume = position.volume + order.volume;
            // 计算新成本价（考虑浮点精度）
            position.cost_price = total_cost / position.volume as f64;
            (position.volume, position.cost_price)
        };

        // 记录交易
        self.transactions.push(Transaction { time: order.time, price: order.price, volume: order.volume, order_type: order.order_type.clone(), remain_vol: total_volume, remain_cost: cost_price });

        true
    }

    /// 卖出操作
    pub fn sell(&mut self, order: &Order) -> bool {
        let position = match self.hold.get_mut(&order.code) {
            Some(p) => p,
            None => return false, // 无持仓
        };

        // 可卖数量检查
        if order.volume <= 0. || order.volume > position.available_vol {
            return false;
        }

        // 计算成交金额
        let turnover = order.price * order.volume as f64;

        // 更新资产
        self.available_balance = self.available_balance + turnover;

        // 计算新成本价（当完全卖出时重置为0）
        let total_volume = position.volume - order.volume;
        position.cost_price = if total_volume != 0. { (position.volume as f64 * position.cost_price - turnover) / total_volume as f64 } else { 0.0 };

        // 更新持仓
        position.volume = total_volume;
        position.available_vol = position.available_vol - order.volume;

        // 记录交易
        self.transactions.push(Transaction {
            time: order.time,
            price: order.price,
            volume: -order.volume, // 用负数表示卖出
            order_type: order.order_type.clone(),
            remain_vol: total_volume,
            remain_cost: position.cost_price,
        });

        true
    }

    /// 行情变化时，更新持仓市值
    pub fn on_price_change(&mut self, code: StockCode, price: f64) {
        if let Some(position) = self.hold.get_mut(&code) {
            let after_value = price * position.volume as f64;
            self.portfolio_value = self.portfolio_value + after_value - position.market_value;
            position.current_price = price;
            position.market_value = after_value;
            self.balance = self.available_balance + self.portfolio_value + self.freeze_balance;
        }
    }

    /// 撤单操作（示例实现）
    pub fn cancel_order(&mut self) -> Option<Transaction> {
        // 实际实现需要订单ID管理和状态追踪
        None
    }

    /// 获取持仓信息
    pub fn get_position(&mut self, code: StockCode) -> &mut Position {
        match self.hold.entry(code.clone()) {
            Entry::Occupied(e) => e.into_mut(),
            Entry::Vacant(e) => e.insert(Position { code, name: String::new(), volume: 0.0, available_vol: 0.0, current_price: 0.0, cost_price: 0.0, profit: 0.0, market_value: 0.0 }),
        }
    }
}

/// 持仓信息
#[derive(Debug)]
pub struct Position {
    /// 股票代码
    pub code: StockCode,
    /// 股票名称
    pub name: String,
    /// 持仓数量
    pub volume: f64,
    /// 可用数量
    pub available_vol: f64,
    /// 当前价格
    pub current_price: f64,
    /// 成本价
    pub cost_price: f64,
    /// 盈亏
    pub profit: f64,
    /// 市值
    pub market_value: f64,
}

/// 交割单
#[derive(Debug)]
pub struct Transaction {
    /// 成交时间
    pub time: i64,
    /// 成交价格
    pub price: f64,
    /// 成交数量
    pub volume: f64,
    /// 交易类型（买入/卖出） B S
    pub order_type: char,
    /// 成交后数量
    pub remain_vol: f64,
    /// 成交后成本价
    pub remain_cost: f64,
}

/// 委托
#[derive(Debug, Clone)]
pub struct Order {
    /// 交易通道（如沪深股通/深股通/港股通等）；与 StockCode.market（标的所属交易所）不同
    pub market_type: char,
    /// 股票代码
    pub code: StockCode,
    /// 委托时间
    pub time: i64,
    /// 委托价格
    pub price: f64,
    /// 委托数量
    pub volume: f64,
    /// 委托类型 B S
    pub order_type: char,
}

#[derive(Debug, PartialEq, Clone, Default)]
pub struct CommissionTax {
    /// A股 印花税
    pub stock_stamp_tax: f64,
    /// 上海A股 佣金 (全佣)
    pub sh_stock_brokerage: f64,
    /// 上海A股 过户费
    pub sh_stock_transfer: f64,
    /// 深圳A股 佣金 (全佣)
    pub sz_stock_brokerage: f64,
    /// 深圳A股 过户费
    pub sz_stock_transfer: f64,
    /// 最低佣金
    pub sh_stock_min: f64,
    pub sz_stock_min: f64,

    /// 债券 佣金 (全佣)
    pub sh_bond_brokerage: f64,
    pub sz_bond_brokerage: f64,

    /// ETF、TOF 佣金 (全佣)
    pub sh_etf_brokerage: f64,
    pub sz_etf_brokerage: f64,
}
