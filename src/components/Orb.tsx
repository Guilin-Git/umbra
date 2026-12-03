import { orbLabel, type View } from "../lib/status";
import { PowerIcon } from "./Icons";

interface OrbProps {
  view: View;
  /** Impede o clique quando não é possível conectar (falta perfil, WireSock ou Discord). */
  disabled?: boolean;
  onPress: () => void;
}

/** O botão central: um clique conecta ou desconecta. */
export function Orb({ view, disabled = false, onPress }: OrbProps) {
  const busy = view === "connecting" || view === "disconnecting";
  return (
    <button
      type="button"
      className="orb"
      data-state={view}
      data-busy={busy ? "" : undefined}
      aria-label={orbLabel(view)}
      aria-busy={busy}
      disabled={disabled || busy}
      onClick={onPress}
    >
      <PowerIcon />
    </button>
  );
}
