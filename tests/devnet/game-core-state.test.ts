import { expect } from "chai";
import * as anchor from "@coral-xyz/anchor";
import { getProvider, setProvider } from "../utils/provider";
import { GAME_CORE_PROGRAM_ID } from "../fixtures/pdas";

// Deterministic devnet check: ensure game_state/treasury PDAs exist and are owned by the program.
describe("devnet/game-core-state", () => {
  const KNOWN_GAME_STATE =
    process.env.GAME_STATE_PDA ??
    "vH9vMyBanqBXbSXkgtxwthMLkjfxBGerGxE4Y7DYSpj";
  const KNOWN_TREASURY =
    process.env.TREASURY_PDA ??
    "5bAw6c71me1SjvBFEaoR4arktWirFHs59hyKuMR5MhUh";

  it("game_state and treasury PDAs exist and are owned by the program", async function () {
    this.timeout(60000);

    const provider = setProvider(getProvider());
    const connection = provider.connection;
    const programId = new anchor.web3.PublicKey(GAME_CORE_PROGRAM_ID);

    const gameStatePda = new anchor.web3.PublicKey(KNOWN_GAME_STATE);
    const treasuryPda = new anchor.web3.PublicKey(KNOWN_TREASURY);

    const gameAccount = await connection.getAccountInfo(gameStatePda);
    const treasuryAccount = await connection.getAccountInfo(treasuryPda);

    expect(gameAccount, "game_state PDA missing on devnet").to.exist;
    expect(treasuryAccount, "treasury PDA missing on devnet").to.exist;

    expect(gameAccount!.owner.equals(programId)).to.be.true;
    expect(treasuryAccount!.owner.equals(programId)).to.be.true;
    expect(gameAccount!.data.length).to.be.greaterThan(0);
    expect(treasuryAccount!.data.length).to.be.greaterThan(0);
  });
});
