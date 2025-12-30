use sdk::{Bot, log, export_bot, place_order};
use botforge_core::{MarketEvent, Side};
use rust_decimal::Decimal;
use std::str::FromStr;

struct Strategy {
    last_price: Option<Decimal>,
}

impl Bot for Strategy {
    fn new(config: &str) -> Self {
        log(&format!("Active Strategy started with: {}", config));
        Self { last_price: None }
    }

    fn on_event(&mut self, event: &MarketEvent) {
        if let MarketEvent::Trade(t) = event {
            // Simple logic: If price drops, Buy. If price rises, Sell.
            if let Some(last) = self.last_price {
                if t.price < last {
                    log(&format!("Price drop! Buying at {}", t.price));
                    place_order(&t.market_id, Side::Buy, t.price, Decimal::from(10));
                } else if t.price > last {
                    log(&format!("Price rise! Selling at {}", t.price));
                    place_order(&t.market_id, Side::Sell, t.price, Decimal::from(10));
                }
            }
            self.last_price = Some(t.price);
        }
    }
}

export_bot!(Strategy);
