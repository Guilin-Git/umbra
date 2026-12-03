import { describe, expect, it } from "vitest";
import { channelLabel, elapsedSince, formatDuration, toMessage } from "./format";

describe("formatDuration", () => {
  it("formats zero", () => {
    expect(formatDuration(0)).toBe("00:00:00");
  });

  it("formats seconds, minutes and hours", () => {
    expect(formatDuration(59)).toBe("00:00:59");
    expect(formatDuration(61)).toBe("00:01:01");
    expect(formatDuration(3661)).toBe("01:01:01");
  });

  it("keeps counting past 99 hours", () => {
    expect(formatDuration(100 * 3600)).toBe("100:00:00");
  });

  it("never shows negative or fractional time", () => {
    expect(formatDuration(-5)).toBe("00:00:00");
    expect(formatDuration(59.9)).toBe("00:00:59");
  });
});

describe("elapsedSince", () => {
  it("subtracts the start time", () => {
    expect(elapsedSince(1000, 1042)).toBe(42);
  });

  it("clamps clock skew to zero", () => {
    expect(elapsedSince(1000, 990)).toBe(0);
  });
});

describe("channelLabel", () => {
  it("names every Discord channel", () => {
    expect(channelLabel("stable")).toBe("Discord");
    expect(channelLabel("ptb")).toBe("Discord PTB");
    expect(channelLabel("canary")).toBe("Discord Canary");
  });
});

describe("toMessage", () => {
  it("passes through string errors sent by the Rust core", () => {
    expect(toMessage("Importe um perfil.")).toBe("Importe um perfil.");
  });

  it("reads the message of Error objects", () => {
    expect(toMessage(new Error("boom"))).toBe("boom");
  });

  it("falls back to a generic message", () => {
    expect(toMessage(undefined)).toMatch(/Algo deu errado/);
    expect(toMessage("")).toMatch(/Algo deu errado/);
    expect(toMessage({})).toMatch(/Algo deu errado/);
  });
});
