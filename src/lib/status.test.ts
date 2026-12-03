import { describe, expect, it } from "vitest";
import { describeView, deriveView, orbLabel } from "./status";

describe("deriveView", () => {
  it("follows the real connection state when nothing is pending", () => {
    expect(deriveView({ state: "disconnected" }, null)).toBe("disconnected");
    expect(deriveView({ state: "connecting" }, null)).toBe("connecting");
    expect(deriveView({ state: "connected", since: 1, apps: [] }, null)).toBe("connected");
    expect(deriveView({ state: "failed", message: "x" }, null)).toBe("failed");
  });

  it("shows progress immediately for actions the user just requested", () => {
    expect(deriveView({ state: "disconnected" }, "connect")).toBe("connecting");
    expect(deriveView({ state: "connected", since: 1, apps: [] }, "disconnect")).toBe(
      "disconnecting",
    );
  });

  it("ignores pending actions that do not change the connection", () => {
    expect(deriveView({ state: "disconnected" }, "import")).toBe("disconnected");
    expect(deriveView({ state: "disconnected" }, "remove")).toBe("disconnected");
  });
});

describe("describeView", () => {
  it("has a title and a hint for every view", () => {
    for (const view of [
      "disconnected",
      "connecting",
      "disconnecting",
      "connected",
      "failed",
    ] as const) {
      const text = describeView(view);
      expect(text.title.length).toBeGreaterThan(0);
      expect(text.subtitle.length).toBeGreaterThan(0);
    }
  });

  it("shows the failure message when there is one", () => {
    expect(describeView("failed", "WireSock não encontrado").subtitle).toBe(
      "WireSock não encontrado",
    );
    expect(describeView("failed").subtitle).toMatch(/diagnóstico/);
  });

  it("says the Discord is protected when connected", () => {
    expect(describeView("connected").title).toBe("Protegido");
  });
});

describe("orbLabel", () => {
  it("labels the button by what pressing it does", () => {
    expect(orbLabel("disconnected")).toBe("Conectar");
    expect(orbLabel("failed")).toBe("Conectar");
    expect(orbLabel("connected")).toBe("Desconectar");
    expect(orbLabel("connecting")).toBe("Conectando");
    expect(orbLabel("disconnecting")).toBe("Desconectando");
  });
});
