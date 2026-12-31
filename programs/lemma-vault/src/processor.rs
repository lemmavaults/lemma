use lemma_interface::{
    convert_to_assets, convert_to_shares, shares_for_assets, ASSET_MINT_SEED, DECIMALS,
    FAUCET_AMOUNT, FAUCET_COOLDOWN_SECS, FAUCET_RECEIPT_LEN, FAUCET_SEED, IX_ACCRUE_YIELD,
    IX_DEPOSIT, IX_FAUCET, IX_INITIALIZE, IX_REDEEM, IX_SET_HARVEST_AUTHORITY, IX_WITHDRAW,
    SHARE_MINT_SEED, VAULT_SEED, VAULT_STATE_LEN, VAULT_TOKEN_SEED,
};
use lemma_math::share_bound_holds;
use solana_program::{
    account_info::{next_account_info, AccountInfo},
    clock::Clock,
    entrypoint::ProgramResult,
    program::{invoke, invoke_signed},
    program_error::ProgramError,
    program_pack::Pack,
    pubkey::Pubkey,
    rent::Rent,
    sysvar::Sysvar,
};
use solana_system_interface::{instruction as system_instruction, program as system_program};
use spl_token::{
    instruction as token_instruction,
    state::{Account as TokenAccount, Mint},
};

use crate::{
    error::VaultError,
    state::{FaucetReceipt, VaultState},
};

pub fn process(program_id: &Pubkey, accounts: &[AccountInfo], data: &[u8]) -> ProgramResult {
    let (tag, rest) = data
        .split_first()
        .ok_or(VaultError::InvalidInstruction)?;
    match *tag {
        IX_INITIALIZE => initialize(program_id, accounts),
        IX_FAUCET => faucet(program_id, accounts),
        IX_DEPOSIT => deposit(program_id, accounts, read_amount(rest)?),
        IX_REDEEM => redeem(program_id, accounts, read_amount(rest)?),
        IX_WITHDRAW => withdraw(program_id, accounts, read_amount(rest)?),
        IX_ACCRUE_YIELD => accrue_yield(program_id, accounts, read_amount(rest)?),
        IX_SET_HARVEST_AUTHORITY => set_harvest_authority(program_id, accounts, rest),
        _ => Err(VaultError::InvalidInstruction.into()),
    }
}

fn read_amount(data: &[u8]) -> Result<u64, ProgramError> {
    lemma_interface::read_u64(data).ok_or(VaultError::InvalidInstruction.into())
}

fn require_signer(account: &AccountInfo) -> ProgramResult {
    if account.is_signer {
        Ok(())
    } else {
        Err(VaultError::AccountNotSigner.into())
    }
}

fn require_writable(account: &AccountInfo) -> ProgramResult {
    if account.is_writable {
        Ok(())
    } else {
        Err(VaultError::AccountNotWritable.into())
    }
}

fn require_key(account: &AccountInfo, key: &Pubkey) -> ProgramResult {
    if account.key == key {
        Ok(())
    } else {
        Err(VaultError::InvalidPda.into())
    }
}

fn create_pda<'a>(
    payer: &AccountInfo<'a>,
    target: &AccountInfo<'a>,
    system: &AccountInfo<'a>,
    owner: &Pubkey,
    space: usize,
    seeds: &[&[u8]],
) -> ProgramResult {
    require_writable(target)?;
    if !system_program::check_id(system.key) {
        return Err(VaultError::InvalidProgram.into());
    }
    let rent = Rent::get()?.minimum_balance(space);
    if target.lamports() < rent {
        let need = rent
            .checked_sub(target.lamports())
            .ok_or(VaultError::MathOverflow)?;
        invoke(
            &system_instruction::transfer(payer.key, target.key, need),
            &[payer.clone(), target.clone(), system.clone()],
        )?;
    }
    if target.data_len() < space {
        invoke_signed(
            &system_instruction::allocate(target.key, space as u64),
            &[target.clone(), system.clone()],
            &[seeds],
        )?;
    }
    if target.owner != owner {
        invoke_signed(
            &system_instruction::assign(target.key, owner),
            &[target.clone(), system.clone()],
            &[seeds],
        )?;
    }
    Ok(())
}

fn load_vault(program_id: &Pubkey, vault_ai: &AccountInfo) -> Result<VaultState, ProgramError> {
    if vault_ai.owner != program_id {
        return Err(VaultError::InvalidOwner.into());
    }
    let state = VaultState::unpack(&vault_ai.try_borrow_data()?)?;
    let (expected, bump) = Pubkey::find_program_address(&[VAULT_SEED], program_id);
    if vault_ai.key != &expected || state.vault_bump != bump {
        return Err(VaultError::InvalidPda.into());
    }
    Ok(state)
}

fn token_amount(account: &AccountInfo) -> Result<u64, ProgramError> {
    if account.owner != &spl_token::ID {
        return Err(VaultError::InvalidTokenAccount.into());
    }
    Ok(TokenAccount::unpack(&account.try_borrow_data()?)?.amount)
}

fn mint_supply(account: &AccountInfo) -> Result<u64, ProgramError> {
    if account.owner != &spl_token::ID {
        return Err(VaultError::InvalidMint.into());
    }
    Ok(Mint::unpack(&account.try_borrow_data()?)?.supply)
}

fn initialize(program_id: &Pubkey, accounts: &[AccountInfo]) -> ProgramResult {
    let iter = &mut accounts.iter();
    let payer = next_account_info(iter)?;
    let vault = next_account_info(iter)?;
    let asset_mint = next_account_info(iter)?;
    let share_mint = next_account_info(iter)?;
    let vault_token = next_account_info(iter)?;
    let system = next_account_info(iter)?;
    let token_program = next_account_info(iter)?;

    require_signer(payer)?;
    require_writable(payer)?;
    if token_program.key != &spl_token::ID {
        return Err(VaultError::InvalidProgram.into());
    }
    if vault.owner == program_id && vault.data_len() >= VAULT_STATE_LEN {
        return Err(VaultError::AlreadyInitialized.into());
    }

    let (vault_key, vault_bump) = Pubkey::find_program_address(&[VAULT_SEED], program_id);
    let (asset_key, asset_bump) = Pubkey::find_program_address(&[ASSET_MINT_SEED], program_id);
    let (share_key, share_bump) = Pubkey::find_program_address(&[SHARE_MINT_SEED], program_id);
    let (token_key, token_bump) = Pubkey::find_program_address(&[VAULT_TOKEN_SEED], program_id);
    require_key(vault, &vault_key)?;
    require_key(asset_mint, &asset_key)?;
    require_key(share_mint, &share_key)?;
    require_key(vault_token, &token_key)?;

    create_pda(
        payer,
        vault,
        system,
        program_id,
        VAULT_STATE_LEN,
        &[VAULT_SEED, &[vault_bump]],
    )?;
    create_pda(
        payer,
        asset_mint,
        system,
        &spl_token::ID,
        Mint::LEN,
        &[ASSET_MINT_SEED, &[asset_bump]],
    )?;
    create_pda(
        payer,
        share_mint,
        system,
        &spl_token::ID,
        Mint::LEN,
        &[SHARE_MINT_SEED, &[share_bump]],
    )?;
    create_pda(
        payer,
        vault_token,
        system,
        &spl_token::ID,
        TokenAccount::LEN,
        &[VAULT_TOKEN_SEED, &[token_bump]],
    )?;

    invoke_signed(
        &token_instruction::initialize_mint2(
            token_program.key,
            asset_mint.key,
            vault.key,
            None,
            DECIMALS,
        )?,
        &[asset_mint.clone(), token_program.clone()],
        &[&[ASSET_MINT_SEED, &[asset_bump]]],
    )?;
    invoke_signed(
        &token_instruction::initialize_mint2(
            token_program.key,
            share_mint.key,
            vault.key,
            None,
            DECIMALS,
        )?,
        &[share_mint.clone(), token_program.clone()],
        &[&[SHARE_MINT_SEED, &[share_bump]]],
    )?;
    invoke_signed(
        &token_instruction::initialize_account3(
            token_program.key,
            vault_token.key,
            asset_mint.key,
            vault.key,
        )?,
        &[
            vault_token.clone(),
            asset_mint.clone(),
            token_program.clone(),
        ],
        &[&[VAULT_TOKEN_SEED, &[token_bump]]],
    )?;

    let state = VaultState {
        vault_bump,
        asset_mint_bump: asset_bump,
        share_mint_bump: share_bump,
        vault_token_bump: token_bump,
        harvest_authority: *payer.key,
        asset_mint: *asset_mint.key,
        share_mint: *share_mint.key,
        vault_token: *vault_token.key,
    };
    state.pack(&mut vault.try_borrow_mut_data()?)?;
    Ok(())
}

fn faucet(program_id: &Pubkey, accounts: &[AccountInfo]) -> ProgramResult {
    let iter = &mut accounts.iter();
    let user = next_account_info(iter)?;
    let vault = next_account_info(iter)?;
    let asset_mint = next_account_info(iter)?;
    let user_asset = next_account_info(iter)?;
    let receipt = next_account_info(iter)?;
    let system = next_account_info(iter)?;
    let token_program = next_account_info(iter)?;

    require_signer(user)?;
    require_writable(user)?;
    let state = load_vault(program_id, vault)?;
    require_key(asset_mint, &state.asset_mint)?;
    if token_program.key != &spl_token::ID {
        return Err(VaultError::InvalidProgram.into());
    }

    let (receipt_key, receipt_bump) =
        Pubkey::find_program_address(&[FAUCET_SEED, user.key.as_ref()], program_id);
    require_key(receipt, &receipt_key)?;

    let now = Clock::get()?.unix_timestamp;
    if receipt.owner == program_id && FaucetReceipt::is_initialized(&receipt.try_borrow_data()?) {
        let prev = FaucetReceipt::unpack(&receipt.try_borrow_data()?)?;
        let elapsed = now.saturating_sub(prev.last_claim_unix);
        if elapsed < FAUCET_COOLDOWN_SECS {
            return Err(VaultError::FaucetCooldown.into());
        }
    } else {
        create_pda(
            user,
            receipt,
            system,
            program_id,
            FAUCET_RECEIPT_LEN,
            &[FAUCET_SEED, user.key.as_ref(), &[receipt_bump]],
        )?;
    }

    invoke_signed(
        &token_instruction::mint_to(
            token_program.key,
            asset_mint.key,
            user_asset.key,
            vault.key,
            &[],
            FAUCET_AMOUNT,
        )?,
        &[
            asset_mint.clone(),
            user_asset.clone(),
            vault.clone(),
            token_program.clone(),
        ],
        &[&[VAULT_SEED, &[state.vault_bump]]],
    )?;

    FaucetReceipt {
        last_claim_unix: now,
    }
    .pack(&mut receipt.try_borrow_mut_data()?)?;
    Ok(())
}

fn deposit(program_id: &Pubkey, accounts: &[AccountInfo], amount: u64) -> ProgramResult {
    if amount == 0 {
        return Err(VaultError::ZeroAmount.into());
    }
    let iter = &mut accounts.iter();
    let user = next_account_info(iter)?;
    let vault = next_account_info(iter)?;
    let user_asset = next_account_info(iter)?;
    let vault_token = next_account_info(iter)?;
    let share_mint = next_account_info(iter)?;
    let user_share = next_account_info(iter)?;
    let token_program = next_account_info(iter)?;

    require_signer(user)?;
    let state = load_vault(program_id, vault)?;
    require_key(vault_token, &state.vault_token)?;
    require_key(share_mint, &state.share_mint)?;
    if token_program.key != &spl_token::ID {
        return Err(VaultError::InvalidProgram.into());
    }

    let total_assets = token_amount(vault_token)?;
    let total_shares = mint_supply(share_mint)?;
    if !share_bound_holds(total_assets, total_shares) {
        return Err(VaultError::MathOverflow.into());
    }
    let minted = convert_to_shares(amount, total_assets, total_shares)
        .ok_or(VaultError::MathOverflow)?;
    if minted == 0 {
        return Err(VaultError::ZeroShares.into());
    }

    invoke(
        &token_instruction::transfer(
            token_program.key,
            user_asset.key,
            vault_token.key,
            user.key,
            &[],
            amount,
        )?,
        &[
            user_asset.clone(),
            vault_token.clone(),
            user.clone(),
            token_program.clone(),
        ],
    )?;
    invoke_signed(
        &token_instruction::mint_to(
            token_program.key,
            share_mint.key,
            user_share.key,
            vault.key,
            &[],
            minted,
        )?,
        &[
            share_mint.clone(),
            user_share.clone(),
            vault.clone(),
            token_program.clone(),
        ],
        &[&[VAULT_SEED, &[state.vault_bump]]],
    )?;
    Ok(())
}

fn redeem(program_id: &Pubkey, accounts: &[AccountInfo], shares: u64) -> ProgramResult {
    if shares == 0 {
        return Err(VaultError::ZeroShares.into());
    }
    let ctx = load_exit_accounts(program_id, accounts)?;
    if shares > ctx.user_shares {
        return Err(VaultError::InsufficientShares.into());
    }
    let out = convert_to_assets(shares, ctx.total_assets, ctx.total_shares)
        .ok_or(VaultError::MathOverflow)?;
    if out == 0 {
        return Err(VaultError::ZeroAmount.into());
    }
    if out > ctx.total_assets {
        return Err(VaultError::InsufficientAssets.into());
    }
    pay_out(&ctx, shares, out)
}

fn withdraw(program_id: &Pubkey, accounts: &[AccountInfo], assets: u64) -> ProgramResult {
    if assets == 0 {
        return Err(VaultError::ZeroAmount.into());
    }
    let ctx = load_exit_accounts(program_id, accounts)?;
    let burn = shares_for_assets(assets, ctx.total_assets, ctx.total_shares)
        .ok_or(VaultError::MathOverflow)?;
    if burn == 0 {
        return Err(VaultError::ZeroShares.into());
    }
    if burn > ctx.user_shares {
        return Err(VaultError::InsufficientShares.into());
    }
    let out = convert_to_assets(burn, ctx.total_assets, ctx.total_shares)
        .ok_or(VaultError::MathOverflow)?;
    if out < assets {
        return Err(VaultError::InsufficientAssets.into());
    }
    if out > ctx.total_assets {
        return Err(VaultError::InsufficientAssets.into());
    }
    pay_out(&ctx, burn, assets)
}

struct ExitCtx<'a, 'b> {
    user: &'b AccountInfo<'a>,
    vault: &'b AccountInfo<'a>,
    user_asset: &'b AccountInfo<'a>,
    vault_token: &'b AccountInfo<'a>,
    share_mint: &'b AccountInfo<'a>,
    user_share: &'b AccountInfo<'a>,
    token_program: &'b AccountInfo<'a>,
    state: VaultState,
    total_assets: u64,
    total_shares: u64,
    user_shares: u64,
}

fn load_exit_accounts<'a, 'b>(
    program_id: &Pubkey,
    accounts: &'b [AccountInfo<'a>],
) -> Result<ExitCtx<'a, 'b>, ProgramError> {
    let iter = &mut accounts.iter();
    let user = next_account_info(iter)?;
    let vault = next_account_info(iter)?;
    let user_asset = next_account_info(iter)?;
    let vault_token = next_account_info(iter)?;
    let share_mint = next_account_info(iter)?;
    let user_share = next_account_info(iter)?;
    let token_program = next_account_info(iter)?;
    require_signer(user)?;
    let state = load_vault(program_id, vault)?;
    require_key(vault_token, &state.vault_token)?;
    require_key(share_mint, &state.share_mint)?;
    if token_program.key != &spl_token::ID {
        return Err(VaultError::InvalidProgram.into());
    }
    let total_assets = token_amount(vault_token)?;
    let total_shares = mint_supply(share_mint)?;
    let user_shares = token_amount(user_share)?;
    Ok(ExitCtx {
        user,
        vault,
        user_asset,
        vault_token,
        share_mint,
        user_share,
        token_program,
        state,
        total_assets,
        total_shares,
        user_shares,
    })
}

fn pay_out(ctx: &ExitCtx, shares: u64, assets: u64) -> ProgramResult {
    invoke(
        &token_instruction::burn(
            ctx.token_program.key,
            ctx.user_share.key,
            ctx.share_mint.key,
            ctx.user.key,
            &[],
            shares,
        )?,
        &[
            ctx.user_share.clone(),
            ctx.share_mint.clone(),
            ctx.user.clone(),
            ctx.token_program.clone(),
        ],
    )?;
    invoke_signed(
        &token_instruction::transfer(
            ctx.token_program.key,
            ctx.vault_token.key,
            ctx.user_asset.key,
            ctx.vault.key,
            &[],
            assets,
        )?,
        &[
            ctx.vault_token.clone(),
            ctx.user_asset.clone(),
            ctx.vault.clone(),
            ctx.token_program.clone(),
        ],
        &[&[VAULT_SEED, &[ctx.state.vault_bump]]],
    )?;
    Ok(())
}

fn accrue_yield(program_id: &Pubkey, accounts: &[AccountInfo], amount: u64) -> ProgramResult {
    if amount == 0 {
        return Err(VaultError::ZeroAmount.into());
    }
    let iter = &mut accounts.iter();
    let authority = next_account_info(iter)?;
    let vault = next_account_info(iter)?;
    let source = next_account_info(iter)?;
    let vault_token = next_account_info(iter)?;
    let token_program = next_account_info(iter)?;

    require_signer(authority)?;
    let state = load_vault(program_id, vault)?;
    if authority.key != &state.harvest_authority {
        return Err(VaultError::Unauthorized.into());
    }
    require_key(vault_token, &state.vault_token)?;
    if token_program.key != &spl_token::ID {
        return Err(VaultError::InvalidProgram.into());
    }
    invoke(
        &token_instruction::transfer(
            token_program.key,
            source.key,
            vault_token.key,
            authority.key,
            &[],
            amount,
        )?,
        &[
            source.clone(),
            vault_token.clone(),
            authority.clone(),
            token_program.clone(),
        ],
    )?;
    Ok(())
}

fn set_harvest_authority(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    rest: &[u8],
) -> ProgramResult {
    if rest.len() < 32 {
        return Err(VaultError::InvalidInstruction.into());
    }
    let iter = &mut accounts.iter();
    let authority = next_account_info(iter)?;
    let vault = next_account_info(iter)?;
    require_signer(authority)?;
    require_writable(vault)?;
    let mut state = load_vault(program_id, vault)?;
    if authority.key != &state.harvest_authority {
        return Err(VaultError::Unauthorized.into());
    }
    state.harvest_authority = Pubkey::new_from_array(rest[..32].try_into().unwrap());
    state.pack(&mut vault.try_borrow_mut_data()?)?;
    Ok(())
}
