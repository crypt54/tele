use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("client disconnected!")]
    Io(#[from] std::io::Error),

    #[error("wincode read error")]
    WincodeReadError(#[from] wincode::error::ReadError),

    #[error("wincode write error")]
    WincodeWriteError(#[from] wincode::error::WriteError),

    #[error("room exists")]
    RoomExists,

    #[error("data not found")]
    DataNotFound,
}
