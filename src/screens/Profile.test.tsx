import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { connectedSnap, snap } from "../test/fakes";
import { Profile, type ProfileProps } from "./Profile";

function setup(overrides: Partial<ProfileProps> = {}) {
  const props: ProfileProps = {
    snapshot: snap({ profile: null }),
    pending: null,
    error: null,
    onImport: vi.fn(),
    onRemove: vi.fn(),
    onOpenProton: vi.fn(),
    ...overrides,
  };
  render(<Profile {...props} />);
  return props;
}

describe("Profile", () => {
  it("invites the user to import a file when there is no profile", async () => {
    const props = setup();
    await userEvent.click(screen.getByRole("button", { name: "Importar arquivo .conf" }));
    expect(props.onImport).toHaveBeenCalledTimes(1);
  });

  it("shows the imported profile and lets the user replace or remove it", async () => {
    const props = setup({ snapshot: snap() });
    expect(screen.getByText("146.70.•••.•••:51820")).toBeInTheDocument();
    await userEvent.click(screen.getByRole("button", { name: "Trocar perfil" }));
    await userEvent.click(screen.getByRole("button", { name: "Remover perfil" }));
    expect(props.onImport).toHaveBeenCalledTimes(1);
    expect(props.onRemove).toHaveBeenCalledTimes(1);
  });

  it("blocks changes while connected", () => {
    setup({ snapshot: connectedSnap() });
    expect(screen.getByRole("button", { name: "Trocar perfil" })).toBeDisabled();
    expect(screen.getByRole("button", { name: "Remover perfil" })).toBeDisabled();
    expect(screen.getByText(/Desconecte antes/)).toBeInTheDocument();
  });

  it("blocks the import button while another action runs", () => {
    setup({ pending: "import" });
    expect(screen.getByRole("button", { name: "Importar arquivo .conf" })).toBeDisabled();
  });

  it("shows import errors", () => {
    setup({ error: "Linha 3: opção desconhecida." });
    expect(screen.getByRole("alert")).toHaveTextContent("opção desconhecida");
  });

  it("opens the Proton downloads page from the instructions", async () => {
    const props = setup();
    await userEvent.click(screen.getByRole("button", { name: /account\.protonvpn\.com/ }));
    expect(props.onOpenProton).toHaveBeenCalledTimes(1);
  });
});
