use anchor_lang::prelude::*;

/// Market PDA: tracks a single prediction market
/// Seed: [b"market", creator.key(), slug.as_bytes()]
#[account]
#[derive(InitSpace)]
pub struct Market {
    /// Creator's pubkey (informational, not authority)
    pub creator: Pubkey,
    
    /// Market closes at this UNIX timestamp (seconds)
    pub close_time: i64,
    
    /// Trading fee in basis points (e.g., 150 = 1.5%)
    pub fee_bps: u16,
    
    /// True once close_time is reached and close_market is called
    pub closed: bool,
    
    /// True once outcome is set by resolver
    pub resolved: bool,
    
    /// Outcome: 0=unset, 1=YES, 2=NO, 3=INVALID
    pub outcome: u8,
    
    /// Pubkey authorized to resolve (admin or Squads multisig)
    pub resolver: Pubkey,
    
    /// Cached USDC balance in vault_yes (updated on each trade)
    pub reserve_yes: u64,
    
    /// Cached USDC balance in vault_no (updated on each trade)
    pub reserve_no: u64,
    
    /// Total shares minted for YES side (for pro-rata claims)
    pub total_shares_yes: u128,
    
    /// Total shares minted for NO side (for pro-rata claims)
    pub total_shares_no: u128,
    
    /// Optional protocol treasury fee in bps (default 0 for MVP)
    pub treasury_bps: u16,
    
    /// URI pointing to off-chain metadata (IPFS/Arweave JSON)
    #[max_len(200)]
    pub uri: String,
    
    /// PDA bump seed
    pub bump: u8,
}

/// MarketPosition PDA: tracks a user's shares in a specific market
/// Seed: [b"pos", market.key(), wallet.key()]
#[account]
#[derive(InitSpace)]
pub struct MarketPosition {
    /// User's wallet pubkey
    pub wallet: Pubkey,
    
    /// Shares held on YES side
    pub shares_yes: u128,
    
    /// Shares held on NO side
    pub shares_no: u128,
    
    /// True if user has claimed their winnings
    pub claimed: bool,
    
    /// PDA bump seed
    pub bump: u8,
}

impl Market {
    /// Check if market is open for trading
    pub fn is_open(&self) -> bool {
        !self.closed && !self.resolved
    }
    
    /// Get total value locked (TVL) in USDC
    pub fn tvl(&self) -> u64 {
        self.reserve_yes.saturating_add(self.reserve_no)
    }
}

impl MarketPosition {
    /// Check if position has any shares
    pub fn has_shares(&self) -> bool {
        self.shares_yes > 0 || self.shares_no > 0
    }
}