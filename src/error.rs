use thiserror::Error;

#[derive(Error, Debug)]
pub enum VcoError {
    #[error("user error: {0}")]
    User(String),
    #[error("repository error: {0}")]
    Repo(String),
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),
}

impl From<VcoError> for pyo3::PyErr {
    fn from(e: VcoError) -> Self {
        let msg = e.to_string();
        match e {
            VcoError::User(_) => pyo3::exceptions::PyValueError::new_err(msg),
            VcoError::Repo(_) => pyo3::exceptions::PyRuntimeError::new_err(msg),
            VcoError::Io(_) => pyo3::exceptions::PyOSError::new_err(msg),
            VcoError::Json(_) => pyo3::exceptions::PyValueError::new_err(msg),
        }
    }
  } 
