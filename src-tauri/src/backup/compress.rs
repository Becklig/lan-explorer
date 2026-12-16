use crate::error::{AppError, AppResult};

pub fn compress(data: &[u8]) -> AppResult<Vec<u8>> {
    zstd::stream::encode_all(data, 3).map_err(AppError::from)
}

pub fn decompress(data: &[u8]) -> AppResult<Vec<u8>> {
    zstd::stream::decode_all(data).map_err(AppError::from)
}
