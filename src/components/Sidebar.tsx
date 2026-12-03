import type { ReactNode } from "react";
import type { Screen } from "../lib/types";
import { HomeIcon, KeyIcon, TerminalIcon } from "./Icons";

const ITEMS: { screen: Screen; label: string; icon: ReactNode }[] = [
  { screen: "home", label: "Início", icon: <HomeIcon /> },
  { screen: "profile", label: "Perfil do Proton", icon: <KeyIcon /> },
  { screen: "diagnostics", label: "Diagnóstico", icon: <TerminalIcon /> },
];

export function Sidebar({ current, onSelect }: { current: Screen; onSelect: (s: Screen) => void }) {
  return (
    <nav
      aria-label="Principal"
      className="flex w-[76px] shrink-0 flex-col items-center gap-2 border-r border-line py-4"
    >
      <div
        aria-hidden="true"
        className="mb-4 size-7 rounded-full bg-[radial-gradient(circle_at_35%_30%,#b9a8ff,#6d4aff_60%,#3b2a99)]"
      />
      {ITEMS.map(({ screen, label, icon }) => {
        const active = screen === current;
        return (
          <button
            key={screen}
            type="button"
            aria-label={label}
            title={label}
            aria-current={active ? "page" : undefined}
            onClick={() => onSelect(screen)}
            className={`grid size-12 place-items-center rounded-xl transition-colors focus-visible:outline-2 focus-visible:outline-accent-soft ${
              active ? "bg-surface-2 text-accent-soft" : "text-muted hover:bg-surface"
            }`}
          >
            {icon}
          </button>
        );
      })}
    </nav>
  );
}
