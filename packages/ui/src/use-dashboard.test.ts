import { afterEach, expect, it, vi } from "vitest";
import { cleanup, renderHook, waitFor } from "@testing-library/react";
import type { AppInfo, Snapshot } from "@blaketime/contracts";
import { applyFreshness, receivedStaleAfterMs, useDashboard } from "./use-dashboard";

afterEach(() => {
  cleanup();
  vi.useRealTimers();
});

const snapshot = {
  state: "connected",
  error: null,
  label: "node",
  network: "main",
  updatedAt: 1_000,
  chain: null,
  mempool: null,
  fees: [],
  peers: null,
} satisfies Snapshot;

it("marks a snapshot stale only after the browser stops receiving it", () => {
  const now = 1_700_000_000_000;
  expect(applyFreshness(snapshot, now, now - 5_000)?.state).toBe("connected");
  expect(applyFreshness(snapshot, now, now - receivedStaleAfterMs)?.state).toBe(
    "stale",
  );
  expect(
    applyFreshness(
      { ...snapshot, state: "disconnected" },
      now,
      now - receivedStaleAfterMs,
    )?.state,
  ).toBe("disconnected");
  expect(applyFreshness(null, now, now)).toBeNull();
});

it("drops a stale transport error once app info loads", async () => {
  let fail = true;
  const client = {
    getInfo: async () => {
      if (fail) throw new Error("offline");
      return {
        apiVersion: 2,
        version: "0.0.0",
        commit: "deadbeef",
        desktop: false,
        updatesEnabled: false,
      } satisfies AppInfo;
    },
    getSnapshot: async () => {
      throw new Error("unused");
    },
    check: async () => undefined,
  };
  const { result } = renderHook(() => useDashboard(client));
  await waitFor(() => expect(result.current.error).toBeTruthy(), {
    timeout: 3_000,
  });
  fail = false;
  await waitFor(() => expect(result.current.info?.apiVersion).toBe(2), {
    timeout: 12_000,
  });
  expect(result.current.error).toBeNull();
  expect(result.current.snapshot).toBeNull();
}, 15_000);
