import { motion } from "framer-motion";
import {
  Code2,
  Gamepad2,
  Headphones,
  SlidersHorizontal,
} from "lucide-react";
import { getAccentPalette } from "../lib/accent";
import type { ModeConfig } from "../types";

interface ModeCardProps {
  mode: ModeConfig;
  isActive: boolean;
  isLoading: boolean;
  isDisabled: boolean;
  onSelect: (modeId: string) => void;
  onEdit: (modeId: string) => void;
}

function ModeIcon({ modeId, className }: { modeId: string; className?: string }) {
  const key = modeId.toLowerCase();
  if (key.includes("gam")) {
    return <Gamepad2 className={className} strokeWidth={1.75} />;
  }
  if (key.includes("dev") || key.includes("focus") || key.includes("work")) {
    return <Code2 className={className} strokeWidth={1.75} />;
  }
  if (key.includes("chill") || key.includes("media") || key.includes("music")) {
    return <Headphones className={className} strokeWidth={1.75} />;
  }
  return <SlidersHorizontal className={className} strokeWidth={1.75} />;
}

export function ModeCard({
  mode,
  isActive,
  isLoading,
  isDisabled,
  onSelect,
  onEdit,
}: ModeCardProps) {
  const palette = getAccentPalette(mode.accent);

  return (
    <motion.div
      whileTap={{ scale: isDisabled ? 1 : 0.985 }}
      transition={{ duration: 0.14, ease: "easeOut" }}
      className={`group relative w-full rounded-[14px] border transition-all duration-200 ${
        isActive
          ? `${palette.activeBg} ${palette.activeBorder} ${palette.activeGlow}`
          : "bg-white/[0.028] border-white/[0.07] hover:bg-white/[0.055] hover:border-white/[0.13]"
      } ${isDisabled && !isLoading ? "opacity-60" : "opacity-100"}`}
    >
      <button
        type="button"
        onClick={() => onSelect(mode.id)}
        disabled={isDisabled}
        className="w-full text-left px-3.5 py-3.5 pr-10 cursor-pointer disabled:cursor-default"
      >
        <div className="flex items-start gap-3">
          <div
            className={`h-9 w-9 rounded-[10px] flex items-center justify-center shrink-0 transition-all duration-200 ${
              isActive
                ? palette.iconBg
                : "bg-white/[0.05] text-zinc-400 ring-1 ring-white/[0.07] group-hover:text-zinc-200"
            }`}
          >
            {isLoading ? (
              <span
                className={`h-4 w-4 rounded-full border-[1.75px] animate-spin ${palette.spinner}`}
              />
            ) : (
              <ModeIcon modeId={mode.id} className="h-[18px] w-[18px]" />
            )}
          </div>

          <div className="min-w-0 flex-1">
            <div className="flex items-center gap-2">
              <h2
                className={`text-[13.5px] font-semibold tracking-[-0.01em] truncate ${
                  isActive ? "text-white" : "text-zinc-200 group-hover:text-white"
                }`}
              >
                {mode.name}
              </h2>
              {isActive && !isLoading && (
                <span
                  className={`shrink-0 text-[9.5px] font-medium px-1.5 py-0.5 rounded-full border ${palette.badge}`}
                >
                  Active
                </span>
              )}
              {isLoading && (
                <span className="shrink-0 text-[10px] font-medium text-zinc-400">
                  Applying…
                </span>
              )}
            </div>
            <p className="mt-1 text-[11px] leading-[1.35] text-zinc-400 line-clamp-1">
              {mode.subtitle}
            </p>
            <div className="mt-1.5 flex items-center gap-2 text-[10px] text-zinc-500 tabular-nums">
              <span>{mode.launch_apps.length} open</span>
              <span>·</span>
              <span>{mode.kill_processes.length} close</span>
            </div>
          </div>
        </div>
      </button>

      <button
        type="button"
        onClick={(e) => {
          e.stopPropagation();
          onEdit(mode.id);
        }}
        disabled={isDisabled}
        title={`Configure ${mode.name}`}
        aria-label={`Configure ${mode.name}`}
        className="absolute top-3 right-2.5 h-7 w-7 rounded-lg flex items-center justify-center text-zinc-500 hover:text-zinc-100 hover:bg-white/[0.1] opacity-70 group-hover:opacity-100 transition-all cursor-pointer disabled:opacity-30"
      >
        <SlidersHorizontal className="h-3.5 w-3.5" strokeWidth={1.75} />
      </button>
    </motion.div>
  );
}
