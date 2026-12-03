import type { Channel } from "./types";

/** Formata segundos como `hh:mm:ss`. */
export function formatDuration(totalSeconds: number): string {
  const safe = Math.max(0, Math.floor(totalSeconds));
  const hours = Math.floor(safe / 3600);
  const minutes = Math.floor((safe % 3600) / 60);
  const seconds = safe % 60;
  const pad = (n: number) => String(n).padStart(2, "0");
  return `${pad(hours)}:${pad(minutes)}:${pad(seconds)}`;
}

/** Segundos decorridos desde `sinceUnix`, nunca negativo. */
export function elapsedSince(sinceUnix: number, nowUnix: number): number {
  return Math.max(0, nowUnix - sinceUnix);
}

const CHANNEL_LABELS: Record<Channel, string> = {
  stable: "Discord",
  ptb: "Discord PTB",
  canary: "Discord Canary",
};

export function channelLabel(channel: Channel): string {
  return CHANNEL_LABELS[channel];
}

/** Converte qualquer erro lançado pela chamada ao núcleo em texto para o usuário. */
export function toMessage(error: unknown): string {
  if (typeof error === "string" && error.length > 0) return error;
  if (error instanceof Error && error.message) return error.message;
  return "Algo deu errado. Veja o diagnóstico.";
}
