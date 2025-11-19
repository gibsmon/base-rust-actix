use actix_web::{web};
use crate::controllers::user_controller::UserController;

pub struct MainController;

impl MainController{
    pub fn first(cfg: &mut web::ServiceConfig) {
        cfg.configure(UserController::user_api);
    }
}