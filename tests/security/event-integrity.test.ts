import { expect } from "chai";
import crypto from "crypto";

type JudgmentEvent = {
  play: string;
  player: string;
  won: boolean;
  signature: string; // HMAC over payload
};

function signEvent(secret: string, payload: Omit<JudgmentEvent, "signature">) {
  const msg = JSON.stringify(payload);
  const h = crypto.createHmac("sha256", secret).update(msg).digest("hex");
  return { ...payload, signature: h };
}

function verifyEvent(secret: string, event: JudgmentEvent) {
  const { signature, ...payload } = event;
  const msg = JSON.stringify(payload);
  const h = crypto.createHmac("sha256", secret).update(msg).digest("hex");
  if (h !== signature) throw new Error("EventTampered");
  return true;
}

// Event integrity and tamper-resistance checks (local/mocked).
describe("security/event-integrity", () => {
  const secret = "judgment-secret";
  const basePayload = { play: "play1", player: "player1", won: true };

  it("emits verifiable events for judgments", () => {
    const evt = signEvent(secret, basePayload);
    expect(verifyEvent(secret, evt)).to.be.true;
  });

  it("rejects client-supplied event tampering", () => {
    const evt = signEvent(secret, basePayload);
    const tampered = { ...evt, won: false };
    expect(() => verifyEvent(secret, tampered)).to.throw("EventTampered");
  });
});
