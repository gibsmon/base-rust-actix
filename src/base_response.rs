use actix_web::HttpResponse;
use serde::Serialize;

#[derive(Serialize)]
pub struct SuccessResponse<T> {
    code: u16,
    message: String,
    data: T,
}

impl<T: Serialize> SuccessResponse<T> {
    pub fn res(code: u16, message: &str, data: T) -> HttpResponse {
        let response = SuccessResponse {
            code,
            message: message.to_string(),
            data,
        };

        HttpResponse::build(actix_web::http::StatusCode::from_u16(code).unwrap())
            .json(response)
    }
}
