import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import type { AppInfo } from "@blaketime/contracts";
import { NodeSettings } from "./NodeSettings";

const info = {
  apiVersion: 1,
  version: "0.0.0",
  commit: "deadbeef",
  desktop: false,
  updatesEnabled: false,
} satisfies AppInfo;

beforeEach(() => {
  HTMLDialogElement.prototype.showModal = vi.fn();
  HTMLDialogElement.prototype.close = vi.fn();
});

afterEach(() => {
  cleanup();
  vi.useRealTimers();
});

it("re-enables settings actions when check never completes", async () => {
  vi.useFakeTimers();
  const client = {
    getInfo: async () => info,
    getSnapshot: async () => {
      throw new Error("unused");
    },
    check: () => new Promise<void>(() => undefined),
  };
  render(
    <NodeSettings
      info={info}
      snapshot={null}
      client={client}
      close={() => undefined}
      refresh={() => undefined}
      preferences={{ zone: "local", hour12: true }}
      setPreferences={() => undefined}
    />,
  );
  const findButton = (name: string) =>
    screen.getByRole("button", {
      name,
      hidden: true,
    }) as HTMLButtonElement;
  fireEvent.click(findButton("Check connection"));
  expect(findButton("Checking connection").disabled).toBe(true);
  await act(async () => {
    await vi.advanceTimersByTimeAsync(12_000);
  });
  expect(findButton("Check connection").disabled).toBe(false);
});