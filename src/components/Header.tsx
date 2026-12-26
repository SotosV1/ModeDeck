import { FileJson, X } from "lucide-react";
import type { AccentPalette } from "../lib/accent";

interface HeaderProps {
  activeAccent: AccentPalette | null;
  activeModeName: string | null;
  hotkey: string;
  onOpenConfig: () => void;
  onHide: () => void;
}

export function Header({
  activeAccent,
  activeModeName,
  hotkey,
  onOpenConfig,
  onHide,
}: HeaderProps) {
  return (
    <header
      data-tauri-drag-region
      className="flex items-center justify-between px-4 pt-3.5 pb-2.5 border-b border-white/[0.06]"
    >
      <div
        data-tauri-drag-region
        className="flex items-center gap-2.5 min-w-0"
      >
        <span
          className={`h-2 w-2 rounded-full shrink-0 transition-colors duration-300 ${
            activeAccent ? activeAccent.dot : "bg-zinc-600"
          }`}
          title={activeModeName ? `Active: ${activeModeName}` : "No active mode"}
        />
        <span
          data-tauri-drag-region
          className="text-[13px] font-semibold tracking-[-0.01em] text-zinc-100"
        >
          ModeDeck
        </span>
        <span
          data-tauri-drag-region
          className="text-[10px] font-medium text-zinc-500 tracking-wide px-1.5 py-0.5 rounded bg-white/[0.04] border border-white/[0.05] tabular-nums"
          title={`Toggle shortcut: ${hotkey}`}
        >
          {hotkey.replace("CommandOrControl", "Ctrl").replace(/\+/g, "+")}
        </span>
      </div>

      <div className="flex items-center gap-1">
        <button
          type="button"
          onClick={onOpenConfig}
          title="Open config.json in default editor"
          aria-label="Open configuration file"
          className="h-7 w-7 rounded-lg flex items-center justify-center text-zinc-400 hover:text-zinc-100 hover:bg-white/[0.08] active:scale-95 transition-all cursor-pointer"
        >
          <FileJson className="h-3.5 w-3.5" strokeWidth={1.75} />
        </button>
        <button
          type="button"
          onClick={onHide}
          title="Hide to tray"
          aria-label="Hide window"
          className="h-7 w-7 rounded-lg flex items-center justify-center text-zinc-400 hover:text-zinc-100 hover:bg-white/[0.08] active:scale-95 transition-all cursor-pointer"
        >
          <X className="h-3.5 w-3.5" strokeWidth={1.75} />
        </button>
      </div>
    </header>
  );
}
