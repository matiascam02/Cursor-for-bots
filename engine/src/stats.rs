use rust_decimal::Decimal;

#[derive(Debug, Default, Clone)]
pub struct BacktestStats {
    pub events_processed: u64,
    pub pnl: Decimal,
    pub open_orders: usize,
    pub trades_count: usize,
}
