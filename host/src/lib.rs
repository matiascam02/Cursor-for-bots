use anyhow::{Result, Context};
use botforge_core::MarketEvent;
use wasmtime::*;
use std::path::Path;

pub struct BotRunner {
    store: Store<()>,
    memory: Memory,
    guest_init: TypedFunc<(i32, i32), ()>,
    guest_on_event: TypedFunc<(i32, i32), ()>,
    guest_alloc: TypedFunc<i32, i32>,
    guest_dealloc: TypedFunc<(i32, i32), ()>,
}

impl BotRunner {
    pub fn new(wasm_path: &Path, config: &str) -> Result<Self> {
        let engine = Engine::default();
        let mut linker = Linker::new(&engine);

        // Define imports
        linker.func_wrap("env", "host_log", |mut caller: Caller<'_, ()>, ptr: i32, len: i32| {
            let mem = match caller.get_export("memory") {
                Some(Extern::Memory(mem)) => mem,
                _ => return,
            };
            let offset = ptr as usize;
            let length = len as usize;
            
            let data = match mem.data(&caller).get(offset..offset + length) {
                Some(d) => d,
                None => return,
            };
            
            let msg = String::from_utf8_lossy(data);
            println!("[BOT LOG]: {}", msg);
        })?;

        let module = Module::from_file(&engine, wasm_path)?;
        let mut store = Store::new(&engine, ());
        let instance = linker.instantiate(&mut store, &module)?;

        let memory = instance.get_memory(&mut store, "memory")
            .context("Failed to find memory export")?;
        
        let guest_alloc = instance.get_typed_func::<i32, i32>(&mut store, "guest_alloc")?;
        let guest_dealloc = instance.get_typed_func::<(i32, i32), ()>(&mut store, "guest_dealloc")?;
        let guest_init = instance.get_typed_func::<(i32, i32), ()>(&mut store, "guest_init")?;
        let guest_on_event = instance.get_typed_func::<(i32, i32), ()>(&mut store, "guest_on_event")?;

        let mut runner = Self {
            store,
            memory,
            guest_init,
            guest_on_event,
            guest_alloc,
            guest_dealloc,
        };

        runner.init(config)?;

        Ok(runner)
    }

    fn init(&mut self, config: &str) -> Result<()> {
        let bytes = config.as_bytes();
        let (ptr, len) = self.write_to_guest(bytes)?;
        self.guest_init.call(&mut self.store, (ptr, len))?;
        self.dealloc(ptr, len)?;
        Ok(())
    }

    pub fn on_event(&mut self, event: &MarketEvent) -> Result<()> {
        let json = serde_json::to_vec(event)?;
        let (ptr, len) = self.write_to_guest(&json)?;
        self.guest_on_event.call(&mut self.store, (ptr, len))?;
        self.dealloc(ptr, len)?;
        Ok(())
    }

    fn write_to_guest(&mut self, data: &[u8]) -> Result<(i32, i32)> {
        let len = data.len() as i32;
        let ptr = self.guest_alloc.call(&mut self.store, len)?;
        
        self.memory.write(&mut self.store, ptr as usize, data)?;
        
        Ok((ptr, len))
    }

    fn dealloc(&mut self, ptr: i32, len: i32) -> Result<()> {
        self.guest_dealloc.call(&mut self.store, (ptr, len))?;
        Ok(())
    }
}