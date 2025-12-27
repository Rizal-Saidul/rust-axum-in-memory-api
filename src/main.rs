use std::{ collections::HashMap, sync::{ Arc, RwLock } };

use axum::{
    extract::{ Path, State },
    http::StatusCode,
    response::IntoResponse,
    routing::{ get, post, put, delete },
    Json, Router,
};
use serde::{ Deserialize, Serialize };
use uuid::Uuid;

// --1 Model Data
#[derive(Debug, Serialize, Deserialize, Clone)]
struct Book {
    id: Option<String>,
    title: String,
    author: String,
}

#[derive(Debug, Deserialize)]
struct CreateBookSchema {
    title: String,
    author: String,
}

#[derive(Debug, Deserialize)]
struct UpdateBookSchema {
    title: Option<String>,
    author: Option<String>,
}

type Db = Arc<RwLock<HashMap<String, Book>>>;

#[tokio::main]
async fn main() {
    let db: Db = Arc::new(RwLock::new(HashMap::new()));

    let app = Router::new()
        .route("/books", post(create_book).get(get_all_books))
        .route("/books/:id", get(get_book).put(update_book).delete(delete_book))
        .with_state(db);

    println!("Server Berjalan di http://localhost:3000");

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

// CREATE
async fn create_book(
    State(db): State<Db>,
    Json(payload): Json<CreateBookSchema>
) -> impl IntoResponse {
    let id = Uuid::new_v4().to_string();

    let book = Book {
        id: Some(id.clone()),
        title: payload.title,
        author: payload.author,
    };

    // Lock database untuk menulis
    db.write().unwrap().insert(id, book.clone());

    (StatusCode::CREATED, Json(book))
}

// READ ALL
async fn get_all_books(State(db): State<Db>) -> impl IntoResponse {
    // Lock database untuk membaca
    let books = db.read().unwrap();
    let values: Vec<Book> = books.values().cloned().collect();

    Json(values)
}

// READ ONE
async fn get_book(Path(id): Path<String>, State(db): State<Db>) -> impl IntoResponse {
    let books = db.read().unwrap();

    if let Some(book) = books.get(&id) {
        (StatusCode::OK, Json(book.clone())).into_response()
    } else {
        (StatusCode::NOT_FOUND, Json("Book not found")).into_response()
    }
}

// UPDATE
async fn update_book(
    Path(id): Path<String>,
    State(db): State<Db>,
    Json(payload): Json<UpdateBookSchema>
) -> impl IntoResponse {
    let mut books = db.write().unwrap();

    if let Some(book) = books.get_mut(&id) {
        if let Some(title) = payload.title {
            book.title = title;
        }
        if let Some(author) = payload.author {
            book.author = author;
        }
        (StatusCode::OK, Json(book.clone())).into_response()
    } else {
        (StatusCode::NOT_FOUND, Json("Book not found")).into_response()
    }
}

// DELETE
async fn delete_book(Path(id): Path<String>, State(db): State<Db>) -> impl IntoResponse {
    let mut books = db.write().unwrap();

    if books.remove(&id).is_some() {
        (StatusCode::NO_CONTENT, ()).into_response()
    } else {
        (StatusCode::NOT_FOUND, Json("Book not found")).into_response()
    }
}
