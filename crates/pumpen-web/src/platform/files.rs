//! Platform adapter `files`. Owned by task #30.
#![allow(dead_code)] // Unused until the import flow uses it.

use wasm_bindgen::JsValue;
use wasm_bindgen_futures::JsFuture;
use web_sys::File;

/// Reading a picked file failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileError {
    /// The browser could not read the file; the text says why.
    Read(String),
}

impl std::fmt::Display for FileError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FileError::Read(msg) => write!(f, "could not read the file: {msg}"),
        }
    }
}

impl std::error::Error for FileError {}

fn read_error(e: JsValue) -> FileError {
    FileError::Read(
        e.as_string()
            .or_else(|| js_sys::JSON::stringify(&e).ok().and_then(|s| s.as_string()))
            .unwrap_or_else(|| "unknown error".to_string()),
    )
}

/// The whole file as UTF-8 text.
pub async fn read_file_text(file: &File) -> Result<String, FileError> {
    let text = JsFuture::from(file.text()).await.map_err(read_error)?;
    text.as_string()
        .ok_or_else(|| FileError::Read("not text".to_string()))
}

/// The whole file as bytes.
pub async fn read_file_bytes(file: &File) -> Result<Vec<u8>, FileError> {
    let buf = JsFuture::from(file.array_buffer())
        .await
        .map_err(read_error)?;
    Ok(js_sys::Uint8Array::new(&buf).to_vec())
}
