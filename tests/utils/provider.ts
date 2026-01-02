import * as fs from "fs";
import * as anchor from "@coral-xyz/anchor";

// Shared provider helper for tests. Defaults to devnet unless overridden.
export function getProvider(): anchor.AnchorProvider {
  const url =
    process.env.ANCHOR_PROVIDER_URL ??
    process.env.SOLANA_URL ??
    "https://api.devnet.solana.com";

  const walletPath =
    process.env.ANCHOR_WALLET ?? `${process.env.HOME}/.config/solana/id.json`;

  const connection = new anchor.web3.Connection(url, "confirmed");
  const fallbackWallet = new anchor.Wallet(anchor.web3.Keypair.generate());

  try {
    const raw = fs.readFileSync(walletPath, "utf-8");
    const secret = Uint8Array.from(JSON.parse(raw));
    const kp = anchor.web3.Keypair.fromSecretKey(secret);
    const wallet = new anchor.Wallet(kp);
    return new anchor.AnchorProvider(connection, wallet, {
      preflightCommitment: "confirmed",
    });
  } catch {
    return new anchor.AnchorProvider(connection, fallbackWallet, {
      preflightCommitment: "confirmed",
    });
  }
}

export function setProvider(provider?: anchor.AnchorProvider) {
  const p = provider ?? getProvider();
  anchor.setProvider(p);
  return p;
}
