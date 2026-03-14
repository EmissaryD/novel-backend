use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, encode};
use time::OffsetDateTime;

use crate::{
    common::error::{AppError, AppResult},
    features::{auth::AccessClaims, users::UserProfile},
};

#[derive(Debug, Clone)]
pub struct JwtService {
    secret: String,
    issuer: String,
    audience: String,
    access_ttl_secs: i64,
}

impl JwtService {
    pub fn new(
        secret: impl Into<String>,
        issuer: impl Into<String>,
        audience: impl Into<String>,
        access_ttl_secs: i64,
    ) -> Self {
        Self {
            secret: secret.into(),
            issuer: issuer.into(),
            audience: audience.into(),
            access_ttl_secs,
        }
    }

    pub fn access_ttl_secs(&self) -> i64 {
        self.access_ttl_secs
    }

    pub fn encode_access_token(&self, user: &UserProfile, session_id: &str) -> AppResult<String> {
        let now = OffsetDateTime::now_utc().unix_timestamp();
        let claims = AccessClaims {
            sub: user.id.to_string(),
            sid: session_id.to_string(),
            email: user.email.clone(),
            username: user.username.clone(),
            is_admin: user.is_admin,
            iss: self.issuer.clone(),
            aud: self.audience.clone(),
            iat: now as usize,
            exp: (now + self.access_ttl_secs) as usize,
        };

        encode(
            &Header::new(Algorithm::HS256),
            &claims,
            &EncodingKey::from_secret(self.secret.as_bytes()),
        )
        .map_err(AppError::from)
    }

    pub fn decode_access_token(&self, token: &str) -> AppResult<AccessClaims> {
        let mut validation = Validation::new(Algorithm::HS256);
        validation.set_issuer(&[self.issuer.as_str()]);
        validation.set_audience(&[self.audience.as_str()]);

        decode::<AccessClaims>(
            token,
            &DecodingKey::from_secret(self.secret.as_bytes()),
            &validation,
        )
        .map(|data| data.claims)
        .map_err(AppError::from)
    }
}
