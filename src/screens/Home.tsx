import { useState, type ReactNode } from "react";
import { Orb } from "../components/Orb";
import { useNow } from "../hooks/useNow";
import { channelLabel, elapsedSince, formatDuration } from "../lib/format";
import { describeView, deriveView } from "../lib/status";
import type { Pending, Snapshot } from "../lib/types";

export interface HomeProps {
  snapshot: Snapshot;
  pending: Pending;
  error: string | null;
  onConnect: () => void;
  onDisconnect: () => void;
  onGoProfile: () => void;
  onInstallWireSock: () => void;
  onOpenWireSockPage: () => void;
  onOpenLicense: () => void;
}

function Notice({
  children,
  action,
  onAction,
}: {
  children: ReactNode;
  action: string;
  onAction: () => void;
}) {
  return (
    <div
      role="status"
      className="flex items-center justify-between gap-4 rounded-xl border border-warn/40 bg-warn/10 px-4 py-3 text-sm"
    >
      <span>{children}</span>
      <button
        type="button"
        onClick={onAction}
        className="shrink-0 rounded-lg border border-warn/60 px-3 py-1.5 font-medium text-warn hover:bg-warn/10"
      >
        {action}
      </button>
    </div>
  );
}

function WireSockNotice({
  installing,
  onInstall,
  onDownload,
  onOpenLicense,
}: {
  installing: boolean;
  onInstall: () => void;
  onDownload: () => void;
  onOpenLicense: () => void;
}) {
  const [asking, setAsking] = useState(false);
  const box = "rounded-xl border border-warn/40 bg-warn/10 px-4 py-3 text-sm";
  const ghost =
    "shrink-0 rounded-lg border border-warn/60 px-3 py-1.5 font-medium text-warn hover:bg-warn/10 disabled:opacity-50";

  if (installing) {
    return (
      <div role="status" className={box}>
        Instalando o WireSock… O Windows pode pedir permissão. Pode levar um minuto.
      </div>
    );
  }

  if (asking) {
    return (
      <div role="status" className={`${box} flex flex-col gap-3`}>
        <p>
          O Umbra vai instalar o <strong>WireSock Secure Connect SDK</strong>, da WireSock
          Foundation, usando o winget. O uso é gratuito apenas para fins pessoais e não comerciais.
          Ao continuar, você aceita a licença deles.
        </p>
        <div className="flex flex-wrap gap-2">
          <button
            type="button"
            onClick={() => {
              setAsking(false);
              onInstall();
            }}
            className={ghost}
          >
            Aceitar e instalar
          </button>
          <button type="button" onClick={onOpenLicense} className={ghost}>
            Ler a licença
          </button>
          <button type="button" onClick={() => setAsking(false)} className={ghost}>
            Cancelar
          </button>
        </div>
      </div>
    );
  }

  return (
    <div role="status" className={`${box} flex flex-col gap-3`}>
      <p>
        Falta o <code className="font-mono text-[13px]">wiresock-client.exe</code> do WireSock
        Secure Connect, que faz o túnel só do Discord.
      </p>
      <div className="flex flex-wrap gap-2">
        <button type="button" onClick={() => setAsking(true)} className={ghost}>
          Instalar o WireSock
        </button>
        <button type="button" onClick={onDownload} className={ghost}>
          Baixar manualmente
        </button>
      </div>
    </div>
  );
}

function Stat({ label, value }: { label: string; value: string }) {
  return (
    <div className="flex-1 rounded-xl border border-line bg-surface px-4 py-3.5">
      <div className="text-xs text-muted">{label}</div>
      <div className="mt-1 font-display text-lg">{value}</div>
    </div>
  );
}

export function Home({
  snapshot,
  pending,
  error,
  onConnect,
  onDisconnect,
  onGoProfile,
  onInstallWireSock,
  onOpenWireSockPage,
  onOpenLicense,
}: HomeProps) {
  const { connection, profile, wiresockInstalled, discord } = snapshot;
  const view = deriveView(connection, pending);
  const connected = connection.state === "connected";
  const now = useNow(connected);

  const ready = profile !== null && wiresockInstalled && discord.length > 0;
  const canPress = view === "connected" || ready;
  const failedMessage = connection.state === "failed" ? connection.message : undefined;
  const text = describeView(view, failedMessage);
  const press = view === "connected" ? onDisconnect : onConnect;

  const uptime =
    connection.state === "connected" ? formatDuration(elapsedSince(connection.since, now)) : "—";

  return (
    <div className="flex h-full gap-8 p-8">
      <section className="flex min-w-0 flex-1 flex-col gap-4">
        <div className="flex flex-col gap-2">
          {!wiresockInstalled && (
            <WireSockNotice
              installing={pending === "install"}
              onInstall={onInstallWireSock}
              onDownload={onOpenWireSockPage}
              onOpenLicense={onOpenLicense}
            />
          )}
          {!profile && (
            <Notice action="Importar perfil" onAction={onGoProfile}>
              Importe o perfil WireGuard do Proton para começar.
            </Notice>
          )}
          {discord.length === 0 && (
            <div
              role="status"
              className="rounded-xl border border-line bg-surface px-4 py-3 text-sm"
            >
              Não encontrei o Discord instalado neste PC.
            </div>
          )}
        </div>

        <div className="flex flex-1 flex-col items-center justify-center text-center">
          <Orb view={view} disabled={!canPress} onPress={press} />
          <h1 className="mt-14 font-display text-4xl font-bold tracking-tight">{text.title}</h1>
          <p className="mt-2 max-w-md text-[15px] text-muted">{text.subtitle}</p>
          {error && (
            <p role="alert" className="mt-3 max-w-md text-sm text-danger">
              {error}
            </p>
          )}
        </div>

        <div className="flex gap-3">
          <Stat label="Servidor" value={profile?.endpoint ?? "—"} />
          <Stat label="Conectado há" value={uptime} />
          <Stat
            label="Discord detectado"
            value={discord.length > 0 ? discord.map(channelLabel).join(", ") : "—"}
          />
        </div>
      </section>

      <aside className="flex w-[270px] shrink-0 flex-col gap-4">
        <div className="rounded-2xl border border-line bg-surface p-[18px]">
          <h2 className="mb-3.5 font-display text-[15px] font-medium">Quem usa o túnel</h2>
          <ul className="flex flex-col gap-3 text-sm">
            {discord.map((channel) => (
              <li key={channel} className="flex items-center gap-2.5">
                <span aria-hidden="true" className="size-7 rounded-lg bg-discord" />
                <span className="flex-1">{channelLabel(channel)}</span>
                <span
                  className={`rounded-full px-2.5 py-0.5 text-xs font-semibold ${
                    connected ? "bg-accent/20 text-accent-soft" : "bg-surface-2 text-muted"
                  }`}
                >
                  {connected ? "Túnel" : "Pronto"}
                </span>
              </li>
            ))}
            {["Navegador", "Jogos"].map((name) => (
              <li key={name} className="flex items-center gap-2.5 text-muted">
                <span aria-hidden="true" className="size-7 rounded-lg bg-line" />
                <span className="flex-1">{name}</span>
                <span className="rounded-full bg-surface-2 px-2.5 py-0.5 text-xs">Direto</span>
              </li>
            ))}
          </ul>
        </div>

        <div className="rounded-2xl border border-line bg-surface p-[18px]">
          <div className="text-xs text-muted">Servidor</div>
          <div className="mt-1.5 font-display text-lg">{profile?.endpoint ?? "Sem perfil"}</div>
          <div className="mt-0.5 text-[13px] text-muted">Proton VPN · WireGuard</div>
          <button
            type="button"
            onClick={onGoProfile}
            className="mt-3.5 h-10 w-full rounded-[10px] border border-[#3a3260] text-sm font-medium hover:bg-surface-2"
          >
            {profile ? "Trocar perfil" : "Importar perfil"}
          </button>
        </div>

        <p className="mt-auto text-[13px] text-muted">
          Todo o resto do PC continua na sua conexão normal.
        </p>
      </aside>
    </div>
  );
}
