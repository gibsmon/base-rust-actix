use crate::service::user_service::UserService;
use actix_web::{HttpResponse, web};

pub struct UserController;

impl UserController {
    pub fn user_api(cfg: &mut web::ServiceConfig) {
        cfg.service(
            web::scope("/user")
                .configure(Self::find_use_byid)
                .configure(Self::find_use_by_username),
        );
    }

    pub fn find_use_byid(cfg: &mut web::ServiceConfig) {
        cfg.service(
            web::resource("/success")
                .route(web::get().to(UserService::success_and_erro_handler))
                .route(web::head().to(HttpResponse::MethodNotAllowed)),
        );
    }

    pub fn find_use_by_username(cfg: &mut web::ServiceConfig) {
        cfg.service(
            web::resource("/validation")
                .route(web::post().to(UserService::validation))
                .route(web::head().to(HttpResponse::MethodNotAllowed)),
        );
    }
}
