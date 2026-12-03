import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import App from "./App";
import { ApiProvider, WIRESOCK_DOWNLOAD_URL } from "./lib/api";
import { connectedSnap, fakeApi, READY, snap, statefulApi } from "./test/fakes";

function setup(api = fakeApi()) {
  render(
    <ApiProvider api={api}>
      <App />
    </ApiProvider>,
  );
  return api;
}

describe("App", () => {
  it("shows a loading state and then the home screen", async () => {
    setup();
    expect(screen.getByText("Carregando…")).toBeInTheDocument();
    expect(await screen.findByRole("heading", { name: "Desconectado" })).toBeInTheDocument();
  });

  it("connects and shows the protected state", async () => {
    const api = setup(statefulApi(READY));
    await userEvent.click(await screen.findByRole("button", { name: "Conectar" }));
    expect(api.connect).toHaveBeenCalledTimes(1);
    expect(await screen.findByRole("heading", { name: "Protegido" })).toBeInTheDocument();
  });

  it("disconnects from the protected state", async () => {
    const api = setup(statefulApi(connectedSnap()));
    await userEvent.click(await screen.findByRole("button", { name: "Desconectar" }));
    expect(api.disconnect).toHaveBeenCalledTimes(1);
    expect(await screen.findByRole("heading", { name: "Desconectado" })).toBeInTheDocument();
  });

  it("shows the reason when connecting fails", async () => {
    setup(
      fakeApi({
        connect: vi.fn().mockRejectedValue("O WireSock Secure Connect não foi encontrado."),
      }),
    );
    await userEvent.click(await screen.findByRole("button", { name: "Conectar" }));
    expect(await screen.findByRole("alert")).toHaveTextContent(
      "WireSock Secure Connect não foi encontrado",
    );
  });

  it("opens the WireSock download page when it is missing", async () => {
    const api = setup(
      fakeApi({ getSnapshot: vi.fn().mockResolvedValue(snap({ wiresockInstalled: false })) }),
    );
    await userEvent.click(await screen.findByRole("button", { name: "Baixar o WireSock" }));
    expect(api.openUrl).toHaveBeenCalledWith(WIRESOCK_DOWNLOAD_URL);
  });

  it("navigates with the sidebar and marks the current screen", async () => {
    setup();
    await screen.findByRole("heading", { name: "Desconectado" });
    expect(screen.getByRole("button", { name: "Início" })).toHaveAttribute("aria-current", "page");

    await userEvent.click(screen.getByRole("button", { name: "Perfil do Proton" }));
    expect(screen.getByRole("heading", { name: "Perfil do Proton" })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Perfil do Proton" })).toHaveAttribute(
      "aria-current",
      "page",
    );

    await userEvent.click(screen.getByRole("button", { name: "Diagnóstico" }));
    expect(screen.getByRole("heading", { name: "Diagnóstico" })).toBeInTheDocument();
  });

  it("imports the .conf file the user picks", async () => {
    const api = setup(
      statefulApi(snap({ profile: null }), {
        pickProfileFile: vi.fn().mockResolvedValue("C:/Downloads/proton.conf"),
      }),
    );
    await screen.findByRole("heading", { name: "Desconectado" });
    await userEvent.click(screen.getByRole("button", { name: "Perfil do Proton" }));
    await userEvent.click(screen.getByRole("button", { name: "Importar arquivo .conf" }));
    expect(api.importProfile).toHaveBeenCalledWith("C:/Downloads/proton.conf");
    expect(await screen.findByText("10.0.•••.•••:51820")).toBeInTheDocument();
  });

  it("does not import anything when the file dialog is cancelled", async () => {
    const api = setup(fakeApi({ getSnapshot: vi.fn().mockResolvedValue(snap({ profile: null })) }));
    await screen.findByRole("heading", { name: "Desconectado" });
    await userEvent.click(screen.getByRole("button", { name: "Perfil do Proton" }));
    await userEvent.click(screen.getByRole("button", { name: "Importar arquivo .conf" }));
    expect(api.importProfile).not.toHaveBeenCalled();
  });

  it("shows why an import was rejected", async () => {
    setup(
      fakeApi({
        getSnapshot: vi.fn().mockResolvedValue(snap({ profile: null })),
        pickProfileFile: vi.fn().mockResolvedValue("C:/x.conf"),
        importProfile: vi.fn().mockRejectedValue('Linha 4: "PostUp" não é permitido.'),
      }),
    );
    await screen.findByRole("heading", { name: "Desconectado" });
    await userEvent.click(screen.getByRole("button", { name: "Perfil do Proton" }));
    await userEvent.click(screen.getByRole("button", { name: "Importar arquivo .conf" }));
    expect(await screen.findByRole("alert")).toHaveTextContent("PostUp");
  });
});
