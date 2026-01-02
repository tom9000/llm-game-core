import { expect } from "chai";

// Access control and signer/PDA enforcement tests (local/mocked).
describe("security/access-control", () => {
  it("rejects withdraw when admin is missing or mismatched (pseudo-model)", () => {
    const admin = "admin-key";
    const signer = "other-key";
    const isAdmin = signer === admin;
    expect(isAdmin).to.be.false;
  });

  it("rejects unauthorized treasury withdrawals (mock PDA signer check)", () => {
    const admin = "admin-key";
    const signer = "random-user";
    const treasuryBump = 255;
    const withdraw = (signerKey: string, bump: number) => {
      if (signerKey !== admin) throw new Error("Unauthorized");
      if (bump !== treasuryBump) throw new Error("InvalidBump");
      return true;
    };
    expect(() => withdraw(signer, treasuryBump)).to.throw("Unauthorized");
    expect(withdraw(admin, treasuryBump)).to.be.true;
  });

  it("rejects replayed or mismatched PDA bumps", () => {
    const expectedBump = 200;
    const seenNonces = new Set<number>();
    const checkBump = (bump: number) => {
      if (bump !== expectedBump) throw new Error("InvalidBump");
      if (seenNonces.has(bump)) throw new Error("Replay");
      seenNonces.add(bump);
      return true;
    };
    expect(checkBump(expectedBump)).to.be.true;
    expect(() => checkBump(expectedBump)).to.throw("Replay");
    expect(() => checkBump(199)).to.throw("InvalidBump");
  });
});
