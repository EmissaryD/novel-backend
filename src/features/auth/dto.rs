use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

use crate::features::users::UserProfile;

pub const SESSION_AUTH_KEY: &str = "auth.session";

#[derive(Debug, Clone, Validate, Deserialize)]
pub struct RegisterRequest {
    #[validate(length(min = 3, max = 32, message = "用户名长度需在 3-32 之间"))]
    pub username: String,
    #[validate(email(message = "邮箱格式不正确"))]
    pub email: String,
    #[validate(length(min = 8, max = 72, message = "密码长度需在 8-72 之间"))]
    pub password: String,
}

#[derive(Debug, Clone, Validate, Deserialize)]
pub struct LoginRequest {
    #[validate(email(message = "邮箱格式不正确"))]
    pub email: String,
    #[validate(length(min = 8, max = 72, message = "密码长度需在 8-72 之间"))]
    pub password: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct AuthResponse {
    pub access_token: String,
    pub token_type: &'static str,
    pub expires_in: i64,
    pub user: UserProfile,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionAuth {
    pub user_id: Uuid,
    pub email: String,
    pub username: String,
    pub is_admin: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccessClaims {
    pub sub: String,
    pub sid: String,
    pub email: String,
    pub username: String,
    pub is_admin: bool,
    pub iss: String,
    pub aud: String,
    pub iat: usize,
    pub exp: usize,
}
