use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum AppError {
    #[error("Not found.")]
    NotFound,
    #[error("{0}")]
    BadRequest(String),
    #[error("Error occured.")]
    InternalError(anyhow::Error),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        use AppError::*;
        match self {
            NotFound => StatusCode::NOT_FOUND.into_response(),
            // 利用者が入力を直せるように、理由を本文で返す
            BadRequest(message) => (StatusCode::BAD_REQUEST, message).into_response(),
            // 原因は利用者に見せずにログへ残す（内部の情報を外に出さないため）
            InternalError(e) => {
                tracing::error!(error = ?e, "リクエストの処理に失敗しました");
                StatusCode::INTERNAL_SERVER_ERROR.into_response()
            }
        }
    }
}

pub type AppResult<T> = Result<T, AppError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_codes() {
        let status = |e: AppError| e.into_response().status();
        assert_eq!(status(AppError::NotFound), StatusCode::NOT_FOUND);
        assert_eq!(
            status(AppError::BadRequest("x".into())),
            StatusCode::BAD_REQUEST
        );
        assert_eq!(
            status(AppError::InternalError(anyhow::anyhow!("x"))),
            StatusCode::INTERNAL_SERVER_ERROR
        );
    }
}
