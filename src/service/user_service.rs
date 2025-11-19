use actix_web::{web, Responder};
use serde_json::json;
use crate::base_response::SuccessResponse;
use crate::dto::example_dto::{ValidationRequest};
use crate::error::AppError;

pub struct UserService;


impl UserService {
    pub async fn success_and_erro_handler() -> Result<impl Responder, AppError> {
        // If everything is OK, just return success
        let data = "Hello World";

        let data = true;
        if !data {
            return Err(AppError::ValidationError("Data cannot be empty".to_string()));
        }

        Ok(SuccessResponse::res(
            200,
            "Request successful",
            json!({ "value": data }),
        ))
    }

    pub async fn validation(req: web::Json<ValidationRequest>) -> Result<impl Responder, AppError> {

        let input = &req;

        let data = false;
        if !data {
            return Err(AppError::ValidationError("Data cannot be empty".to_string()));
        }

        Ok(SuccessResponse::res(
            200,
            "Request successful",
            json!({ "value": data }),
        ))
    }
}