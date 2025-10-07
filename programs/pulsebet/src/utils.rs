use anchor_lang::prelude::*;
use crate::errors::PulseBetError;

// ============================================================================
// Constants
// ============================================================================

/// Entry fee in basis points (150 = 1.5%)
pub const FEE_BPS: u16 = 150;

/// Betting cutoff before market close (60 seconds)
pub const BET_CUTOFF_SECONDS: i64 = 60;

/// Maximum bet as % of TVL in basis points (1000 = 10%)
pub const MAX_BET_TVL_RATIO_BPS: u16 = 1000;

/// Basis points denominator (100% = 10000 bps)
pub const BPS_DENOMINATOR: u128 = 10_000;

// ============================================================================
// Parimutuel Math - YES Side
// ============================================================================

/// Calculate shares for buying YES
/// 
/// # Arguments
/// * `amount_in` - USDC amount user is depositing
/// * `fee_bps` - Entry fee in basis points
/// 
/// # Returns
/// * `shares_out` - Shares to mint (1:1 with net amount after fee)
/// * `fee_amount` - Fee taken from deposit
/// * `net_amount` - Amount added to reserve_yes (after fee)
pub fn quote_buy_yes(
    amount_in: u64,
    fee_bps: u16,
) -> Result<(u128, u64, u64)> {
    require!(fee_bps <= 10_000, PulseBetError::InvalidFeeBps);
    
    // Calculate fee (rounded down)
    let fee_amount = (amount_in as u128)
        .checked_mul(fee_bps as u128)
        .ok_or(PulseBetError::ArithmeticOverflow)?
        .checked_div(BPS_DENOMINATOR)
        .ok_or(PulseBetError::ArithmeticOverflow)?;
    
    let fee_amount = fee_amount as u64;
    
    // Net amount after fee
    let net_amount = amount_in
        .checked_sub(fee_amount)
        .ok_or(PulseBetError::ArithmeticOverflow)?;
    
    // Shares minted 1:1 with net amount
    let shares_out = net_amount as u128;
    
    Ok((shares_out, fee_amount, net_amount))
}

// ============================================================================
// Parimutuel Math - NO Side
// ============================================================================

/// Calculate shares for buying NO (identical logic to YES)
/// 
/// # Arguments
/// * `amount_in` - USDC amount user is depositing
/// * `fee_bps` - Entry fee in basis points
/// 
/// # Returns
/// * `shares_out` - Shares to mint (1:1 with net amount after fee)
/// * `fee_amount` - Fee taken from deposit
/// * `net_amount` - Amount added to reserve_no (after fee)
pub fn quote_buy_no(
    amount_in: u64,
    fee_bps: u16,
) -> Result<(u128, u64, u64)> {
    // Identical to quote_buy_yes (parimutuel is symmetric)
    quote_buy_yes(amount_in, fee_bps)
}

// ============================================================================
// Claim Payout Calculation
// ============================================================================

/// Calculate payout for a winning position
/// 
/// # Parimutuel Formula:
/// - If YES wins: payout = user_shares_yes × (total_shares_no / total_shares_yes)
/// - If NO wins: payout = user_shares_no × (total_shares_yes / total_shares_no)
/// 
/// # Arguments
/// * `user_shares_winning` - User's shares on winning side
/// * `total_shares_winning` - Total shares on winning side
/// * `total_shares_losing` - Total shares on losing side
/// 
/// # Returns
/// * `payout` - USDC amount to pay user (rounded down)
pub fn calculate_payout(
    user_shares_winning: u128,
    total_shares_winning: u128,
    total_shares_losing: u128,
) -> Result<u64> {
    // Avoid division by zero
    require!(total_shares_winning > 0, PulseBetError::ArithmeticOverflow);
    
    // Payout = user_shares × (losing_pool / winning_pool)
    let payout = user_shares_winning
        .checked_mul(total_shares_losing)
        .ok_or(PulseBetError::ArithmeticOverflow)?
        .checked_div(total_shares_winning)
        .ok_or(PulseBetError::ArithmeticOverflow)?;
    
    // Convert to u64 (USDC has 6 decimals, unlikely to overflow in practice)
    let payout_u64 = u64::try_from(payout)
        .map_err(|_| PulseBetError::ArithmeticOverflow)?;
    
    Ok(payout_u64)
}

/// Calculate refund for INVALID outcome (return principal)
/// 
/// # Arguments
/// * `shares_yes` - User's YES shares
/// * `shares_no` - User's NO shares
/// 
/// # Returns
/// * `refund` - Total USDC to refund (shares are 1:1 with net deposits)
pub fn calculate_refund(
    shares_yes: u128,
    shares_no: u128,
) -> Result<u64> {
    let total_shares = shares_yes
        .checked_add(shares_no)
        .ok_or(PulseBetError::ArithmeticOverflow)?;
    
    let refund = u64::try_from(total_shares)
        .map_err(|_| PulseBetError::ArithmeticOverflow)?;
    
    Ok(refund)
}

// ============================================================================
// Display Odds Calculation (for UI/indexer)
// ============================================================================

/// Calculate implied probability for YES side
/// 
/// # Formula
/// p(YES) = total_shares_yes / (total_shares_yes + total_shares_no)
/// 
/// # Returns
/// * Probability as basis points (e.g., 5000 = 50%)
pub fn calculate_yes_odds_bps(
    total_shares_yes: u128,
    total_shares_no: u128,
) -> Result<u16> {
    let total = total_shares_yes
        .checked_add(total_shares_no)
        .ok_or(PulseBetError::ArithmeticOverflow)?;
    
    if total == 0 {
        return Ok(5000); // Default to 50/50 if no bets yet
    }
    
    let odds_bps = total_shares_yes
        .checked_mul(BPS_DENOMINATOR)
        .ok_or(PulseBetError::ArithmeticOverflow)?
        .checked_div(total)
        .ok_or(PulseBetError::ArithmeticOverflow)?;
    
    let odds_u16 = u16::try_from(odds_bps)
        .map_err(|_| PulseBetError::ArithmeticOverflow)?;
    
    Ok(odds_u16)
}

// ============================================================================
// Guard Functions
// ============================================================================

/// Check if bet is within cutoff window
/// 
/// # Arguments
/// * `current_time` - Current UNIX timestamp
/// * `close_time` - Market close timestamp
/// 
/// # Returns
/// * Error if too close to close_time
pub fn check_cutoff(current_time: i64, close_time: i64) -> Result<()> {
    let time_until_close = close_time
        .checked_sub(current_time)
        .ok_or(PulseBetError::ArithmeticOverflow)?;
    
    require!(
        time_until_close >= BET_CUTOFF_SECONDS,
        PulseBetError::AfterCutoff
    );
    
    Ok(())
}

/// Check if bet amount exceeds TVL cap
/// 
/// # Arguments
/// * `amount_in` - Bet amount (before fees)
/// * `current_tvl` - Current total value locked (reserve_yes + reserve_no)
/// 
/// # Returns
/// * Error if bet exceeds 10% of TVL
pub fn check_bet_cap(amount_in: u64, current_tvl: u64) -> Result<()> {
    // Max bet = TVL × (MAX_BET_TVL_RATIO_BPS / 10000)
    let max_bet = (current_tvl as u128)
        .checked_mul(MAX_BET_TVL_RATIO_BPS as u128)
        .ok_or(PulseBetError::ArithmeticOverflow)?
        .checked_div(BPS_DENOMINATOR)
        .ok_or(PulseBetError::ArithmeticOverflow)?;
    
    let max_bet_u64 = u64::try_from(max_bet)
        .map_err(|_| PulseBetError::ArithmeticOverflow)?;
    
    require!(
        amount_in <= max_bet_u64,
        PulseBetError::BetTooLarge
    );
    
    Ok(())
}

/// Validate slug length for PDA seed
/// 
/// # Arguments
/// * `slug` - Market slug string
/// 
/// # Returns
/// * Error if slug exceeds 32 bytes
pub fn validate_slug(slug: &str) -> Result<()> {
    require!(
        slug.as_bytes().len() <= 32,
        PulseBetError::SlugTooLong
    );
    Ok(())
}