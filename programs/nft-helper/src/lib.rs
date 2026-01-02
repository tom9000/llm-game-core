use anchor_lang::prelude::*;

declare_id!("5eFpUg5KEpXw2VrU4Wa35CXafjmhNU7TuJM7DGo3qJhS");

#[program]
pub mod nft_helper {
    use super::*;

    /// Mint a compressed NFT using provided metadata URI.
    /// Note: No lamports are transferred. Caller must provide collection/tree accounts.
    pub fn mint_from_arweave(
        _ctx: Context<MintFromArweave>,
        _play_id: u64,
        _metadata_uri: String,
    ) -> Result<()> {
        // TODO: Bubblegum CPI to mint with leaf_owner = player
        Ok(())
    }

    /// Update NFT metadata after judgment (win/loss), optionally verify collection.
    pub fn update_after_judgment(
        _ctx: Context<UpdateAfterJudgment>,
        _play_id: u64,
        _metadata_uri: String,
        _won: bool,
    ) -> Result<()> {
        // TODO: Bubblegum CPI to update metadata/verification
        Ok(())
    }
}

#[derive(Accounts)]
pub struct MintFromArweave<'info> {
    /// Operational signer submitting the mint
    pub operational: Signer<'info>,
    /// Player who will be set as leaf_owner (no signature required here)
    /// CHECK: validated in CPI when wiring Bubblegum
    pub player: UncheckedAccount<'info>,
    /// CHECK: Merkle tree / bubblegum accounts, collection, log, compression, system_program to be added later
}

#[derive(Accounts)]
pub struct UpdateAfterJudgment<'info> {
    /// Operational signer submitting the update
    pub operational: Signer<'info>,
    /// Player (owner)
    /// CHECK: validated in CPI when wiring Bubblegum
    pub player: UncheckedAccount<'info>,
    /// CHECK: Merkle tree / bubblegum accounts, collection, log, compression, system_program to be added later
}
