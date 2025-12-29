use tonic::{Request, Response, Status, Streaming};
use std::sync::{Arc, Mutex};
use tokio::sync::mpsc;
use tokio_stream::wrappers::ReceiverStream;

// Import generated proto
pub mod raft_proto {
    tonic::include_proto!("raft");
}
use raft_proto::raft_server::Raft;
use raft_proto::{AppendRequest, AppendResponse, VoteRequest, VoteResponse};

use crate::raft::node::RaftNode;

pub struct RaftService {
    node: Arc<Mutex<RaftNode>>,
}

impl RaftService {
    pub fn new(node: Arc<Mutex<RaftNode>>) -> Self {
        Self { node }
    }
}

#[tonic::async_trait]
impl Raft for RaftService {
    type AppendEntriesStream = ReceiverStream<Result<AppendResponse, Status>>;

    async fn append_entries(
        &self,
        request: Request<Streaming<AppendRequest>>,
    ) -> Result<Response<Self::AppendEntriesStream>, Status> {
        let mut stream = request.into_inner();
        let (tx, rx) = mpsc::channel(100);
        
        let _node = self.node.clone();

        tokio::spawn(async move {
            while let Some(req_res) = stream.message().await.unwrap_or(None) {
                // TODO: Process append request using Raft logic
                // For now, just a dummy reply
                let resp = AppendResponse {
                    term: req_res.term,
                    success: true,
                };
                if tx.send(Ok(resp)).await.is_err() {
                    break;
                }
            }
        });

        Ok(Response::new(ReceiverStream::new(rx)))
    }

    async fn request_vote(
        &self,
        request: Request<VoteRequest>,
    ) -> Result<Response<VoteResponse>, Status> {
        let req = request.into_inner();
        // TODO: Process vote request
        Ok(Response::new(VoteResponse {
            term: req.term,
            vote_granted: true, 
        }))
    }
}
