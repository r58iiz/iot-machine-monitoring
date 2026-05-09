use actix_identity::Identity;
use actix_web::{Error, FromRequest, HttpRequest, dev::Payload, error::ErrorUnauthorized};
use db::models::user::UserRole;
use futures_util::future::{Ready, ready};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct AuthUser {
    pub user_id: i64,
    pub tenant_id: i64,
    pub email: String,
    pub role: UserRole,
}

impl FromRequest for AuthUser {
    type Error = Error;
    type Future = Ready<Result<Self, Self::Error>>;

    fn from_request(req: &HttpRequest, _: &mut Payload) -> Self::Future {
        let result = Identity::extract(req)
            .into_inner()
            .and_then(|identity| Ok(identity.id()?))
            .map_err(|_| ErrorUnauthorized("Unauthorized"))
            .and_then(|user_json| {
                serde_json::from_str::<AuthUser>(&user_json)
                    .map_err(|_| ErrorUnauthorized("Unauthorized"))
            });

        ready(result)
    }
}
