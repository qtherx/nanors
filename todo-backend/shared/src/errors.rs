use actix_web::{HttpResponse, ResponseError, http::StatusCode};
use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Serialize, PartialEq)]
pub enum NanoServiceErrorStatus {
    NotFound,
    InvalidInput,
    Unauthorized,
    Unknown,
}

#[derive(Debug, Serialize, Error)]
#[error("{message}")]
pub struct NanoServiceError {
    pub message: String,
    pub status: NanoServiceErrorStatus,
}

impl NanoServiceError {
    pub fn new(message: impl Into<String>, status: NanoServiceErrorStatus) -> Self {
        Self {
            message: message.into(),
            status,
        }
    }
}

impl ResponseError for NanoServiceError {
    fn status_code(&self) -> StatusCode {
        match self.status {
            NanoServiceErrorStatus::NotFound => StatusCode::NOT_FOUND,
            NanoServiceErrorStatus::InvalidInput => StatusCode::BAD_REQUEST,
            NanoServiceErrorStatus::Unauthorized => StatusCode::UNAUTHORIZED,
            NanoServiceErrorStatus::Unknown => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    fn error_response(&self) -> HttpResponse {
        if self.status == NanoServiceErrorStatus::Unknown {
            tracing::error!(error = %self.message, "Internal server error");
            let opaque =
                NanoServiceError::new("Internal server error", NanoServiceErrorStatus::Unknown);
            return HttpResponse::build(self.status_code()).json(opaque);
        }
        HttpResponse::build(self.status_code()).json(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_status_codes_correctly() {
        let not_found = NanoServiceError::new("missing", NanoServiceErrorStatus::NotFound);
        assert_eq!(not_found.status_code(), StatusCode::NOT_FOUND);

        let invalid = NanoServiceError::new("bad", NanoServiceErrorStatus::InvalidInput);
        assert_eq!(invalid.status_code(), StatusCode::BAD_REQUEST);

        let unknown = NanoServiceError::new("boom", NanoServiceErrorStatus::Unknown);
        assert_eq!(unknown.status_code(), StatusCode::INTERNAL_SERVER_ERROR);
    }
}
