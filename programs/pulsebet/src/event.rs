use anchor_lang::prelude::*;

/// Emitted when a new market is created
#[event]
pub struct MarketCreated {
    /// Market PDA address
    pub market: Pubkey,
    
    /// Creator's wallet address
    pub creator: Pubkey,
    
    /// Market close timestamp (UNIX seconds)
    pub close_time: i64,
    
    /// Trading fee in basis points
    pub fee_bps: u16,
    
    /// URI pointing to off-chain metadata
    pub uri: String,
    
    /// Resolver pubkey (admin or multisig)
    pub resolver: Pubkey,
}

/// Emitted when a user places a bet
#[event]
pub struct BetPlaced {
    /// Market PDA address
    pub market: Pubkey,
    
    /// User's wallet address
    pub wallet: Pubkey,
    
    /// Side: "YES" or "NO"
    pub side: String,
    
    /// USDC amount deposited
    pub amount_in: u64,
    
    /// Shares minted to user
    pub shares_out: u128,
    
    /// New reserve_yes after trade
    pub reserve_yes: u64,
    
    /// New reserve_no after trade
    pub reserve_no: u64,
}

/// Emitted when a market is closed
#[event]
pub struct MarketClosed {
    /// Market PDA address
    pub market: Pubkey,
    
    /// Timestamp when closed
    pub closed_at: i64,
}

/// Emitted when a market outcome is resolved
#[event]
pub struct Resolved {
    /// Market PDA address
    pub market: Pubkey,
    
    /// Outcome: 1=YES, 2=NO, 3=INVALID
    pub outcome: u8,
    
    /// Resolver's pubkey who called this
    pub resolver: Pubkey,
    
    /// Optional URI with resolution reasoning/proof
    pub reason_uri: String,
    
    /// Timestamp when resolved
    pub resolved_at: i64,
}

/// Emitted when a user claims their winnings
#[event]
pub struct Claimed {
    /// Market PDA address
    pub market: Pubkey,
    
    /// User's wallet address
    pub wallet: Pubkey,
    
    /// USDC amount paid out
    pub amount_out: u64,
    
    /// Shares used from YES side (if any)
    pub shares_yes_used: u128,
    
    /// Shares used from NO side (if any)
    pub shares_no_used: u128,
}