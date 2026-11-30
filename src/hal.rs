use alloc::vec::Vec;

pub trait Hardware {
    fn now_ms(&self) -> f64;
    fn serial_log(&self, msg: &str);
    fn storage_save(&self, data: &[u8]);
    fn storage_load(&self) -> Option<Vec<u8>>;
    fn factory_reset(&self);
}