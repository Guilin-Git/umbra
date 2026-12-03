import { useCallback, useEffect, useState } from "react";
import { useApi } from "../lib/api";
import { toMessage } from "../lib/format";

export function Diagnostics() {
  const api = useApi();
  const [lines, setLines] = useState<string[]>([]);
  const [message, setMessage] = useState<string | null>(null);

  const load = useCallback(async () => {
    try {
      setLines(await api.getLog());
    } catch (e) {
      setMessage(toMessage(e));
    }
  }, [api]);

  useEffect(() => {
    let cancelled = false;
    api
      .getLog()
      .then((next) => {
        if (!cancelled) setLines(next);
      })
      .catch((e: unknown) => {
        if (!cancelled) setMessage(toMessage(e));
      });
    return () => {
      cancelled = true;
    };
  }, [api]);

  const exportLog = async () => {
    try {
      const path = await api.pickLogDestination();
      if (!path) return;
      await api.exportLog(path);
      setMessage("Log salvo.");
    } catch (e) {
      setMessage(toMessage(e));
    }
  };

  return (
    <div className="mx-auto flex h-full max-w-3xl flex-col gap-4 p-8">
      <header>
        <h1 className="font-display text-3xl font-bold tracking-tight">Diagnóstico</h1>
        <p className="mt-2 text-muted">
          Chaves, endereços IP, e-mails e nomes de usuário são removidos do registro antes de
          aparecerem aqui ou serem exportados.
        </p>
      </header>

      <div className="flex gap-3">
        <button
          type="button"
          onClick={() => void load()}
          className="h-10 rounded-[10px] border border-[#3a3260] px-4 text-sm font-medium hover:bg-surface-2"
        >
          Atualizar
        </button>
        <button
          type="button"
          onClick={() => void exportLog()}
          className="h-10 rounded-[10px] bg-accent px-4 text-sm font-medium text-bg hover:brightness-110"
        >
          Exportar log
        </button>
      </div>

      {message && (
        <p role="status" className="text-sm text-muted">
          {message}
        </p>
      )}

      <pre
        aria-label="Registro de eventos"
        className="min-h-0 flex-1 overflow-auto rounded-2xl border border-line bg-surface p-4 font-mono text-xs leading-relaxed whitespace-pre-wrap"
      >
        {lines.length > 0 ? lines.join("\n") : "Nenhum evento ainda."}
      </pre>
    </div>
  );
}
