use actix_web::web;
use api_api::admin;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/admin")
            .route("/instance", web::patch().to(api_crud::instance::update))
            .route("/users", web::get().to(admin::list_users))
            .route("/users/{id}", web::patch().to(api_crud::admin::update_user))
            .route(
                "/users/{id}",
                web::delete().to(api_crud::admin::delete_user),
            ),
    );
}
