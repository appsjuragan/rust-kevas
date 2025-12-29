# Kevas Core

**High-Performance Distributed Key-Value Store** built in Rust, designed for **1M RPS** target with Raft consensus and batched persistence.

## 🚀 Features

- **High Throughput**: 
  - **Single Node**: ~25k RPS (GET), ~10k RPS (PUT) on debug build.
  - **Batching**: Aggregates writes (max 1000 ops / 5ms delay) to minimize WAL sync overhead.
- **Resilient Architecture**:
  - **Raft Consensus**: Built-in scaffolding for leader election and log replication.
  - **Persistence**: Append-only Write-Ahead Log (WAL) ensures durability.
  - **In-Memory Speed**: Lock-free `DashMap` storage for ultra-fast reads.
- **Dual API**:
  - **REST (11223)**: Simple HTTP interface for client applications.
  - **gRPC (11224)**: Efficient Protobuf-based communication for cluster replication.
- **Production Ready**:
  - Graceful shutdown handling (SIGINT/Ctrl+C).
  - Kubernetes StatefulSet configuration included.

## 🛠️ Architecture

```mermaid
graph TD
    Client[Client] -->|"REST (11223)"| API[API Layer]
    API -->|Read| Store[In-Memory Store]
    API -->|Write| Batch[Batch Accumulator]
    Batch -->|"Batch Flush"| Raft[Raft Node]
    Raft -->|Replicate| Peers["Peer Nodes (gRPC 11224)"]
    Raft -->|Persist| WAL[Write-Ahead Log]
    Raft -->|Apply| Store
```

## 📦 Getting Started

### Prerequisites

- **Rust**: Latest stable toolchain (`rustup`).
- **Protoc**: Protocol Buffers compiler (required for gRPC generation).
  - Windows: `winget install protobuf`
  - Linux: `apt install protobuf-compiler`

### Build

```powershell
# Build optimized release binary
cargo build --release
```

### Run

```powershell
# Run the server
./target/release/kevas-core.exe
```

The server will start on:
- **REST**: `0.0.0.0:11223`
- **gRPC**: `0.0.0.0:11224`

## 🔌 API Usage

### Write (PUT)

```bash
curl -X POST http://localhost:11223/put \
  -H "Content-Type: application/json" \
  -d '{"key": "user:101", "value": "Alice"}'
```

### Read (GET)

```bash
curl http://localhost:11223/kv/user:101
# Output: Alice
```

### Graceful Shutdown

Press `Ctrl+C` in the terminal. The server will catch the signal, stop accepting new requests, and exit cleanly.

## 📊 Benchmarking

Benchmark results (Single node, Windows, Debug build):

| Operation | RPS | Latency (avg) |
|-----------|-----|---------------|
| **GET** | ~25,600 | 3.8 ms |
| **PUT** | ~10,200 | 9.7 ms |

*Detailed benchmark logs available in `walkthrough.md`.*

## 📂 Project Structure

- `src/main.rs`: Entry point, server wiring, shutdown logic.
- `src/rest/`: HTTP API implementation (Axum).
- `src/rpc/`: gRPC service definitions and client (Tonic).
- `src/raft/`: Consensus logic, batching, and node state.
  - `batch.rs`: High-performance write batch accumulator.
- `src/store/`: In-memory storage engine.
- `src/wal/`: Write-Ahead Logging implementation.
- `k8s/`: Kubernetes deployment manifests.
- `proto/`: Protocol Buffer definitions.

## 🤝 Contributing

1. Fork the project
2. Create your feature branch (`git checkout -b feature/AmazingFeature`)
3. Commit your changes (`git commit -m 'Add some AmazingFeature'`)
4. Push to the branch (`git push origin feature/AmazingFeature`)
5. Open a Pull Request
