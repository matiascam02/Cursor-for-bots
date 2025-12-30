use async_trait::async_trait;
use crate::types::MarketEvent;
use crate::exchange::Exchange;
use anyhow::Result;

#[async_trait]
pub trait Strategy: Send + Sync {
    async fn on_event(&mut self, event: &MarketEvent, exchange: &dyn Exchange) -> Result<()>;
    fn name(&self) -> &str;
}
