import { expect } from "chai";

// Simple guard-rail unit tests (pure JS).
describe("security/input-sanitization", () => {
  const maxTextLen = 500;

  function isValidText(s: string): boolean {
    // Reject control characters and enforce byte-length == char-length for simplicity.
    if (/[\r\n\t\0]/.test(s)) return false;
    return Buffer.from(s, "utf8").length === s.length && s.length <= maxTextLen;
  }

  function validateBet(nominal: number, min: number, max: number): boolean {
    if (!Number.isSafeInteger(nominal)) return false;
    return nominal >= min && nominal <= max;
  }

  function calculateHouseEdge(bet: number, bps: number): number {
    const product = BigInt(bet) * BigInt(bps);
    return Number(product / 10000n);
  }

  it("enforces text length and UTF-8 constraints", () => {
    const ok = "a".repeat(maxTextLen);
    const tooLong = "a".repeat(maxTextLen + 1);
    expect(isValidText(ok)).to.be.true;
    expect(isValidText(tooLong)).to.be.false;
    expect(isValidText("hello\n")).to.be.false; // control char
  });

  it("enforces bet bounds and prevents overflow", () => {
    const min = 1;
    const max = 1_000_000_000;
    expect(validateBet(1, min, max)).to.be.true;
    expect(validateBet(0, min, max)).to.be.false;
    expect(validateBet(max + 1, min, max)).to.be.false;
    expect(validateBet(Number.MAX_SAFE_INTEGER + 1, min, max)).to.be.false; // unsafe int
  });

  it("computes house edge without overflow and scales correctly", () => {
    expect(calculateHouseEdge(100, 500)).to.equal(5); // 5%
    expect(calculateHouseEdge(1_000_000_000, 250)).to.equal(25_000_000); // 2.5%
  });
});
