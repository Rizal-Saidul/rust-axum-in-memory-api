# Simple Rust In-Memory CRUD

A high-performance REST API built with Rust and Axum. This project demonstrates backend development concepts using Rust's ownership model and thread-safe concurrency without an external database.

## 🚀 Tech Stack

- **Language:** Rust
- **Framework:** Axum
- **Runtime:** Tokio
- **Data Storage:** In-Memory `HashMap` wrapped in `Arc<RwLock<>>` for thread safety.

## 🛠 Features

- Create, Read, Update, Delete (CRUD) operations for Book resources.
- Thread-safe state management.
- Proper HTTP Status Codes.
- JSON Serialization/Deserialization using Serde.

## 📦 How to Run

1. Clone the repository
2. Run `cargo run`
3. API available at `http://localhost:3000`