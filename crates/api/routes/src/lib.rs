use actix_web::{middleware::from_fn, web};

mod account;
mod admin;
pub mod auth;
mod feeds;
mod fever;
mod folders;
mod host_credentials;
mod instance;
mod posts;
mod settings;
mod webhooks;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/api")
            // Outside /v1 because Fever has its own versioning.
            .configure(fever::public_config)
            .service(
                web::scope("/v1")
                    // Public routes are single resources: a scope here would claim its whole
                    // prefix.
                    .configure(auth::public_config)
                    .configure(instance::public_config)
                    .service(
                        web::scope("")
                            .wrap(from_fn(wyrm_auth::middleware::middleware))
                            .configure(account::config)
                            .configure(admin::config)
                            .configure(posts::config)
                            .configure(feeds::config)
                            .configure(webhooks::config)
                            .configure(settings::config)
                            .configure(folders::config)
                            .configure(host_credentials::config),
                    ),
            ),
    );
}
