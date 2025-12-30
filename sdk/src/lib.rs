use botforge_core::{MarketEvent, OrderRequest, Side, OrderType};
use rust_decimal::Decimal;

// Host functions provided by the runtime
unsafe extern "C" {
    fn host_log(ptr: *const u8, len: usize);
    fn host_place_order(ptr: *const u8, len: usize) -> u64; // Returns 0 on failure, or order_id hash (mock)
}

pub trait Bot {
    fn new(config: &str) -> Self;
    fn on_event(&mut self, event: &MarketEvent);
}

pub fn log(msg: &str) {
    unsafe {
        host_log(msg.as_ptr(), msg.len());
    }
}

pub fn place_order(market_id: &str, side: Side, price: Decimal, size: Decimal) {
    let req = OrderRequest {
        market_id: market_id.to_string(),
        side,
        price,
        size,
        order_type: OrderType::Limit,
    };
    
    let json = serde_json::to_vec(&req).unwrap();
    unsafe {
        host_place_order(json.as_ptr(), json.len());
    }
}

// Helper to deserialize event from raw memory
pub unsafe fn deserialize_event(ptr: *mut u8, len: usize) -> Option<MarketEvent> {
    unsafe {
        let slice = std::slice::from_raw_parts(ptr, len);
        serde_json::from_slice(slice).ok()
    }
}

// Macro to generate the entry points
#[macro_export]
macro_rules! export_bot {
    ($bot_type:ty) => {
        static mut BOT_INSTANCE: Option<$bot_type> = None;

        #[unsafe(no_mangle)]
        pub extern "C" fn guest_init(ptr: *mut u8, len: usize) {
            unsafe {
                let slice = std::slice::from_raw_parts(ptr, len);
                let config_str = String::from_utf8_lossy(slice);
                BOT_INSTANCE = Some(<$bot_type>::new(&config_str));
            }
        }

        #[unsafe(no_mangle)]
        pub extern "C" fn guest_on_event(ptr: *mut u8, len: usize) {
            unsafe {
                if let Some(bot) = BOT_INSTANCE.as_mut() {
                    if let Some(event) = $crate::deserialize_event(ptr, len) {
                        bot.on_event(&event);
                    }
                }
            }
        }
        
        // Allocator for host to write data into guest memory
        #[unsafe(no_mangle)]
        pub extern "C" fn guest_alloc(len: usize) -> *mut u8 {
            let mut buf = Vec::with_capacity(len);
            let ptr = buf.as_mut_ptr();
            std::mem::forget(buf);
            ptr
        }

        #[unsafe(no_mangle)]
        pub extern "C" fn guest_dealloc(ptr: *mut u8, len: usize) {
            unsafe {
                let _ = Vec::from_raw_parts(ptr, len, len);
            }
        }
    };
}