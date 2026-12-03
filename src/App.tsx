import { useState } from "react";
import { Sidebar } from "./components/Sidebar";
import { useSnapshot } from "./hooks/useSnapshot";
import {
  PROTON_WIREGUARD_URL,
  WIRESOCK_DOWNLOAD_URL,
  WIRESOCK_LICENSE_URL,
  useApi,
} from "./lib/api";
import { toMessage } from "./lib/format";
import type { Screen } from "./lib/types";
import { Diagnostics } from "./screens/Diagnostics";
import { Home } from "./screens/Home";
import { Profile } from "./screens/Profile";

export default function App() {
  const api = useApi();
  const { snapshot, pending, error, run, clearError } = useSnapshot(api);
  const [screen, setScreen] = useState<Screen>("home");
  const [localError, setLocalError] = useState<string | null>(null);

  const select = (next: Screen) => {
    clearError();
    setLocalError(null);
    setScreen(next);
  };

  const importProfile = async () => {
    setLocalError(null);
    try {
      const path = await api.pickProfileFile();
      if (path) await run("import", () => api.importProfile(path));
    } catch (e) {
      setLocalError(toMessage(e));
    }
  };

  const openUrl = (url: string) => {
    api.openUrl(url).catch((e) => setLocalError(toMessage(e)));
  };

  const shownError = error ?? localError;

  return (
    <div className="flex h-full bg-bg text-ink">
      <Sidebar current={screen} onSelect={select} />
      <main className="min-w-0 flex-1 overflow-auto">
        {snapshot === null ? (
          <p role="status" className="p-8 text-muted">
            Carregando…
          </p>
        ) : screen === "home" ? (
          <Home
            snapshot={snapshot}
            pending={pending}
            error={shownError}
            onConnect={() => void run("connect", api.connect)}
            onDisconnect={() => void run("disconnect", api.disconnect)}
            onGoProfile={() => select("profile")}
            onInstallWireSock={() => void run("install", api.installWiresock)}
            onOpenWireSockPage={() => openUrl(WIRESOCK_DOWNLOAD_URL)}
            onOpenLicense={() => openUrl(WIRESOCK_LICENSE_URL)}
          />
        ) : screen === "profile" ? (
          <Profile
            snapshot={snapshot}
            pending={pending}
            error={shownError}
            onImport={() => void importProfile()}
            onRemove={() => void run("remove", api.removeProfile)}
            onOpenProton={() => openUrl(PROTON_WIREGUARD_URL)}
          />
        ) : (
          <Diagnostics />
        )}
      </main>
    </div>
  );
}
