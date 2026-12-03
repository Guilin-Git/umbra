/** Tipos que espelham o que o núcleo em Rust envia (ver `ConnectionState` e `Snapshot`). */

export type Channel = "stable" | "ptb" | "canary";

export type ConnectionState =
  | { state: "disconnected" }
  | { state: "connecting" }
  | { state: "connected"; since: number; apps: string[] }
  | { state: "failed"; message: string };

export interface Snapshot {
  connection: ConnectionState;
  profile: { endpoint: string } | null;
  wiresockInstalled: boolean;
  discord: Channel[];
}

/** Ação em andamento disparada pela interface. */
export type Pending = "connect" | "disconnect" | "import" | "remove" | "install" | null;

export type Screen = "home" | "profile" | "diagnostics";
