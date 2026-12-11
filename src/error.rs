use std::io::Cursor;

use rocket::http::{ContentType, Status};
use rocket::request::Request;
use rocket::response::{self, Responder, Response};
use rocket::serde::json::{Value, json};
use thiserror::Error;

/// The single error type returned by every API handler.
///
/// Internal failures ([`ApiError::Database`], [`ApiError::Token`] and
/// [`ApiError::MissingUserId`]) never leak their details to the client: they are
/// logged and exposed as a generic `500 Internal Server Error`. Client errors
/// are rendered with a machine-readable `code` and a human-readable `message`.
#[derive(Debug, Error)]
pub enum ApiError<'l> {
    #[error("Invalid email or password")]
    InvalidCredentials,

    #[error("Authentication required")]
    Unauthorized,

    #[error("{0}")]
    BadRequest(&'l str),

    #[error("{0}")]
    NotFound(&'l str),

    #[error("{0}")]
    Conflict(&'l str),

    #[error("User record is missing an ID")]
    MissingUserId,

    #[error("Database error: {0}")]
    Database(#[from] rusql_alchemy::Error),

    #[error("Token error: {0}")]
    Token(#[from] rocket_security::Error),
}

impl<'l> ApiError<'l> {
    /// The HTTP status associated with this error.
    pub fn status(&self) -> Status {
        match self {
            Self::InvalidCredentials | Self::Unauthorized => Status::Unauthorized,
            Self::BadRequest(_) => Status::BadRequest,
            Self::NotFound(_) => Status::NotFound,
            Self::Conflict(_) => Status::Conflict,
            Self::MissingUserId | Self::Database(_) | Self::Token(_) => Status::InternalServerError,
        }
    }

    /// A stable, machine-readable error code.
    pub fn code(&self) -> &'static str {
        match self {
            Self::InvalidCredentials => "invalid_credentials",
            Self::Unauthorized => "unauthorized",
            Self::BadRequest(_) => "bad_request",
            Self::NotFound(_) => "not_found",
            Self::Conflict(_) => "conflict",
            Self::MissingUserId | Self::Database(_) | Self::Token(_) => "internal_error",
        }
    }

    /// Whether this error is an internal failure whose details must stay hidden.
    pub fn is_internal(&self) -> bool {
        matches!(
            self,
            Self::MissingUserId | Self::Database(_) | Self::Token(_)
        )
    }

    /// The message that is safe to send to the client.
    fn public_message(&self) -> String {
        if self.is_internal() {
            "Internal server error".to_owned()
        } else {
            self.to_string()
        }
    }
}

/// Builds the JSON body used by both [`ApiError`] and the route catchers so
/// every error response has the same shape:
///
/// ```json
/// { "error": { "code": "not_found", "message": "User not found" } }
/// ```
pub fn error_body(code: &str, message: &str) -> Value {
    json!({ "error": { "code": code, "message": message } })
}

impl<'r> Responder<'r, 'static> for ApiError<'r> {
    fn respond_to(self, _: &'r Request<'_>) -> response::Result<'static> {
        // Log internal failures with their full source chain before stripping
        // the details from the response.
        if self.is_internal() {
            rocket::error!("unhandled API error: {self:?}");
        }

        let body = error_body(self.code(), &self.public_message()).to_string();

        Response::build()
            .status(self.status())
            .header(ContentType::JSON)
            .sized_body(body.len(), Cursor::new(body))
            .ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn client_errors_map_to_http_status_and_code() {
        assert_eq!(ApiError::InvalidCredentials.status(), Status::Unauthorized);
        assert_eq!(ApiError::InvalidCredentials.code(), "invalid_credentials");
        assert_eq!(ApiError::Unauthorized.status(), Status::Unauthorized);
        assert_eq!(
            ApiError::BadRequest("bad".into()).status(),
            Status::BadRequest
        );
        assert_eq!(
            ApiError::NotFound("missing".into()).status(),
            Status::NotFound
        );
        assert_eq!(
            ApiError::Conflict("conflict".into()).status(),
            Status::Conflict
        );
    }

    #[test]
    fn internal_errors_do_not_leak_details() {
        let error = ApiError::MissingUserId;

        assert!(error.is_internal());
        assert_eq!(error.code(), "internal_error");
        assert_eq!(error.public_message(), "Internal server error");
    }

    #[test]
    fn error_body_has_a_stable_shape() {
        let body = error_body("not_found", "User not found");

        assert_eq!(body["error"]["code"], "not_found");
        assert_eq!(body["error"]["message"], "User not found");
    }
}
