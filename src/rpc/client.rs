use tonic::transport::Channel;
use crate::rpc::grpc::raft_proto::raft_client::RaftClient;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

#[derive(Clone)]
pub struct RaftPeerClient {
    clients: Arc<Mutex<HashMap<u64, RaftClient<Channel>>>>,
}

impl RaftPeerClient {
    #[allow(dead_code)]
    pub fn new() -> Self {
        Self {
            clients: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    #[allow(dead_code)]
    pub async fn connect(&self, id: u64, addr: String) -> Result<(), Box<dyn std::error::Error>> {
        let endpoint = Channel::from_shared(addr)?;
        let channel = endpoint.connect().await?;
        let client = RaftClient::new(channel);
        
        let mut clients = self.clients.lock().unwrap();
        clients.insert(id, client);
        Ok(())
    }

    #[allow(dead_code)]
    pub fn get_client(&self, id: u64) -> Option<RaftClient<Channel>> {
        let clients = self.clients.lock().unwrap();
        clients.get(&id).cloned()
    }
}
