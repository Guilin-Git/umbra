import { invoke } from "@tauri-apps/api/core";
import { open, save } from "@tauri-apps/plugin-dialog";
import { openUrl } from "@tauri-apps/plugin-opener";
import { createContext, useContext, type ReactNode } from "react";
import type { Snapshot } from "./types";

/** Tudo que a interface pede ao núcleo. Em testes, troca-se por uma versão falsa. */
export interface Api {
  getSnapshot(): Promise<Snapshot>;
  importProfile(path: string): Promise<Snapshot>;
  removeProfile(): Promise<Snapshot>;
  connect(): Promise<Snapshot>;
  disconnect(): Promise<Snapshot>;
  installWiresock(): Promise<Snapshot>;
  getLog(): Promise<string[]>;
  exportLog(path: string): Promise<void>;
  pickProfileFile(): Promise<string | null>;
  pickLogDestination(): Promise<string | null>;
  openUrl(url: string): Promise<void>;
}

export const tauriApi: Api = {
  getSnapshot: () => invoke<Snapshot>("get_snapshot"),
  importProfile: (path) => invoke<Snapshot>("import_profile", { path }),
  removeProfile: () => invoke<Snapshot>("remove_profile"),
  connect: () => invoke<Snapshot>("connect"),
  disconnect: () => invoke<Snapshot>("disconnect"),
  installWiresock: () => invoke<Snapshot>("install_wiresock"),
  getLog: () => invoke<string[]>("get_log"),
  exportLog: (path) => invoke<void>("export_log", { path }),
  pickProfileFile: async () => {
    const picked = await open({
      multiple: false,
      directory: false,
      filters: [{ name: "Perfil WireGuard", extensions: ["conf"] }],
    });
    return typeof picked === "string" ? picked : null;
  },
  pickLogDestination: () =>
    save({ defaultPath: "umbra-log.txt", filters: [{ name: "Texto", extensions: ["txt"] }] }),
  openUrl: (url) => openUrl(url),
};

const ApiContext = createContext<Api>(tauriApi);

export function ApiProvider({ api, children }: { api: Api; children: ReactNode }) {
  return <ApiContext.Provider value={api}>{children}</ApiContext.Provider>;
}

export function useApi(): Api {
  return useContext(ApiContext);
}

/** Página de download do WireSock Secure Connect SDK (traz o wiresock-client.exe). */
export const WIRESOCK_DOWNLOAD_URL = "https://wiresock.net/wiresock-sdk";
export const WIRESOCK_LICENSE_URL = "https://www.wiresock.net/license/wiresock_sdk_eula";
export const PROTON_WIREGUARD_URL = "https://account.protonvpn.com/downloads";
