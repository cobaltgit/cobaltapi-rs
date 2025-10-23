mod fun;
mod rand;
mod config;

use actix_web::{App, HttpServer};

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let conf: config::Config = config::get_config();
    println!("CobaltAPI running on {}:{}", conf.host, conf.port);
    HttpServer::new(|| {
        App::new()
            .service(fun::eight_ball)
            .service(rand::facts)
    })
    .bind((conf.host, conf.port))?
    .run()
    .await
}