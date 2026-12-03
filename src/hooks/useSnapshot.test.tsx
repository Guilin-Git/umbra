import { act, renderHook } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { connectedSnap, fakeApi, READY } from "../test/fakes";
import { useSnapshot } from "./useSnapshot";

beforeEach(() => {
  vi.useFakeTimers();
});
afterEach(() => {
  vi.useRealTimers();
});

describe("useSnapshot", () => {
  it("loads the state on mount and keeps polling", async () => {
    const api = fakeApi();
    const { result } = renderHook(() => useSnapshot(api, 1000));
    await act(async () => {});
    expect(result.current.snapshot).toEqual(READY);
    expect(api.getSnapshot).toHaveBeenCalledTimes(1);

    await act(async () => {
      await vi.advanceTimersByTimeAsync(3000);
    });
    expect(api.getSnapshot).toHaveBeenCalledTimes(4);
  });

  it("stops polling after unmount", async () => {
    const api = fakeApi();
    const { unmount } = renderHook(() => useSnapshot(api, 1000));
    await act(async () => {});
    unmount();
    await act(async () => {
      await vi.advanceTimersByTimeAsync(5000);
    });
    expect(api.getSnapshot).toHaveBeenCalledTimes(1);
  });

  it("reports progress while an action runs and applies its result", async () => {
    let finish!: (s: typeof READY) => void;
    const api = fakeApi();
    const { result } = renderHook(() => useSnapshot(api, 60_000));
    await act(async () => {});

    let promise!: Promise<void>;
    act(() => {
      promise = result.current.run("connect", () => new Promise((resolve) => (finish = resolve)));
    });
    expect(result.current.pending).toBe("connect");

    await act(async () => {
      finish(connectedSnap());
      await promise;
    });
    expect(result.current.pending).toBeNull();
    expect(result.current.error).toBeNull();
  });

  it("keeps the error message when an action fails", async () => {
    const api = fakeApi();
    const { result } = renderHook(() => useSnapshot(api, 60_000));
    await act(async () => {});

    await act(async () => {
      await result.current.run("connect", () => Promise.reject("sem perfil"));
    });
    expect(result.current.error).toBe("sem perfil");
    expect(result.current.pending).toBeNull();

    act(() => result.current.clearError());
    expect(result.current.error).toBeNull();
  });

  it("does not let a background poll overwrite an action in progress", async () => {
    const api = fakeApi();
    const { result } = renderHook(() => useSnapshot(api, 1000));
    await act(async () => {});

    let finish!: (s: typeof READY) => void;
    let promise!: Promise<void>;
    act(() => {
      promise = result.current.run("connect", () => new Promise((r) => (finish = r)));
    });
    (api.getSnapshot as ReturnType<typeof vi.fn>).mockResolvedValue({
      ...READY,
      profile: null,
    });
    await act(async () => {
      await vi.advanceTimersByTimeAsync(1000);
    });
    expect(result.current.snapshot?.profile).not.toBeNull();

    await act(async () => {
      finish(connectedSnap());
      await promise;
    });
  });
});
