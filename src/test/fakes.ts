import { vi } from "vitest";
import type { Api } from "../lib/api";
import type { Snapshot } from "../lib/types";

export const READY: Snapshot = {
  connection: { state: "disconnected" },
  profile: { endpoint: "146.70.•••.•••:51820" },
  wiresockInstalled: true,
  discord: ["stable"],
};

export function snap(overrides: Partial<Snapshot> = {}): Snapshot {
  return { ...READY, ...overrides };
}

export function connectedSnap(since = 1_700_000_000): Snapshot {
  return snap({ connection: { state: "connected", since, apps: ["Discord.exe", "Update.exe"] } });
}

/** Api de mentira: cada função é um mock que os testes podem ajustar. */
export function fakeApi(overrides: Partial<Api> = {}): Api {
  return {
    getSnapshot: vi.fn().mockResolvedValue(READY),
    importProfile: vi.fn().mockResolvedValue(READY),
    removeProfile: vi.fn().mockResolvedValue(snap({ profile: null })),
    connect: vi.fn().mockResolvedValue(connectedSnap()),
    disconnect: vi.fn().mockResolvedValue(READY),
    installWiresock: vi.fn().mockResolvedValue(READY),
    getLog: vi.fn().mockResolvedValue([]),
    exportLog: vi.fn().mockResolvedValue(undefined),
    pickProfileFile: vi.fn().mockResolvedValue(null),
    pickLogDestination: vi.fn().mockResolvedValue(null),
    openUrl: vi.fn().mockResolvedValue(undefined),
    ...overrides,
  };
}

/**
 * Api que lembra o estado, como o núcleo real: depois de conectar, o próximo
 * `getSnapshot` também diz "conectado".
 */
export function statefulApi(initial: Snapshot, overrides: Partial<Api> = {}): Api {
  let current = initial;
  const set = (next: Snapshot) => {
    current = next;
    return Promise.resolve(next);
  };
  return fakeApi({
    getSnapshot: vi.fn(() => Promise.resolve(current)),
    connect: vi.fn(() => set(connectedSnap())),
    disconnect: vi.fn(() => set(snap({ profile: current.profile }))),
    importProfile: vi.fn(() => set(snap({ profile: { endpoint: "10.0.•••.•••:51820" } }))),
    removeProfile: vi.fn(() => set({ ...current, profile: null })),
    installWiresock: vi.fn(() => set({ ...current, wiresockInstalled: true })),
    ...overrides,
  });
}
