use anchor_lang::prelude::*;

declare_id!("AoQqLbaDRBsV9ULq1xwScgadUmsNfncNtjLk3PvfGts7");

#[program]
pub mod game_core {
    use super::*;

    pub fn initialize(
        ctx: Context<Initialize>,
        seed: String,
        min_bet: u64,
        max_bet: u64,
        house_edge_bps: u16,
    ) -> Result<()> {
        let game_state = &mut ctx.accounts.game_state;
        game_state.admin = ctx.accounts.admin.key();
        game_state.operational = ctx.accounts.operational.key();
        game_state.seed = seed.clone();
        game_state.min_bet = min_bet;
        game_state.max_bet = max_bet;
        game_state.house_edge_bps = house_edge_bps;
        game_state.total_plays = 0;
        game_state.treasury = ctx.accounts.treasury.key();
        game_state.bump = ctx.bumps.game_state;

        let treasury = &mut ctx.accounts.treasury;
        treasury.bump = ctx.bumps.treasury;
        treasury.lifetime_in = 0;
        treasury.lifetime_out = 0;

        Ok(())
    }

    pub fn create_play(
        ctx: Context<CreatePlay>,
        play_text: String,
        nominal_bet: u64,
    ) -> Result<()> {
        require!(play_text.len() <= 500, GameError::InvalidPlayTextLength);
        let game_state = &mut ctx.accounts.game_state;
        require!(
            nominal_bet >= game_state.min_bet,
            GameError::InvalidBetAmount
        );
        require!(
            nominal_bet <= game_state.max_bet,
            GameError::InvalidBetAmount
        );

        let house_edge = (nominal_bet as u128)
            .checked_mul(game_state.house_edge_bps as u128)
            .unwrap()
            .checked_div(10_000)
            .unwrap() as u64;
        let total = nominal_bet
            .checked_add(house_edge)
            .ok_or(GameError::ArithmeticOverflow)?;

        let cpi_ctx = CpiContext::new(
            ctx.accounts.system_program.to_account_info(),
            anchor_lang::system_program::Transfer {
                from: ctx.accounts.player.to_account_info(),
                to: ctx.accounts.treasury.to_account_info(),
            },
        );
        anchor_lang::system_program::transfer(cpi_ctx, total)?;

        let treasury = &mut ctx.accounts.treasury;
        treasury.lifetime_in = treasury
            .lifetime_in
            .checked_add(total)
            .ok_or(GameError::ArithmeticOverflow)?;

        let leaf_index = game_state.total_plays;
        game_state.total_plays = game_state
            .total_plays
            .checked_add(1)
            .ok_or(GameError::ArithmeticOverflow)?;

        let play = &mut ctx.accounts.play;
        play.leaf_index = leaf_index;
        play.player = ctx.accounts.player.key();
        play.bet_amount = nominal_bet;
        play.house_edge = house_edge;
        play.total_amount = total;
        play.status = PlayStatus::Pending;
        play.created_at = Clock::get()?.unix_timestamp;
        play.bump = ctx.bumps.play;

        let player_account = &mut ctx.accounts.player_account;
        player_account.bump = ctx.bumps.player_account;
        player_account.plays = player_account
            .plays
            .checked_add(1)
            .ok_or(GameError::ArithmeticOverflow)?;
        player_account.total_wagered = player_account
            .total_wagered
            .checked_add(nominal_bet)
            .ok_or(GameError::ArithmeticOverflow)?;

        Ok(())
    }

    pub fn submit_judgment(
        ctx: Context<SubmitJudgment>,
        won: bool,
        prompt_uri: String,
        judgment_uri: String,
    ) -> Result<()> {
        require_keys_eq!(
            ctx.accounts.operational.key(),
            ctx.accounts.game_state.operational,
            GameError::InvalidAuthority
        );

        let play = &mut ctx.accounts.play;
        require!(play.status == PlayStatus::Pending, GameError::AlreadyJudged);

        // Validate URI lengths
        require!(prompt_uri.len() <= 100, GameError::InvalidPlayTextLength); // Reusing error code for simplicity
        require!(judgment_uri.len() <= 100, GameError::InvalidPlayTextLength);

        let payout = if won {
            play.bet_amount
                .checked_mul(2)
                .ok_or(GameError::ArithmeticOverflow)?
        } else {
            0
        };

        if won {
            let rent_exempt = Rent::get()?.minimum_balance(0);
            let available = ctx
                .accounts
                .treasury
                .to_account_info()
                .lamports()
                .saturating_sub(rent_exempt);
            require!(available >= payout, GameError::InsufficientTreasury);

            **ctx
                .accounts
                .treasury
                .to_account_info()
                .try_borrow_mut_lamports()? -= payout;
            **ctx
                .accounts
                .player
                .to_account_info()
                .try_borrow_mut_lamports()? += payout;

            ctx.accounts.treasury.lifetime_out = ctx
                .accounts
                .treasury
                .lifetime_out
                .checked_add(payout)
                .ok_or(GameError::ArithmeticOverflow)?;

            ctx.accounts.player_account.wins = ctx
                .accounts
                .player_account
                .wins
                .checked_add(1)
                .ok_or(GameError::ArithmeticOverflow)?;
            ctx.accounts.player_account.total_won = ctx
                .accounts
                .player_account
                .total_won
                .checked_add(payout)
                .ok_or(GameError::ArithmeticOverflow)?;
        } else {
            ctx.accounts.player_account.losses = ctx
                .accounts
                .player_account
                .losses
                .checked_add(1)
                .ok_or(GameError::ArithmeticOverflow)?;
            ctx.accounts.player_account.total_lost = ctx
                .accounts
                .player_account
                .total_lost
                .checked_add(play.bet_amount)
                .ok_or(GameError::ArithmeticOverflow)?;
        }

        play.status = if won {
            PlayStatus::Win
        } else {
            PlayStatus::Loss
        };
        play.judged_at = Some(Clock::get()?.unix_timestamp);
        play.prompt_uri = Some(prompt_uri);
        play.judgment_uri = Some(judgment_uri);

        Ok(())
    }

    pub fn withdraw_treasury(
        ctx: Context<WithdrawTreasury>,
        amount: u64,
    ) -> Result<()> {
        // Only admin can withdraw
        require_keys_eq!(
            ctx.accounts.admin.key(),
            ctx.accounts.game_state.admin,
            GameError::InvalidAuthority
        );

        require!(amount > 0, GameError::InvalidBetAmount);

        let rent_exempt = Rent::get()?.minimum_balance(0);
        let available = ctx
            .accounts
            .treasury
            .to_account_info()
            .lamports()
            .saturating_sub(rent_exempt);
        require!(available >= amount, GameError::InsufficientTreasury);

        let seeds: &[&[u8]] = &[
            b"treasury",
            ctx.accounts.game_state.seed.as_bytes(),
            &[ctx.accounts.treasury.bump],
        ];
        let signer = &[seeds];

        let cpi_ctx = CpiContext::new_with_signer(
            ctx.accounts.system_program.to_account_info(),
            anchor_lang::system_program::Transfer {
                from: ctx.accounts.treasury.to_account_info(),
                to: ctx.accounts.destination.to_account_info(),
            },
            signer,
        );
        anchor_lang::system_program::transfer(cpi_ctx, amount)?;

        ctx.accounts.treasury.lifetime_out = ctx
            .accounts
            .treasury
            .lifetime_out
            .checked_add(amount)
            .ok_or(GameError::ArithmeticOverflow)?;

        Ok(())
    }
}

// Accounts

#[derive(Accounts)]
#[instruction(seed: String)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    pub operational: Signer<'info>,
    #[account(
        init,
        payer = admin,
        space = 8 + GameState::SPACE,
        seeds = [b"game_state", seed.as_bytes()],
        bump
    )]
    pub game_state: Account<'info, GameState>,
    #[account(
        init,
        payer = admin,
        space = 8 + Treasury::SPACE,
        seeds = [b"treasury", seed.as_bytes()],
        bump
    )]
    pub treasury: Account<'info, Treasury>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct CreatePlay<'info> {
    #[account(mut)]
    pub player: Signer<'info>,
    #[account(mut)]
    pub game_state: Account<'info, GameState>,
    #[account(
        mut,
        seeds = [b"treasury", game_state.seed.as_bytes()],
        bump = treasury.bump
    )]
    pub treasury: Account<'info, Treasury>,
    #[account(
        init_if_needed,
        payer = player,
        space = 8 + PlayerAccount::SPACE,
        seeds = [b"player", player.key().as_ref()],
        bump
    )]
    pub player_account: Account<'info, PlayerAccount>,
    #[account(
        init,
        payer = player,
        space = 8 + Play::SPACE,
        seeds = [b"play", game_state.key().as_ref(), &game_state.total_plays.to_le_bytes()],
        bump
    )]
    pub play: Account<'info, Play>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct SubmitJudgment<'info> {
    pub operational: Signer<'info>,
    #[account(mut)]
    pub player: UncheckedAccount<'info>,
    #[account(mut)]
    pub game_state: Account<'info, GameState>,
    #[account(
        mut,
        seeds = [b"treasury", game_state.seed.as_bytes()],
        bump = treasury.bump
    )]
    pub treasury: Account<'info, Treasury>,
    #[account(
        mut,
        seeds = [b"player", player.key().as_ref()],
        bump = player_account.bump
    )]
    pub player_account: Account<'info, PlayerAccount>,
    #[account(
        mut,
        seeds = [b"play", game_state.key().as_ref(), &play.leaf_index.to_le_bytes()],
        bump = play.bump
    )]
    pub play: Account<'info, Play>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct WithdrawTreasury<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    #[account(mut)]
    pub game_state: Account<'info, GameState>,
    #[account(
        mut,
        seeds = [b"treasury", game_state.seed.as_bytes()],
        bump = treasury.bump
    )]
    pub treasury: Account<'info, Treasury>,
    /// CHECK: destination can be any account to receive lamports
    #[account(mut)]
    pub destination: UncheckedAccount<'info>,
    pub system_program: Program<'info, System>,
}

// State

#[account]
pub struct GameState {
    pub admin: Pubkey,
    pub operational: Pubkey,
    pub treasury: Pubkey,
    pub seed: String,
    pub min_bet: u64,
    pub max_bet: u64,
    pub house_edge_bps: u16,
    pub total_plays: u64,
    pub bump: u8,
}

impl GameState {
    pub const SPACE: usize = 32 + 32 + 32 + 4 + 32 + 8 + 8 + 2 + 8 + 1;
}

#[account]
pub struct Treasury {
    pub lifetime_in: u64,
    pub lifetime_out: u64,
    pub bump: u8,
}

impl Treasury {
    pub const SPACE: usize = 8 + 8 + 1;
}

#[account]
pub struct PlayerAccount {
    pub plays: u64,
    pub wins: u64,
    pub losses: u64,
    pub total_wagered: u64,
    pub total_won: u64,
    pub total_lost: u64,
    pub bump: u8,
}

impl PlayerAccount {
    pub const SPACE: usize = 8 * 6 + 1;
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, PartialEq, Eq)]
pub enum PlayStatus {
    Pending,
    Win,
    Loss,
}

#[account]
pub struct Play {
    pub leaf_index: u64,
    pub player: Pubkey,
    pub bet_amount: u64,
    pub house_edge: u64,
    pub total_amount: u64,
    pub status: PlayStatus,
    pub created_at: i64,
    pub judged_at: Option<i64>,
    pub prompt_uri: Option<String>,
    pub judgment_uri: Option<String>,
    pub bump: u8,
}

impl Play {
    // 8 (discriminator) + 32 (player) + 8 (bet) + 8 (house) + 8 (total) + 1 (status) + 8 (created) + 9 (judged) + 1 (bump)
    // + 4 + 100 (prompt_uri max) + 4 + 100 (judgment_uri max)
    pub const SPACE: usize = 8 + 32 + 8 + 8 + 8 + 1 + 8 + 9 + 1 + (4 + 100) + (4 + 100);
}

// Errors

#[error_code]
pub enum GameError {
    #[msg("Invalid authority")]
    InvalidAuthority,
    #[msg("Invalid bet amount")]
    InvalidBetAmount,
    #[msg("Invalid play text length")]
    InvalidPlayTextLength,
    #[msg("Arithmetic overflow")]
    ArithmeticOverflow,
    #[msg("Play already judged")]
    AlreadyJudged,
    #[msg("Insufficient treasury funds")]
    InsufficientTreasury,
}
