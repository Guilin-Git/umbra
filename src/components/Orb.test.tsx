import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { Orb } from "./Orb";

describe("Orb", () => {
  it("offers to connect when disconnected and calls onPress on click", async () => {
    const onPress = vi.fn();
    render(<Orb view="disconnected" onPress={onPress} />);
    await userEvent.click(screen.getByRole("button", { name: "Conectar" }));
    expect(onPress).toHaveBeenCalledTimes(1);
  });

  it("offers to disconnect when connected", () => {
    render(<Orb view="connected" onPress={() => {}} />);
    const button = screen.getByRole("button", { name: "Desconectar" });
    expect(button).toBeEnabled();
    expect(button).toHaveAttribute("data-state", "connected");
  });

  it("is disabled and marked busy while working", async () => {
    const onPress = vi.fn();
    for (const view of ["connecting", "disconnecting"] as const) {
      const { unmount } = render(<Orb view={view} onPress={onPress} />);
      const button = screen.getByRole("button");
      expect(button).toBeDisabled();
      expect(button).toHaveAttribute("aria-busy", "true");
      await userEvent.click(button);
      unmount();
    }
    expect(onPress).not.toHaveBeenCalled();
  });

  it("can be disabled from outside, e.g. when there is no profile", async () => {
    const onPress = vi.fn();
    render(<Orb view="disconnected" disabled onPress={onPress} />);
    const button = screen.getByRole("button", { name: "Conectar" });
    expect(button).toBeDisabled();
    await userEvent.click(button);
    expect(onPress).not.toHaveBeenCalled();
  });

  it("lets the user retry after a failure", () => {
    render(<Orb view="failed" onPress={() => {}} />);
    expect(screen.getByRole("button", { name: "Conectar" })).toBeEnabled();
  });
});
