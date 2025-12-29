mod raft;
mod wal;
mod shard;
mod rest;
mod rpc;
mod store;

use std::sync::{Arc, Mutex};
use raft::node::RaftNode;
use wal::wal::Wal;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Basic setup
    let wal = Wal::open("wal.log");
    let node = Arc::new(Mutex::new(RaftNode::new(1, wal)));
    
    // Initialize BatchAccumulator
    let batch = Arc::new(raft::batch::BatchAccumulator::new(
        node.clone(),
        1000,
        tokio::time::Duration::from_millis(5),
    ));
    
    // Start gRPC server
    let addr = "0.0.0.0:11224".parse()?;
    let raft_service = rpc::grpc::RaftService::new(node.clone());
    
    // Shutdown signal handler
    let shutdown = async {
        tokio::signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler");
        println!("Shutdown signal received");
    };

    // Shared shutdown signal for multiple consumers is tricky with futures,
    // so we'll use a broadcast channel or just let them race if we had complex logic.
    // simpler: spawn the signal listener and use a broadcast channel.
    let (tx, _rx) = tokio::sync::broadcast::channel(1);
    
    let tx_grpc = tx.clone();
    tokio::spawn(async move {
        shutdown.await;
        let _ = tx_grpc.send(());
    });

    let mut rx_grpc = tx.subscribe();
    let mut rx_rest = tx.subscribe();

    tokio::spawn(async move {
        println!("Starting gRPC server on {}", addr);
        tonic::transport::Server::builder()
            .add_service(rpc::grpc::raft_proto::raft_server::RaftServer::new(raft_service))
            .serve_with_shutdown(addr, async move {
                let _ = rx_grpc.recv().await;
                println!("gRPC server shutting down");
            })
            .await
            .unwrap();
    });

    // Start REST server
    println!("Starting REST server on 0.0.0.0:11223");
    
    // Wrap receive in the struct we defined/expect
    let shutdown_future = async move {
        let _ = rx_rest.recv().await;
        println!("REST server shutting down");
    };
    
    rest::http::serve(node, batch, 11223, rest::http::split_signal::ShutdownSignal(Box::pin(shutdown_future))).await;
    
    println!("Server exited successfully");
    Ok(())
}
