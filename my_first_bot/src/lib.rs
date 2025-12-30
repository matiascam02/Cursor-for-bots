use sdk::{Bot, log, export_bot, place_order};
use botforge_core::{MarketEvent, Side};

struct Strategy;

impl Bot for Strategy {
    fn new(config: &str) -> Self {
        log(&format!("Strategy initialized with config: {}", config));
        Self
    }

    fn on_event(&mut self, event: &MarketEvent) {
        match event {
            MarketEvent::Trade(t) => {
                log(&format!("Trade: {} @ {}", t.size, t.price));
                
                // Simple strategy: Always buy 10 units at current price
                place_order(&t.market_id, Side::Buy, t.price, rust_decimal::Decimal::from(10));
                
                // Example: Log large trades
                if t.size > rust_decimal::Decimal::from(100) {
                     log(&format!("Whale alert! {} @ {}", t.size, t.price));
                }
            }
            _ => {}
        }
    }
}

export_bot!(Strategy);
