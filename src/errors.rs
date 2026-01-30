use {pinocchio::program_error::ProgramError, thiserror::Error};

#[derive(Clone, Debug, Eq, Error, PartialEq)]
pub enum PinocchioError {
    #[error("Lamport balance below rent-exempt threshold")]
    NotSigner,
    #[error("Lamport balance below rent-exempt threshold")]
    InvalidAccountData,
    #[error("Lamport balance below rent-exempt threshold")]
    InvalidAddress,
}
impl From<PinocchioError> for ProgramError {
    fn from(e: PinocchioError) -> Self {
        ProgramError::Custom(e as u32)
    }
}
