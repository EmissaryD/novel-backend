use std::str::FromStr;

use axum::http::{HeaderName, HeaderValue, Method};
use tower_http::cors::{AllowOrigin, Any, CorsLayer};

use crate::{
    common::error::{AppError, AppResult},
    config::CorsConfig,
};

pub fn build_cors_layer(config: &CorsConfig) -> AppResult<CorsLayer> {
    let mut layer = CorsLayer::new().allow_methods([
        Method::GET,
        Method::POST,
        Method::PUT,
        Method::PATCH,
        Method::DELETE,
        Method::OPTIONS,
    ]);

    if config.allow_origins.len() == 1 && config.allow_origins[0] == "*" {
        layer = layer.allow_origin(Any);
    } else {
        let origins = config
            .allow_origins
            .iter()
            .map(|origin| {
                HeaderValue::from_str(origin).map_err(|err| {
                    AppError::bad_request(format!("非法 APP_ALLOW_ORIGINS 值 {origin}: {err}"))
                })
            })
            .collect::<AppResult<Vec<_>>>()?;
        layer = layer
            .allow_origin(AllowOrigin::list(origins))
            .allow_credentials(true);
    }

    if config.allow_headers.len() == 1 && config.allow_headers[0] == "*" {
        layer = layer.allow_headers(Any);
    } else {
        let headers = config
            .allow_headers
            .iter()
            .map(|header| {
                HeaderName::from_str(header).map_err(|err| {
                    AppError::bad_request(format!("非法 APP_ALLOW_HEADERS 值 {header}: {err}"))
                })
            })
            .collect::<AppResult<Vec<_>>>()?;
        layer = layer.allow_headers(headers);
    }

    Ok(layer)
}
