use std::sync::Arc;

use sqlx::PgPool;

use crate::{
    config::AppConfig,
    features::{
        auth::AuthService,
        users::{SharedUserRepository, UserRepository, UserService},
    },
    pkg::jwt::JwtService,
};

#[derive(Clone)]
pub struct AppState {
    pub config: Arc<AppConfig>,
    pub auth: AuthService,
    pub users: UserService,
}

impl AppState {
    pub fn new(config: AppConfig, db: PgPool) -> Self {
        let user_repository: SharedUserRepository = Arc::new(UserRepository::new(db));
        let jwt_service = JwtService::new(
            config.auth.jwt_secret.clone(),
            config.auth.jwt_issuer.clone(),
            config.auth.jwt_audience.clone(),
            config.auth.access_ttl_secs,
        );
        let users = UserService::new(user_repository.clone());
        let auth = AuthService::new(user_repository, jwt_service, config.auth.session_ttl_secs);

        Self {
            config: Arc::new(config),
            auth,
            users,
        }
    }
}
