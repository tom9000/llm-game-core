import { expect } from "chai";

type PlayStatus = "Pending" | "Win" | "Loss";

interface Play {
  status: PlayStatus;
  bet: number;
  payout?: number;
}

function submitJudgment(play: Play, won: boolean): Play {
  if (play.status !== "Pending") throw new Error("AlreadyJudged");
  const payout = won ? play.bet * 2 : 0;
  return {
    status: won ? "Win" : "Loss",
    bet: play.bet,
    payout,
  };
}

describe("security/play-status", () => {
  it("prevents double judgment", () => {
    const play: Play = { status: "Pending", bet: 10 };
    const first = submitJudgment(play, true);
    expect(first.status).to.equal("Win");
    expect(first.payout).to.equal(20);
    expect(() => submitJudgment(first, false)).to.throw("AlreadyJudged");
  });

  it("sets loss payout to zero", () => {
    const play: Play = { status: "Pending", bet: 5 };
    const judged = submitJudgment(play, false);
    expect(judged.status).to.equal("Loss");
    expect(judged.payout).to.equal(0);
  });
});
