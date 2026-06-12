use time::Duration;
use tower_sessions::{Expiry, Session};
use uuid::Uuid;
use validator::Validate;

use crate::{
    common::{
        error::{AppError, AppResult},
        extractor::CurrentUser,
    },
    features::{
        auth::{AuthResponse, LoginRequest, RegisterRequest, SESSION_AUTH_KEY, SessionAuth},
        system::{ALLOW_REGISTRATION, SharedSystemSettingRepository},
        users::{SharedUserRepository, UserProfile},
    },
    pkg::{crypto, jwt::JwtService},
};

#[derive(Clone)]
pub struct AuthService {
    user_repository: SharedUserRepository,
    setting_repository: SharedSystemSettingRepository,
    jwt: JwtService,
    session_ttl_secs: i64,
}

impl AuthService {
    pub fn new(
        user_repository: SharedUserRepository,
        setting_repository: SharedSystemSettingRepository,
        jwt: JwtService,
        session_ttl_secs: i64,
    ) -> Self {
        Self {
            user_repository,
            setting_repository,
            jwt,
            session_ttl_secs,
        }
    }

    pub async fn register(&self, payload: RegisterRequest) -> AppResult<UserProfile> {
        payload.validate().map_err(AppError::validation)?;
        let username = payload.username.trim();
        if !(3..=32).contains(&username.chars().count()) {
            return Err(AppError::bad_request("用户名长度需在 3-32 之间"));
        }

        // 检查是否允许注册
        let allow_setting = self.setting_repository.get(ALLOW_REGISTRATION).await?;
        let allow_registration = match allow_setting {
            Some(setting) => parse_setting_bool(ALLOW_REGISTRATION, &setting.value)?,
            None => true,
        };
        if !allow_registration {
            return Err(AppError::forbidden("当前禁止新用户注册"));
        }

        let email = normalize_email(&payload.email);
        if self.user_repository.find_by_email(&email).await?.is_some() {
            return Err(AppError::conflict("邮箱已被注册"));
        }

        let password_hash = crypto::hash_password(&payload.password)?;
        let user = self
            .user_repository
            .create_user(username, &email, &password_hash)
            .await?;

        Ok(user.into())
    }

    pub async fn login(&self, payload: LoginRequest, session: &Session) -> AppResult<AuthResponse> {
        payload.validate().map_err(AppError::validation)?;

        let email = normalize_email(&payload.email);
        let user = self
            .user_repository
            .find_by_email(&email)
            .await?
            .ok_or_else(|| AppError::unauthorized("邮箱或密码错误"))?;

        if !user.is_active {
            return Err(AppError::forbidden("用户已被禁用"));
        }

        if !crypto::verify_password(&user.password_hash, &payload.password) {
            return Err(AppError::unauthorized("邮箱或密码错误"));
        }

        let profile = UserProfile::from(user.clone());
        let session_user = SessionAuth {
            user_id: user.id,
            email: user.email.clone(),
            username: user.username.clone(),
            is_admin: user.is_admin,
        };

        session.flush().await?;
        session.set_expiry(Some(Expiry::OnInactivity(Duration::seconds(
            self.session_ttl_secs,
        ))));
        session.insert(SESSION_AUTH_KEY, &session_user).await?;
        session.save().await?;

        let session_id = session
            .id()
            .map(|id| id.to_string())
            .ok_or_else(|| AppError::internal("未能生成会话 ID"))?;
        let access_token = self.jwt.encode_access_token(&profile, &session_id)?;

        Ok(AuthResponse {
            access_token,
            token_type: "Bearer",
            expires_in: self.jwt.access_ttl_secs(),
            user: profile,
        })
    }

    pub async fn refresh(&self, session: &Session) -> AppResult<AuthResponse> {
        let session_user = self.session_user(session).await?;
        let user = self
            .user_repository
            .find_by_id(session_user.user_id)
            .await?
            .ok_or_else(|| AppError::unauthorized("会话用户不存在"))?;

        if !user.is_active {
            return Err(AppError::forbidden("用户已被禁用"));
        }

        let profile = UserProfile::from(user);
        let session_id = session
            .id()
            .map(|id| id.to_string())
            .ok_or_else(|| AppError::unauthorized("会话已失效"))?;
        let access_token = self.jwt.encode_access_token(&profile, &session_id)?;

        Ok(AuthResponse {
            access_token,
            token_type: "Bearer",
            expires_in: self.jwt.access_ttl_secs(),
            user: profile,
        })
    }

    pub async fn logout(&self, session: &Session) -> AppResult<()> {
        session.flush().await?;
        Ok(())
    }

    pub async fn authorize(&self, session: &Session, token: &str) -> AppResult<CurrentUser> {
        let claims = self.jwt.decode_access_token(token)?;
        let session_user = self.session_user(session).await?;
        let session_id = session
            .id()
            .map(|id| id.to_string())
            .ok_or_else(|| AppError::unauthorized("会话不存在或已过期"))?;

        if session_id != claims.sid {
            return Err(AppError::unauthorized("令牌与当前会话不匹配"));
        }

        let claim_user_id = Uuid::parse_str(&claims.sub)
            .map_err(|_| AppError::unauthorized("令牌中的用户标识无效"))?;

        if claim_user_id != session_user.user_id {
            return Err(AppError::unauthorized("令牌与会话用户不一致"));
        }

        let user = self
            .user_repository
            .find_by_id(session_user.user_id)
            .await?
            .ok_or_else(|| AppError::unauthorized("会话用户不存在"))?;

        current_user_from_session_and_user(&session_user, session_id, user)
    }

    async fn session_user(&self, session: &Session) -> AppResult<SessionAuth> {
        session
            .get::<SessionAuth>(SESSION_AUTH_KEY)
            .await?
            .ok_or_else(|| AppError::unauthorized("请先登录"))
    }
}

fn normalize_email(email: &str) -> String {
    email.trim().to_ascii_lowercase()
}

fn parse_setting_bool(key: &str, value: &str) -> AppResult<bool> {
    match value.trim().to_ascii_lowercase().as_str() {
        "true" => Ok(true),
        "false" => Ok(false),
        _ => Err(AppError::internal(format!(
            "系统设置 {key} 的值必须是 true 或 false"
        ))),
    }
}

fn current_user_from_session_and_user(
    session_user: &SessionAuth,
    session_id: String,
    user: crate::features::users::User,
) -> AppResult<CurrentUser> {
    if !user.is_active {
        return Err(AppError::forbidden("用户已被禁用"));
    }

    Ok(CurrentUser::new(
        session_user.user_id,
        user.email,
        user.username,
        session_id,
        user.is_admin,
    ))
}

#[cfg(test)]
mod tests {
    use time::OffsetDateTime;

    use super::*;
    use crate::features::users::User;

    fn user_with_flags(user_id: Uuid, is_active: bool, is_admin: bool) -> User {
        let now = OffsetDateTime::now_utc();
        User {
            id: user_id,
            username: "current-name".to_string(),
            email: "current@example.com".to_string(),
            password_hash: "hash".to_string(),
            is_active,
            is_admin,
            created_at: now,
            updated_at: now,
        }
    }

    fn stale_session(user_id: Uuid) -> SessionAuth {
        SessionAuth {
            user_id,
            email: "stale@example.com".to_string(),
            username: "stale-name".to_string(),
            is_admin: true,
        }
    }

    #[test]
    fn authorization_uses_current_database_user_flags() {
        let user_id = Uuid::new_v4();
        let current_user = current_user_from_session_and_user(
            &stale_session(user_id),
            "session-1".to_string(),
            user_with_flags(user_id, true, false),
        )
        .expect("active user should authorize");

        assert_eq!(current_user.user_id, user_id);
        assert_eq!(current_user.email, "current@example.com");
        assert_eq!(current_user.username, "current-name");
        assert!(!current_user.is_admin);
    }

    #[test]
    fn authorization_rejects_disabled_database_user() {
        let user_id = Uuid::new_v4();
        let err = current_user_from_session_and_user(
            &stale_session(user_id),
            "session-1".to_string(),
            user_with_flags(user_id, false, true),
        )
        .expect_err("disabled user should be rejected");

        assert!(matches!(err, AppError::Forbidden(_)));
    }
}
