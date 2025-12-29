
use crate::wal::wal::Wal;
use bytes::Bytes;

use crate::store::store::Store;

pub struct RaftNode {
    #[allow(dead_code)]
    pub id: u64,
    #[allow(dead_code)]
    pub term: u64,
    pub wal: Wal,
    pub store: Store,
}

impl RaftNode {
    pub fn new(id: u64, wal: Wal) -> Self {
        Self { 
            id, 
            term: 0, 
            wal,
            store: Store::new(), 
        }
    }

    pub fn append(&mut self, k: Bytes, v: Bytes) {
        self.wal.append(&k, &v);
        self.store.put(String::from_utf8(k.to_vec()).unwrap(), v);
    }

    pub fn propose_batch(&mut self, keys: Vec<Bytes>, values: Vec<Bytes>) {
        for (k, v) in keys.into_iter().zip(values.into_iter()) {
            self.append(k, v);
        }
    }
}
