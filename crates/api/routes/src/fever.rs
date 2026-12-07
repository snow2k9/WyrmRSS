use actix_web::web;

/// The Fever API. Clients authenticate with `api_key` instead of a session, so
/// this sits outside the auth middleware. Users may enter the URL with or without
/// the trailing slash.
pub fn public_config(cfg: &mut web::ServiceConfig) {
    cfg.route("/fever/", web::post().to(api_fever::handler::handle))
        .route("/fever", web::post().to(api_fever::handler::handle));
}
