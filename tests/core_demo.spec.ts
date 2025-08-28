import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { PublicKey, Keypair, SystemProgram } from "@solana/web3.js";
import { expect } from "chai";

// If you prefer, you can also bring in the JS client for mpl-core.
// Using web fetch to DAS is optional; we assert via account fetches where possible.

describe("core_demo", () => {
  const provider = anchor.AnchorProvider.local();
  anchor.setProvider(provider);
  const wallet = provider.wallet as anchor.Wallet;

  const program = anchor.workspace.CoreDemo as Program;

  // Metaplex Core program ID (mainnet/testnet/localnet is the same)
  const MPL_CORE_PROGRAM_ID = new PublicKey(
    "CoREENxT6tW1HoK8ypY1SxRMZTcVPm7R94rH4PZNhX7d"
  );

  // For simplicity, we randomize keys and let CPI create accounts
  const collection = Keypair.generate();
  const asset = Keypair.generate();
  const owner = wallet.publicKey; // asset owner

  it("creates collection", async () => {
    const name = "Codigo DevQuest Collection";
    const uri = "https://example.com/collection.json";
    const symbol = "CGO";

    await program.methods
      .createCollection(name, uri, symbol)
      .accounts({
        payer: wallet.publicKey,
        collection: collection.publicKey,
        updateAuthority: wallet.publicKey,
        mplCore: MPL_CORE_PROGRAM_ID,
        systemProgram: SystemProgram.programId,
      })
      .signers([collection]) // account created via CPI; keep signer to satisfy account metas
      .rpc();

    // If desired, fetch via Anchor account type (BaseCollectionV1) when exposed.
    // For a smoke test, we just ensure the account now exists.
    const info = await provider.connection.getAccountInfo(collection.publicKey);
    expect(info).to.not.be.null;
  });

  it("mints asset with ImmutableMetadata + Royalties plugins", async () => {
    const name = "Genesis #1";
    const uri = "https://example.com/asset.json";
    const sellerFeeBps = 500; // 5%

    await program.methods
      .mintWithPlugins(name, uri, sellerFeeBps)
      .accounts({
        payer: wallet.publicKey,
        asset: asset.publicKey,
        owner,
        collection: collection.publicKey,
        updateAuthority: wallet.publicKey,
        mplCore: MPL_CORE_PROGRAM_ID,
        systemProgram: SystemProgram.programId,
      })
      .signers([asset])
      .rpc();

    const assetInfo = await provider.connection.getAccountInfo(asset.publicKey);
    expect(assetInfo).to.not.be.null;

    // (Optional) If you wire mpl-core JS client, deserialize and assert plugin list contains
    // ImmutableMetadata & Royalties with expected basis points and creator = wallet.
  });
});
