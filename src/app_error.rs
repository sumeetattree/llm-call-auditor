use thiserror::Error;

/// Construct an [`AppError`] value.
///
/// ```
/// app_error!(e) // InternalServerError
/// app_error!("something went wrong")                    // InternalServerError
/// app_error!(InternalServerError, "bad state: {}", val)
/// app_error!(InvalidArgument, "bad input: {}", val)
/// ```
#[macro_export]
macro_rules! app_error {
    ($arg:expr) => {
        $crate::app_error::AppError::internal(::anyhow::anyhow!($arg))
    };
    ($fmt:literal $(, $arg:expr)*) => {
        $crate::app_error::AppError::internal(::anyhow::anyhow!($fmt $(, $arg)*))
    };

    (InternalServerError, $fmt:literal $(, $arg:expr)*) => {
        $crate::app_error::AppError::internal(::anyhow::anyhow!($fmt $(, $arg)*))
    };
    ($ty:ident, $fmt:literal $(, $arg:expr)*) => {
        $crate::app_error::AppError::$ty(Some(::std::format!($fmt $(, $arg)*)))
    };
}

/// Construct an [`AppError`] and early-return `Err(...)`. Accepts the same
/// syntax as [`app_error!`].
#[macro_export]
macro_rules! raise {
    ($($t:tt)*) => {
        return ::std::result::Result::Err($crate::app_error!($($t)*))
    };
}

#[derive(Debug, Error)]
pub enum AppError {
    // don't expose internal errors in public facing apis
    #[error("internal server error.")]
    InternalServerError(#[source] anyhow::Error),

    #[error("not found: {0:?}")]
    NotFound(Option<String>),

    #[error("invalid argument: {0:?}")]
    InvalidArgument(Option<String>),
}

impl AppError {
    pub fn internal<E>(e: E) -> Self
    where
        E: Into<anyhow::Error>,
    {
        let err = e.into();

        // TODO: in prod envs this should report instead
        tracing::error!("Uncaught Exception:\n\n {err:?}");

        AppError::InternalServerError(err)
    }

    pub fn message(&self) -> &str {
        match self {
            AppError::InternalServerError(_) => "internal server error",
            AppError::NotFound(msg) => msg.as_deref().unwrap_or("not found"),
            AppError::InvalidArgument(msg) => msg.as_deref().unwrap_or("invalid argument"),
        }
    }
}

impl From<AppError> for rmcp::model::ErrorData {
    fn from(e: AppError) -> Self {
        let msg = e.message().to_owned();

        match &e {
            AppError::InternalServerError(_) => Self::internal_error(msg, None),
            AppError::NotFound(_) => Self::new(
                rmcp::model::ErrorCode::RESOURCE_NOT_FOUND,
                msg,
                None,
            ),
            AppError::InvalidArgument(_) => Self::invalid_params(msg, None),
        }
    }
}

impl From<sqlx::Error> for AppError {
    fn from(e: sqlx::Error) -> Self {
        match e {
            sqlx::Error::RowNotFound => AppError::NotFound(None),
            _ => AppError::internal(e),
        }
    }
}
