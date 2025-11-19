mod test;

use actix_web::{App, HttpServer};
use crate::controllers::main_controller::MainController;

mod controllers;
mod error;
mod base_response;
mod service;
mod dto;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    env_logger::init();
    
    HttpServer::new(|| App::new().configure(MainController::first))
        .bind(("127.0.0.1", 8080))?
        .run()
        .await
}
