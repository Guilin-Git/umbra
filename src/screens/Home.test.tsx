import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";
import { connectedSnap, snap } from "../test/fakes";
import { Home, type HomeProps } from "./Home";

function setup(overrides: Partial<HomeProps> = {}) {
  const props: HomeProps = {
    snapshot: snap(),
    pending: null,
    error: null,
    onConnect: vi.fn(),
    onDisconnect: vi.fn(),
    onGoProfile: vi.fn(),
    onInstallWireSock: vi.fn(),
    onOpenWireSockPage: vi.fn(),
    onOpenLicense: vi.fn(),
    ...overrides,
  };
  render(<Home {...props} />);
  return props;
}

afterEach(() => {
  vi.useRealTimers();
});

describe("Home", () => {
  it("connects with one click when everything is ready", async () => {
    const props = setup();
    expect(screen.getByRole("heading", { name: "Desconectado" })).toBeInTheDocument();
    await userEvent.click(screen.getByRole("button", { name: "Conectar" }));
    expect(props.onConnect).toHaveBeenCalledTimes(1);
  });

  it("shows protection, tunnel badge and uptime when connected", async () => {
    vi.useFakeTimers();
    vi.setSystemTime(new Date(1_700_000_000_000));
    const props = setup({ snapshot: connectedSnap(1_700_000_000 - 3661) });
    expect(screen.getByRole("heading", { name: "Protegido" })).toBeInTheDocument();
    expect(screen.getByText("01:01:01")).toBeInTheDocument();
    expect(screen.getByText("Túnel")).toBeInTheDocument();

    screen.getByRole("button", { name: "Desconectar" }).click();
    expect(props.onDisconnect).toHaveBeenCalledTimes(1);
  });

  it("explains that other apps stay on the normal connection", () => {
    setup();
    expect(screen.getByText("Navegador")).toBeInTheDocument();
    expect(screen.getByText("Jogos")).toBeInTheDocument();
    expect(screen.getAllByText("Direto")).toHaveLength(2);
  });

  it("asks for a profile and blocks the button when there is none", async () => {
    const props = setup({ snapshot: snap({ profile: null }) });
    expect(screen.getByRole("button", { name: "Conectar" })).toBeDisabled();
    const notice = screen.getAllByRole("status")[0]!;
    await userEvent.click(within(notice).getByRole("button", { name: "Importar perfil" }));
    expect(props.onGoProfile).toHaveBeenCalledTimes(1);
  });

  it("offers to install WireSock and keeps the button blocked while it is missing", () => {
    setup({ snapshot: snap({ wiresockInstalled: false }) });
    expect(screen.getByText("wiresock-client.exe")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Conectar" })).toBeDisabled();
    expect(screen.getByRole("button", { name: "Instalar o WireSock" })).toBeEnabled();
  });

  it("asks for consent before installing and only then installs", async () => {
    const props = setup({ snapshot: snap({ wiresockInstalled: false }) });
    await userEvent.click(screen.getByRole("button", { name: "Instalar o WireSock" }));
    expect(props.onInstallWireSock).not.toHaveBeenCalled();
    expect(screen.getByText(/uso é gratuito apenas para fins pessoais/)).toBeInTheDocument();

    await userEvent.click(screen.getByRole("button", { name: "Aceitar e instalar" }));
    expect(props.onInstallWireSock).toHaveBeenCalledTimes(1);
  });

  it("lets the user read the license or cancel without installing", async () => {
    const props = setup({ snapshot: snap({ wiresockInstalled: false }) });
    await userEvent.click(screen.getByRole("button", { name: "Instalar o WireSock" }));
    await userEvent.click(screen.getByRole("button", { name: "Ler a licença" }));
    expect(props.onOpenLicense).toHaveBeenCalledTimes(1);

    await userEvent.click(screen.getByRole("button", { name: "Cancelar" }));
    expect(screen.getByRole("button", { name: "Instalar o WireSock" })).toBeInTheDocument();
    expect(props.onInstallWireSock).not.toHaveBeenCalled();
  });

  it("keeps a manual download as a fallback", async () => {
    const props = setup({ snapshot: snap({ wiresockInstalled: false }) });
    await userEvent.click(screen.getByRole("button", { name: "Baixar manualmente" }));
    expect(props.onOpenWireSockPage).toHaveBeenCalledTimes(1);
  });

  it("shows progress while WireSock installs and hides the buttons", () => {
    setup({ snapshot: snap({ wiresockInstalled: false }), pending: "install" });
    expect(screen.getByText(/Instalando o WireSock/)).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Instalar o WireSock" })).not.toBeInTheDocument();
  });

  it("warns when Discord is not installed", () => {
    setup({ snapshot: snap({ discord: [] }) });
    expect(screen.getByText(/Não encontrei o Discord/)).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Conectar" })).toBeDisabled();
  });

  it("shows the failure reason and allows another attempt", () => {
    setup({
      snapshot: snap({
        connection: { state: "failed", message: "O WireSock não foi encontrado." },
      }),
    });
    expect(screen.getByRole("heading", { name: "Falha na conexão" })).toBeInTheDocument();
    expect(screen.getByText("O WireSock não foi encontrado.")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Conectar" })).toBeEnabled();
  });

  it("shows progress right away while connecting", () => {
    setup({ pending: "connect" });
    expect(screen.getByRole("heading", { name: "Conectando…" })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Conectando" })).toBeDisabled();
  });

  it("shows errors from the last action", () => {
    setup({ error: "Importe um perfil do Proton antes de conectar." });
    expect(screen.getByRole("alert")).toHaveTextContent("Importe um perfil do Proton");
  });

  it("shows the masked server address and the detected Discord versions", () => {
    setup({ snapshot: snap({ discord: ["stable", "ptb"] }) });
    expect(screen.getAllByText("146.70.•••.•••:51820").length).toBeGreaterThan(0);
    expect(screen.getByText("Discord, Discord PTB")).toBeInTheDocument();
  });
});
