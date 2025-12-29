
#[allow(dead_code)]
pub fn shard_for(key: &[u8], shards: u64) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    key.hash(&mut h);
    h.finish() % shards
}
