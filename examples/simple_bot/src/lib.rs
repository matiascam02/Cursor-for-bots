use sdk::{Bot, log, export_bot};
use botforge_core::MarketEvent;

struct SimpleBot;

impl Bot for SimpleBot {
    fn new(_config: &str) -> Self {
        log("SimpleBot initialized!");
        Self
    }

    fn on_event(&mut self, event: &MarketEvent) {
        match event {
            MarketEvent::Trade(t) => {
                log(&format!("Trade detected: {} @ {}", t.size, t.price));
            }
            _ => {}
        }
    }
}

export_bot!(SimpleBot);
