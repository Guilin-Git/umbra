import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { ApiProvider } from "../lib/api";
import { fakeApi } from "../test/fakes";
import { Diagnostics } from "./Diagnostics";

function setup(api = fakeApi()) {
  render(
    <ApiProvider api={api}>
      <Diagnostics />
    </ApiProvider>,
  );
  return api;
}

describe("Diagnostics", () => {
  it("says so when there are no events", async () => {
    setup();
    expect(await screen.findByLabelText("Registro de eventos")).toHaveTextContent(
      "Nenhum evento ainda.",
    );
  });

  it("lists the events from the core", async () => {
    setup(fakeApi({ getLog: vi.fn().mockResolvedValue(["Umbra iniciado.", "Conectado."]) }));
    const log = await screen.findByLabelText("Registro de eventos");
    expect(log).toHaveTextContent("Umbra iniciado.");
    expect(log).toHaveTextContent("Conectado.");
  });

  it("reloads on demand", async () => {
    const api = setup();
    await screen.findByLabelText("Registro de eventos");
    await userEvent.click(screen.getByRole("button", { name: "Atualizar" }));
    expect(api.getLog).toHaveBeenCalledTimes(2);
  });

  it("exports to the file the user picked", async () => {
    const api = setup(fakeApi({ pickLogDestination: vi.fn().mockResolvedValue("C:/log.txt") }));
    await userEvent.click(screen.getByRole("button", { name: "Exportar log" }));
    expect(api.exportLog).toHaveBeenCalledWith("C:/log.txt");
    expect(await screen.findByText("Log salvo.")).toBeInTheDocument();
  });

  it("does nothing when the save dialog is cancelled", async () => {
    const api = setup();
    await userEvent.click(screen.getByRole("button", { name: "Exportar log" }));
    expect(api.exportLog).not.toHaveBeenCalled();
  });

  it("shows an error when exporting fails", async () => {
    setup(
      fakeApi({
        pickLogDestination: vi.fn().mockResolvedValue("C:/log.txt"),
        exportLog: vi.fn().mockRejectedValue("Não consegui salvar o log: acesso negado"),
      }),
    );
    await userEvent.click(screen.getByRole("button", { name: "Exportar log" }));
    expect(await screen.findByText(/acesso negado/)).toBeInTheDocument();
  });
});
