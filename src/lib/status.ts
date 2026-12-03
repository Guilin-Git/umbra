import type { ConnectionState, Pending } from "./types";

export type View = "disconnected" | "connecting" | "disconnecting" | "connected" | "failed";

/** Combina o estado real (vindo do núcleo) com a ação que a interface acabou de pedir. */
export function deriveView(connection: ConnectionState, pending: Pending): View {
  if (pending === "connect") return "connecting";
  if (pending === "disconnect") return "disconnecting";
  switch (connection.state) {
    case "connecting":
      return "connecting";
    case "connected":
      return "connected";
    case "failed":
      return "failed";
    case "disconnected":
      return "disconnected";
  }
}

export function describeView(
  view: View,
  failedMessage?: string,
): { title: string; subtitle: string } {
  switch (view) {
    case "disconnected":
      return { title: "Desconectado", subtitle: "Toque no botão para proteger o Discord." };
    case "connecting":
      return {
        title: "Conectando…",
        subtitle: "Leva alguns segundos. O Discord será reiniciado.",
      };
    case "disconnecting":
      return { title: "Desconectando…", subtitle: "O Discord será reiniciado." };
    case "connected":
      return { title: "Protegido", subtitle: "Só o Discord está passando pelo Proton." };
    case "failed":
      return {
        title: "Falha na conexão",
        subtitle: failedMessage || "Algo deu errado. Veja o diagnóstico.",
      };
  }
}

export function orbLabel(view: View): string {
  switch (view) {
    case "connected":
      return "Desconectar";
    case "connecting":
      return "Conectando";
    case "disconnecting":
      return "Desconectando";
    case "disconnected":
    case "failed":
      return "Conectar";
  }
}
