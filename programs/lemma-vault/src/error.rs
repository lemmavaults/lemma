use solana_program::program_error::ProgramError;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum VaultError {
    InvalidInstruction = 0,
    AlreadyInitialized = 1,
    Uninitialized = 2,
    InvalidPda = 3,
    InvalidOwner = 4,
    InvalidMint = 5,
    InvalidTokenAccount = 6,
    ZeroAmount = 7,
    ZeroShares = 8,
    InsufficientShares = 9,
    InsufficientAssets = 10,
    MathOverflow = 11,
    Unauthorized = 12,
    FaucetCooldown = 13,
    InvalidProgram = 14,
    AccountNotSigner = 15,
    AccountNotWritable = 16,
}

impl From<VaultError> for ProgramError {
    fn from(value: VaultError) -> Self {
        ProgramError::Custom(value as u32)
    }
}
