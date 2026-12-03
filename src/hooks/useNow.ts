import { useEffect, useState } from "react";

const nowSeconds = () => Math.floor(Date.now() / 1000);

/** Hora atual em segundos Unix, atualizada a cada segundo enquanto `active`. */
export function useNow(active: boolean): number {
  const [now, setNow] = useState(nowSeconds);
  useEffect(() => {
    if (!active) return;
    const tick = () => setNow(nowSeconds());
    // Primeira atualização logo após ligar, para não ficar até 1 s defasado.
    const first = setTimeout(tick, 0);
    const id = setInterval(tick, 1000);
    return () => {
      clearTimeout(first);
      clearInterval(id);
    };
  }, [active]);
  return now;
}
