use actix_cors::Cors; // Add this import
use actix_web::{middleware::Logger, web, App, HttpServer};
use env_logger::Env;

use routes::config_lenco_routes;

pub mod routes;
pub mod lenco_api;


#[actix_web::main]
async fn main() -> std::io::Result<()> {

    struct AppState {
        message: String,
    }

    env_logger::init_from_env(Env::default().default_filter_or("info"));

    dotenv::dotenv().ok();

    let app_state = web::Data::new(AppState {
        message: "Shared State".to_string(),
    });


    HttpServer::new(move || {
        // Create a CORS middleware
        let cors = Cors::default()
            .allow_any_origin() // Use this instead of allowed_origin("*")
            .allowed_methods(vec!["GET", "POST", "PATCH", "DELETE"])
            .allowed_headers(vec![
                actix_web::http::header::AUTHORIZATION,
                actix_web::http::header::ACCEPT,
                actix_web::http::header::CONTENT_TYPE,
            ])
            .expose_headers(&[actix_web::http::header::CONTENT_DISPOSITION])
            .supports_credentials()
            .max_age(3600);

        App::new()
            .app_data(app_state.clone())
            .wrap(Logger::default())
            .wrap(cors) // Add CORS middleware
            .configure(config_lenco_routes)
            .service(web::resource("/health").to(|| async { "Server is running" }))
    })
    .bind("0.0.0.0:5000")?
    .run()
    .await
}
