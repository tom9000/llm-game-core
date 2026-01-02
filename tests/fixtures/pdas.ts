import { PublicKey } from "@solana/web3.js";
import BN from "bn.js";

// Program IDs used in devnet deployment.
export const GAME_CORE_PROGRAM_ID = new PublicKey(
  "AoQqLbaDRBsV9ULq1xwScgadUmsNfncNtjLk3PvfGts7"
);

// Seeds as defined in programs/game-core/src/lib.rs.
export const PDA_SEEDS = {
  gameState: (seed: string) => [Buffer.from("game_state"), Buffer.from(seed)],
  treasury: (seed: string) => [Buffer.from("treasury"), Buffer.from(seed)],
  player: (player: PublicKey) => [Buffer.from("player"), player.toBuffer()],
  play: (gameState: PublicKey, index: number) => [
    Buffer.from("play"),
    gameState.toBuffer(),
    Buffer.from(new Uint8Array(new BN(index).toArray("le", 8))),
  ],
};

export function derivePda(
  seeds: Buffer[],
  programId = GAME_CORE_PROGRAM_ID
): PublicKey {
  return PublicKey.findProgramAddressSync(seeds, programId)[0];
}
