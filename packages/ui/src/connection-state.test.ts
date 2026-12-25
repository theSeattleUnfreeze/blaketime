import { describe, expect, it } from "vitest";
import type { Snapshot } from "@blaketime/contracts";
import { headerConnectionState } from "./connection-state";
import { receivedStaleAfterMs } from "./use-dashboard";

function snapshot(
  state: Snapshot["state"],
  error: Snapshot["error"] = null,
): Snapshot {
  return {
    state,
    error,
    label: "test",
    network: "testnet4",
    updatedAt: 1,
    chain: null,
    mempool: null,
    peers: null,
    fees: [],
  };
}

describe("headerConnectionState", () => {
  it("shows disconnected when the node reports unreachable with stale connected state", () => {
    expect(
      headerConnectionState(
        snapshot("connected", "unreachable"),
        null,
        Date.now(),
        Date.now(),
      ),
    ).toBe("disconnected");
  });

  it("keeps connected when there is no blocking node error", () => {
    expect(
      headerConnectionState(snapshot("connected"), null, Date.now(), Date.now()),
    ).toBe("connected");
  });

  it("shows disconnected after a fetch error ages out", () => {
    const now = 100_000;
    expect(
      headerConnectionState(
        snapshot("connected"),
        "unreachable",
        now - receivedStaleAfterMs,
        now,
      ),
    ).toBe("disconnected");
  });
});