
use tokio::time::{self, Duration};
use bytes::Bytes;
use std::sync::{Arc, Mutex};
use crate::raft::node::RaftNode;

pub struct BatchAccumulator {
    queue: Arc<Mutex<Vec<(Bytes, Bytes, tokio::sync::oneshot::Sender<()>)>>>,
    notify: Arc<tokio::sync::Notify>,
    max_batch: usize,
}

impl BatchAccumulator {
    pub fn new(node: Arc<Mutex<RaftNode>>, max_batch: usize, max_wait: Duration) -> Self {
        let queue = Arc::new(Mutex::new(Vec::<(Bytes, Bytes, tokio::sync::oneshot::Sender<()>)>::new()));
        let notify = Arc::new(tokio::sync::Notify::new());
        
        let q = queue.clone();
        let n = notify.clone();

        tokio::spawn(async move {
            loop {
                // Wait for notification or timeout
                let flush = tokio::select! {
                    _ = n.notified() => true,
                    _ = time::sleep(max_wait) => true,
                };

                if flush {
                    let mut batch = Vec::new();
                    {
                        let mut q_lock = q.lock().unwrap();
                        if q_lock.is_empty() {
                            continue;
                        }
                        std::mem::swap(&mut *q_lock, &mut batch);
                    }

                    if batch.is_empty() {
                        continue;
                    }

                    // Prepare batch for Raft
                    let (keys, values, senders): (Vec<_>, Vec<_>, Vec<_>) = batch.into_iter().fold(
                        (Vec::new(), Vec::new(), Vec::new()),
                        |(mut ks, mut vs, mut ss), (k, v, s)| {
                            ks.push(k);
                            vs.push(v);
                            ss.push(s);
                            (ks, vs, ss)
                        }
                    );

                    // Propose to RaftNode
                    let mut node_lock = node.lock().unwrap();
                    node_lock.propose_batch(keys, values);
                    
                    // For now simple ack
                    for s in senders {
                        let _ = s.send(());
                    }
                }
            }
        });

        Self { queue, notify, max_batch }
    }

    pub async fn append(&self, key: Bytes, value: Bytes) {
        let (tx, rx) = tokio::sync::oneshot::channel();
        {
            let mut q = self.queue.lock().unwrap();
            q.push((key, value, tx));
            if q.len() >= self.max_batch {
                self.notify.notify_one();
            }
        }
        let _ = rx.await;
    }
}
