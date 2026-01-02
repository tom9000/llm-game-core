import { expect } from "chai";
import { PublicKey } from "@solana/web3.js";
import { derivePda, PDA_SEEDS, GAME_CORE_PROGRAM_ID } from "../fixtures/pdas";

// Simple deterministic PDA checks against seed scheme in game-core.
describe("security/pda-derivation", () => {
  const seed = "default-seed";
  const player = PublicKey.unique();

  it("derives PDAs with expected seeds", () => {
    const gameStatePda = derivePda(PDA_SEEDS.gameState(seed));
    const treasuryPda = derivePda(PDA_SEEDS.treasury(seed));
    const playerPda = derivePda(PDA_SEEDS.player(player));
    const playPda = derivePda(PDA_SEEDS.play(gameStatePda, 0));
    const playPdaNext = derivePda(PDA_SEEDS.play(gameStatePda, 1));

    // Self-consistency checks: no collisions and valid pubkeys.
    expect(gameStatePda.equals(treasuryPda)).to.be.false;
    expect(playerPda.equals(treasuryPda)).to.be.false;
    expect(gameStatePda).to.be.instanceOf(PublicKey);
    expect(playPda.equals(playPdaNext)).to.be.false;
  });

  it("changes PDA when seed changes (prevents reuse)", () => {
    const seedA = derivePda(PDA_SEEDS.gameState("A"));
    const seedB = derivePda(PDA_SEEDS.gameState("B"));
    expect(seedA.equals(seedB)).to.be.false;
  });
});
