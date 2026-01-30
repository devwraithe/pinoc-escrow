use pinocchio::pubkey::find_program_address;
use pinocchio::{
    account_info::AccountInfo,
    instruction::{Seed, Signer},
    program_error::ProgramError,
    sysvars::{rent::Rent, Sysvar},
    ProgramResult,
};

use pinocchio_associated_token_account::instructions::Create;
use pinocchio_system::instructions::CreateAccount;

use crate::PinocchioError;

pub struct MakeInstructionData {
    pub seed: u64,
    pub receive: u64,
    pub amount: u64,
}
impl<'a> TryFrom<&'a [u8]> for MakeInstructionData {
    type Error = ProgramError;

    fn try_from(data: &'a [u8]) -> Result<Self, Self::Error> {
        if data.len() != size_of::<u64>() * 3 {
            return Err(ProgramError::InvalidInstructionData);
        }
        let seed = u64::from_le_bytes(data[0..8].try_into().unwrap());
        let receive = u64::from_le_bytes(data[8..16].try_into().unwrap());
        let amount = u64::from_le_bytes(data[16..24].try_into().unwrap());

        // Instruction checks
        if amount == 0 {
            return Err(ProgramError::InvalidInstructionData);
        }

        Ok(Self {
            seed,
            receive,
            amount,
        })
    }
}

pub struct SignerAccount;
impl SignerAccount {
    pub fn check(account: &AccountInfo) -> Result<(), ProgramError> {
        if !account.is_signer() {
            return Err(PinocchioError::NotSigner.into());
        }
        Ok(())
    }
}
pub struct MintInterface;
impl MintInterface {
    pub fn check(account: &AccountInfo) -> Result<(), ProgramError> {
        if account.data_len() != pinocchio_token::state::Mint::LEN {
            return Err(PinocchioError::InvalidAccountData.into());
        }
        Ok(())
    }
}

pub struct AssociatedTokenAccount;
impl AssociatedTokenAccount {
    pub fn check(
        ata: &AccountInfo,
        owner: &AccountInfo,
        mint: &AccountInfo, // Remove underscore - we need this!
        token_program: &AccountInfo,
    ) -> Result<(), ProgramError> {
        if find_program_address(
            &[
                owner.key().as_ref(),
                token_program.key().as_ref(),
                mint.key().as_ref(), // Use mint, not ata!
            ],
            &pinocchio_associated_token_account::ID,
        )
        .0
        .ne(ata.key())
        {
            return Err(PinocchioError::InvalidAddress.into());
        }
        Ok(())
    }

    pub fn init(
        account: &AccountInfo,
        mint: &AccountInfo,
        payer: &AccountInfo,
        owner: &AccountInfo,
        system_program: &AccountInfo,
        token_program: &AccountInfo,
    ) -> ProgramResult {
        Create {
            funding_account: payer,
            account,
            wallet: owner,
            mint,
            system_program,
            token_program,
        }
        .invoke()
    }

    pub fn init_if_needed(
        account: &AccountInfo,
        mint: &AccountInfo,
        payer: &AccountInfo,
        owner: &AccountInfo,
        system_program: &AccountInfo,
        token_program: &AccountInfo,
    ) -> ProgramResult {
        match Self::check(account, payer, mint, token_program) {
            Ok(_) => Ok(()),
            Err(_) => Self::init(account, mint, payer, owner, system_program, token_program),
        }
    }
}

pub struct ProgramAccount;

impl ProgramAccount {
    pub fn init<T>(
        payer: &AccountInfo,
        account: &AccountInfo,
        seeds: &[Seed; 4],
        space: usize,
    ) -> ProgramResult {
        let rent = Rent::get()?;
        let lamports = rent.minimum_balance(space);

        let signer = Signer::from(seeds);

        CreateAccount {
            from: payer,
            to: account,
            lamports,
            space: space as u64,
            owner: &crate::ID, // Your program becomes owner, not payer
        }
        .invoke_signed(&[signer])?; // Need ? for error propagation and &[seeds] wrapper

        Ok(())
    }

    pub fn check(account: &AccountInfo) -> Result<(), ProgramError> {
        if account.owner() != &pinocchio_token::ID {
            return Err(ProgramError::InvalidAccountOwner);
        }
        Ok(())
    }

    pub fn close(account: &AccountInfo, taker: &AccountInfo) -> ProgramResult {
        {
            let mut data = account.try_borrow_mut_data()?;
            data[0] = 0xff;
        }
        *taker.try_borrow_mut_lamports()? -= *account.try_borrow_lamports()?;
        account.resize(1)?;
        account.close()
    }
}
