use anchor_lang::prelude::*;

#[error_code]
pub enum PulseBetError {
    #[msg("Market is not open for trading")]
    MarketNotOpen,
    
    #[msg("Market is already closed")]
    MarketClosed,
    
    #[msg("Market has already been resolved")]
    AlreadyResolved,
    
    #[msg("Cannot close market yet - close time not reached")]
    TooEarlyToClose,
    
    #[msg("Only the resolver can resolve this market")]
    UnauthorizedResolver,
    
    #[msg("Position has already been claimed")]
    AlreadyClaimed,
    
    #[msg("Invalid outcome value (must be 1=YES, 2=NO, or 3=INVALID)")]
    InvalidOutcome,
    
    #[msg("Bet amount exceeds maximum allowed (10% of TVL)")]
    BetTooLarge,
    
    #[msg("Betting cutoff reached - too close to market close time")]
    AfterCutoff,
    
    #[msg("Market slug exceeds maximum length of 32 bytes")]
    SlugTooLong,
    
    #[msg("Market must be closed before resolving")]
    MarketNotClosed,
    
    #[msg("Market must be resolved before claiming")]
    MarketNotResolved,
    
    #[msg("No shares to claim")]
    NoSharesToClaim,
    
    #[msg("Arithmetic overflow in calculation")]
    ArithmeticOverflow,
    
    #[msg("Invalid fee basis points (must be <= 10000)")]
    InvalidFeeBps,
    
    #[msg("Insufficient reserves for trade")]
    InsufficientReserves,
}