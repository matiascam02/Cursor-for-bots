use sdk::{Bot, log, export_bot};
use botforge_core::MarketEvent;

struct Strategy;

impl Bot for Strategy {
    fn new(config: &str) -> Self {
        log(&format!("Strategy initialized with config: {}", config));
        Self
    }

    fn on_event(&mut self, event: &MarketEvent) {
        match event {
            MarketEvent::Trade(t) => {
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
