use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)] 
pub struct Marketplace {
    pub admin: Pubkey,
    pub fee: u16, 
    pub bump: u8,
    pub treasury_bump: u8, // PDA bump seed for the marketplace treasury account
    pub rewards_bump: u8, // PDA bump seed for the marketplace rewards distribution account
    #[max_len(32)]
    pub name: String, // The name of the marketplace used for branding and identification
}
