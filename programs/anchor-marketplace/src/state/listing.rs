use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct Listing{
    pub maker: Pubkey, // creator address
    pub maker_mint: Pubkey, // The mint address of the NFT being sold
    pub price: u64, // The selling price in lamports 
    pub bump: u8,
}
