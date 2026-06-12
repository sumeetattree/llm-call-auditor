use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("internal server error: {0}")]
    InternalServerError(String),

    #[error("not found")]
    NotFound,

    #[error("invalid argument: {0}")]
    InvalidArgument(String),
}

impl From<AppError> for rmcp::model::ErrorData {
    fn from(e: AppError) -> Self {
        match e {
            AppError::InternalServerError(msg) => Self::internal_error(msg, None),
            AppError::NotFound => Self::new(
                rmcp::model::ErrorCode::RESOURCE_NOT_FOUND,
                "not found",
                None,
            ),
            AppError::InvalidArgument(msg) => Self::invalid_params(msg, None),
        }
    }
}

impl From<sqlx::Error> for AppError {
    fn from(e: sqlx::Error) -> Self {
        match e {
            sqlx::Error::RowNotFound => AppError::NotFound,
            _ => AppError::InternalServerError(e.to_string()),
        }
    }
}
