import { useCallback, useEffect, useRef, useState } from "react";
import type { Api } from "../lib/api";
import { toMessage } from "../lib/format";
import type { Pending, Snapshot } from "../lib/types";

/**
 * Mantém o estado do app em sincronia com o núcleo: consulta de tempos em tempos
 * (para notar, por exemplo, que o túnel caiu) e executa ações mostrando o progresso.
 */
export function useSnapshot(api: Api, pollMs = 2000) {
  const [snapshot, setSnapshot] = useState<Snapshot | null>(null);
  const [pending, setPending] = useState<Pending>(null);
  const [error, setError] = useState<string | null>(null);
  const pendingRef = useRef<Pending>(null);

  const refresh = useCallback(async () => {
    try {
      const next = await api.getSnapshot();
      // Durante uma ação o resultado da própria ação é mais atual que a consulta.
      if (pendingRef.current === null) setSnapshot(next);
    } catch (e) {
      setError(toMessage(e));
    }
  }, [api]);

  useEffect(() => {
    let cancelled = false;
    const poll = () => {
      api
        .getSnapshot()
        .then((next) => {
          // Durante uma ação o resultado da própria ação é mais atual que a consulta.
          if (!cancelled && pendingRef.current === null) setSnapshot(next);
        })
        .catch((e: unknown) => {
          if (!cancelled) setError(toMessage(e));
        });
    };
    poll();
    const id = setInterval(poll, pollMs);
    return () => {
      cancelled = true;
      clearInterval(id);
    };
  }, [api, pollMs]);

  const run = useCallback(
    async (kind: Exclude<Pending, null>, action: () => Promise<Snapshot>) => {
      pendingRef.current = kind;
      setPending(kind);
      setError(null);
      try {
        setSnapshot(await action());
      } catch (e) {
        setError(toMessage(e));
      } finally {
        pendingRef.current = null;
        setPending(null);
      }
      // Depois de uma falha, o núcleo tem o estado verdadeiro (por exemplo, "falhou").
      await refresh();
    },
    [refresh],
  );

  const clearError = useCallback(() => setError(null), []);

  return { snapshot, pending, error, run, refresh, clearError };
}
