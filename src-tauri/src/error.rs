use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    
    #[error("Process error: {0}")]
    Process(String),
    
    #[error("Not found: {0}")]
    NotFound(String),
    
    #[error("Invalid State: {0}")]
    InvalidState(String),
    
    #[error("Canceled")]
    Canceled,
    
    #[error("System error: {0}")]
    System(String),
}

impl serde::Serialize for AppError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::ser::Serializer,
    {
        serializer.serialize_str(self.to_string().as_ref())
    }
}
