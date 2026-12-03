import type { Pending, Snapshot } from "../lib/types";

export interface ProfileProps {
  snapshot: Snapshot;
  pending: Pending;
  error: string | null;
  onImport: () => void;
  onRemove: () => void;
  onOpenProton: () => void;
}

export function Profile({
  snapshot,
  pending,
  error,
  onImport,
  onRemove,
  onOpenProton,
}: ProfileProps) {
  const active =
    snapshot.connection.state === "connected" || snapshot.connection.state === "connecting";
  const busy = pending !== null || active;

  return (
    <div className="mx-auto flex h-full max-w-2xl flex-col gap-6 p-8">
      <header>
        <h1 className="font-display text-3xl font-bold tracking-tight">Perfil do Proton</h1>
        <p className="mt-2 text-muted">
          O Umbra usa um arquivo WireGuard gerado na sua própria conta Proton. Ele é guardado
          criptografado neste PC e nunca é enviado a lugar nenhum.
        </p>
      </header>

      <ol className="flex flex-col gap-2 rounded-2xl border border-line bg-surface p-5 text-sm text-muted">
        <li>
          1. Entre na sua conta em{" "}
          <button
            type="button"
            onClick={onOpenProton}
            className="text-accent-soft underline underline-offset-2"
          >
            account.protonvpn.com/downloads
          </button>
          .
        </li>
        <li>
          2. Em “WireGuard configuration”, crie uma configuração (qualquer servidor) e baixe o
          .conf.
        </li>
        <li>3. Importe o arquivo aqui.</li>
      </ol>

      <section className="rounded-2xl border border-line bg-surface p-5">
        {snapshot.profile ? (
          <>
            <div className="text-xs text-muted">Perfil importado</div>
            <div className="mt-1 font-display text-xl">{snapshot.profile.endpoint}</div>
            <div className="mt-4 flex gap-3">
              <button
                type="button"
                onClick={onImport}
                disabled={busy}
                className="h-10 rounded-[10px] border border-[#3a3260] px-4 text-sm font-medium hover:bg-surface-2 disabled:opacity-50"
              >
                Trocar perfil
              </button>
              <button
                type="button"
                onClick={onRemove}
                disabled={busy}
                className="h-10 rounded-[10px] border border-danger/50 px-4 text-sm font-medium text-danger hover:bg-danger/10 disabled:opacity-50"
              >
                Remover perfil
              </button>
            </div>
            {active && (
              <p className="mt-3 text-sm text-muted">
                Desconecte antes de trocar ou remover o perfil.
              </p>
            )}
          </>
        ) : (
          <button
            type="button"
            onClick={onImport}
            disabled={busy}
            className="h-11 rounded-xl bg-accent px-5 font-medium text-bg hover:brightness-110 disabled:opacity-50"
          >
            Importar arquivo .conf
          </button>
        )}
      </section>

      {error && (
        <p role="alert" className="text-sm text-danger">
          {error}
        </p>
      )}
    </div>
  );
}
