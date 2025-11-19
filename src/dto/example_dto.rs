use serde::{Deserialize, Serialize};
use validator::Validate;

#[derive(Debug,Deserialize, Serialize, Validate)]
pub struct ValidationRequest {
    #[validate(length(min = 1, message = "Field 'value' cannot be empty"))]
    pub message: String,
    pub value: String,
}