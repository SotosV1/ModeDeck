import { BatteryCharging, RefreshCw, Sparkles } from "lucide-react";

interface QuickActionsProps {
  isReloading: boolean;
  isRestoringPower: boolean;
  isResettingDefaults: boolean;
  disabled: boolean;
  onReload: () => void;
  onRestoreBalanced: () => void;
  onResetDefaults: () => void;
}

export function QuickActions({
  isReloading,
  isRestoringPower,
  isResettingDefaults,
  disabled,
  onReload,
  onRestoreBalanced,
  onResetDefaults,
}: QuickActionsProps) {
  return (
    <div className="flex items-center gap-1.5 px-4 pt-1 pb-2.5">
      <button
        type="button"
        onClick={onResetDefaults}
        disabled={disabled || isResettingDefaults}
        title="Auto-detect installed apps and reset all 3 modes to smart defaults"
        className="flex-1 h-8 px-2 rounded-full bg-white/[0.045] hover:bg-white/[0.09] border border-white/[0.08] text-[10.5px] font-medium text-zinc-300 hover:text-zinc-100 flex items-center justify-center gap-1 transition-all active:scale-[0.98] disabled:opacity-50 cursor-pointer"
      >
        <Sparkles
          className={`h-3 w-3 shrink-0 ${isResettingDefaults ? "animate-pulse text-amber-400" : ""}`}
          strokeWidth={1.8}
        />
        <span className="truncate">Smart Defaults</span>
      </button>

      <button
        type="button"
        onClick={onReload}
        disabled={disabled || isReloading}
        title="Reload config.json from disk"
        className="h-8 px-2.5 rounded-full bg-white/[0.045] hover:bg-white/[0.09] border border-white/[0.08] text-[10.5px] font-medium text-zinc-300 hover:text-zinc-100 flex items-center justify-center gap-1 transition-all active:scale-[0.98] disabled:opacity-50 cursor-pointer"
      >
        <RefreshCw
          className={`h-3 w-3 shrink-0 ${isReloading ? "animate-spin" : ""}`}
          strokeWidth={1.8}
        />
        <span>Reload</span>
      </button>

      <button
        type="button"
        onClick={onRestoreBalanced}
        disabled={disabled || isRestoringPower}
        title="Restore Windows Balanced power plan"
        className="h-8 px-2.5 rounded-full bg-white/[0.045] hover:bg-white/[0.09] border border-white/[0.08] text-[10.5px] font-medium text-zinc-300 hover:text-zinc-100 flex items-center justify-center gap-1 transition-all active:scale-[0.98] disabled:opacity-50 cursor-pointer"
      >
        <BatteryCharging
          className={`h-3.5 w-3.5 shrink-0 ${isRestoringPower ? "animate-pulse text-cyan-400" : ""}`}
          strokeWidth={1.8}
        />
        <span>Balanced</span>
      </button>
    </div>
  );
}
