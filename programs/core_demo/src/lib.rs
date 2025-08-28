use anchor_lang::prelude::*;
use mpl_core::{
    instructions::{CreateCollectionV1Cpi, CreateV1Cpi, CreateV1CpiAccounts, CreateCollectionV1CpiAccounts},
    types::{
        Attribute, Attributes, Royalties, RoyaltyBasisPoints, Creator, 
        PluginAuthority, PluginAuthorityPair, Plugin, 
        // Immutable metadata plugin type
        ImmutableMetadata, 
    },
    // account models with Anchor feature enabled
    accounts::{BaseCollectionV1, BaseAssetV1},
};

declare_id!("CoDeMo1111111111111111111111111111111111111");

#[program]
pub mod core_demo {
    use super::*;

    pub fn create_collection(
        ctx: Context<CreateCollectionCtx>,
        name: String,
        uri: String,
        symbol: String,
    ) -> Result<()> {
        // Minimal collection, no default plugins.
        let payer = ctx.accounts.payer.to_account_info();
        let system_program = ctx.accounts.system_program.to_account_info();

        CreateCollectionV1Cpi {
            __program: ctx.accounts.mpl_core.to_account_info(),
            accounts: CreateCollectionV1CpiAccounts {
                payer: &payer,
                collection: &ctx.accounts.collection.to_account_info(),
                update_authority: &ctx.accounts.update_authority.to_account_info(),
                // required by CPI even if unused in this minimal call
                system_program: &system_program,
            },
            // inputs: name, uri, etc.
            data: mpl_core::instructions::CreateCollectionV1InstructionArgs {
                name,
                uri,
                symbol: Some(symbol),
                // default none; could add authority/perm plugins here
                plugins: None,
            },
        }
        .invoke()?;

        Ok(())
    }

    pub fn mint_with_plugins(
        ctx: Context<MintWithPluginsCtx>,
        name: String,
        uri: String,
        seller_fee_bps: u16, // 0-10000
    ) -> Result<()> {
        let payer = ctx.accounts.payer.to_account_info();
        let system_program = ctx.accounts.system_program.to_account_info();

        // Build Royalties plugin
        let creators = vec![
            Creator {
                address: ctx.accounts.update_authority.key(),
                share: 100, // single creator with 100% share
                verified: true,
            },
        ];
        let royalties = Royalties {
            basis_points: RoyaltyBasisPoints::from(seller_fee_bps),
            creators,
            rule_set: None,
            rule_set_revision: None,
            locked: false,
        };

        // Plugins to attach:
        //  - ImmutableMetadata (prevents metadata updates)
        //  - Royalties (enforces royalty basis points + creators)
        let plugins: Vec<PluginAuthorityPair> = vec![
            PluginAuthorityPair {
                plugin: Plugin::ImmutableMetadata(ImmutableMetadata {}),
                authority: PluginAuthority::UpdateAuthority,
            },
            PluginAuthorityPair {
                plugin: Plugin::Royalties(royalties),
                authority: PluginAuthority::UpdateAuthority,
            },
        ];

        CreateV1Cpi {
            __program: ctx.accounts.mpl_core.to_account_info(),
            accounts: CreateV1CpiAccounts {
                payer: &payer,
                asset: &ctx.accounts.asset.to_account_info(),
                // authority that can sign for updates
                update_authority: &ctx.accounts.update_authority.to_account_info(),
                // owner of the asset
                owner: &ctx.accounts.owner.to_account_info(),
                // collection the asset belongs to
                collection: Some(&ctx.accounts.collection.to_account_info()),
                // required
                system_program: &system_program,
            },
            data: mpl_core::instructions::CreateV1InstructionArgs {
                name,
                uri,
                // optional symbol for assets in Core; we’ll omit in this demo
                // symbol: None,
                plugins: Some(plugins),
                // optional off-chain attributes example
                attributes: Some(Attributes {
                    attribute_list: vec![
                        Attribute { trait_type: "edition".into(), value: "genesis".into() },
                        Attribute { trait_type: "track".into(), value: "metaplex".into() },
                    ]
                }),
                // Supply etc. not needed for standard NFTs
                // ..Default::default() if available (keeping explicit for clarity)
            },
        }
        .invoke()?;

        Ok(())
    }
}

#[derive(Accounts)]
pub struct CreateCollectionCtx<'info> {
    /// CHECK: created by CPI
    #[account(mut)]
    pub payer: Signer<'info>,
    /// CHECK: new collection account PDA (created by CPI)
    #[account(mut)]
    pub collection: UncheckedAccount<'info>,
    /// Update authority of the collection
    pub update_authority: Signer<'info>,
    /// Metaplex Core program
    /// CHECK: core program id
    pub mpl_core: UncheckedAccount<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct MintWithPluginsCtx<'info> {
    /// CHECK: pays rent
    #[account(mut)]
    pub payer: Signer<'info>,
    /// CHECK: new asset account PDA (created by CPI)
    #[account(mut)]
    pub asset: UncheckedAccount<'info>,
    /// The owner of the asset
    /// CHECK: can be payer or another wallet
    pub owner: UncheckedAccount<'info>,
    /// The collection to attach to
    pub collection: Account<'info, BaseCollectionV1>,
    /// Authority that can update (and provides plugin authority context)
    pub update_authority: Signer<'info>,
    /// Metaplex Core program
    /// CHECK:
    pub mpl_core: UncheckedAccount<'info>,
    pub system_program: Program<'info, System>,
}
