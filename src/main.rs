use axum::{extract::Path, response::IntoResponse, routing::get, Router};
use rshtml::View;

#[derive(View)]
#[view(path = "views/page.rs.html")]
struct Page<T: View> {
    title: String,
    content: T,
}

#[derive(View)]
#[view(path = "views/home.rs.html")]
struct HomeContent;

#[derive(View)]
#[view(path = "views/about.rs.html")]
struct AboutContent;

#[derive(View)]
#[view(path = "views/artists.rs.html")]
struct ArtistsContent;

async fn index() -> impl IntoResponse {
    Page {
        title: "IMNA".to_string(),
        content: HomeContent
    }
}

async fn about() -> impl IntoResponse {
    Page {
        title: "IMNA | About".to_string(),
        content: AboutContent
    }
}

async fn artists() -> impl IntoResponse {
    Page {
        title: "IMNA | Artists".to_string(),
        content: ArtistsContent
    }
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(index))
        .route("/about", get(about))
        .route("/artists", get(artists))
    ;

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .unwrap();

    println!("Listening on http://{}", listener.local_addr().unwrap());
    axum::serve(listener, app).await.unwrap();
}
