use dashmap::DashMap;
use std::sync::Arc;
use bytes::Bytes;

#[derive(Clone)]
pub struct Store {
    data: Arc<DashMap<String, Bytes>>,
}

impl Store {
    pub fn new() -> Self {
        Self {
            data: Arc::new(DashMap::new()),
        }
    }

    pub fn get(&self, key: &str) -> Option<Bytes> {
        self.data.get(key).map(|v| v.clone())
    }

    pub fn put(&self, key: String, value: Bytes) {
        self.data.insert(key, value);
    }

    #[allow(dead_code)]
    pub fn apply_batch(&self, ops: Vec<(String, Bytes)>) {
        for (k, v) in ops {
            self.data.insert(k, v);
        }
    }
}
