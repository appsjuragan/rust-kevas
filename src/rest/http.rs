use axum::{Router, routing::post, Json};
use serde::Deserialize;
use bytes::Bytes;
use std::sync::{Arc, Mutex};
use std::net::SocketAddr;
use tokio::net::TcpListener;

use crate::raft::node::RaftNode;

#[derive(Deserialize)]
struct Put {
    key: String,
    value: String,
}

use crate::raft::batch::BatchAccumulator;



pub async fn serve(node: Arc<Mutex<RaftNode>>, batch: Arc<BatchAccumulator>, port: u16, signal: split_signal::ShutdownSignal) {
    let app = Router::new()
        .route("/put", post({
            let batch = batch.clone();
            move |Json(p): Json<Put>| {
                let b = batch.clone();
                async move {
                    b.append(Bytes::from(p.key), Bytes::from(p.value)).await;
                    "OK"
                }
            }
        }))
        .route("/kv/:key", axum::routing::get({
            let node = node.clone();
            move |axum::extract::Path(key): axum::extract::Path<String>| {
                let node = node.clone();
                async move {
                    let store = {
                        node.lock().unwrap().store.clone()
                    };
                    match store.get(&key) {
                        Some(v) => Ok(String::from_utf8(v.to_vec()).unwrap()),
                        None => Err(axum::http::StatusCode::NOT_FOUND),
                    }
                }
            }
        }));

    let addr: SocketAddr = format!("0.0.0.0:{}", port).parse().unwrap();
    let listener = TcpListener::bind(addr).await.unwrap();

    axum::serve(listener, app)
        .with_graceful_shutdown(signal)
        .await
        .unwrap();
}

pub mod split_signal {
    use std::future::Future;
    use std::pin::Pin;
    use std::task::{Context, Poll};

    pub struct ShutdownSignal(pub Pin<Box<dyn Future<Output = ()> + Send>>);

    impl Future for ShutdownSignal {
        type Output = ();
        fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
            self.0.as_mut().poll(cx)
        }
    }
}
