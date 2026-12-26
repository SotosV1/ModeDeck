import { useEffect, useMemo, useState } from "react";
import {
  Camera,
  Check,
  ChevronLeft,
  RefreshCw,
  Search,
  Sparkles,
} from "lucide-react";
import { getAccentPalette } from "../lib/accent";
import type { InstalledApp, ModeConfig, RunningApp } from "../types";

interface ModeEditorProps {
  mode: ModeConfig;
  installedApps: InstalledApp[];
  runningApps: RunningApp[];
  isScanningInstalled: boolean;
  isScanningRunning: boolean;
  isCapturing: boolean;
  isSaving: boolean;
  onBack: () => void;
  onSave: (updated: ModeConfig) => void;
  onCaptureCurrent: () => void;
  onRefreshRunning: () => void;
}

type EditorTab = "open" | "close";

const POWER_OPTIONS = [
  { key: "high_performance", label: "High Perf" },
  { key: "balanced", label: "Balanced" },
  { key: "power_saver", label: "Saver" },
];

function normalizeLaunchKey(entry: string): string {
  const lower = entry.trim().toLowerCase();
  return lower.startsWith("shell:appsfolder\\")
    ? lower.slice("shell:appsfolder\\".length)
    : lower;
}

function toLaunchValue(appId: string): string {
  return appId.toLowerCase().startsWith("shell:appsfolder\\")
    ? appId
    : `shell:appsFolder\\${appId}`;
}

export function ModeEditor({
  mode,
  installedApps,
  runningApps,
  isScanningInstalled,
  isScanningRunning,
  isCapturing,
  isSaving,
  onBack,
  onSave,
  onCaptureCurrent,
  onRefreshRunning,
}: ModeEditorProps) {
  const palette = getAccentPalette(mode.accent);
  const [tab, setTab] = useState<EditorTab>("open");
  const [query, setQuery] = useState("");
  const [powerPlan, setPowerPlan] = useState(mode.power_plan);
  const [launchApps, setLaunchApps] = useState<string[]>(mode.launch_apps);
  const [killProcesses, setKillProcesses] = useState<string[]>(
    mode.kill_processes
  );

  // Sync draft state when capture updates the mode prop externally
  useEffect(() => {
    setPowerPlan(mode.power_plan);
    setLaunchApps(mode.launch_apps);
    setKillProcesses(mode.kill_processes);
  }, [mode.id, mode.power_plan, mode.launch_apps, mode.kill_processes]);

  const selectedLaunchSet = useMemo(
    () => new Set(launchApps.map(normalizeLaunchKey)),
    [launchApps]
  );

  const selectedKillSet = useMemo(
    () => new Set(killProcesses.map((p) => p.toLowerCase())),
    [killProcesses]
  );

  const toggleLaunchApp = (appId: string) => {
    const key = normalizeLaunchKey(appId);
    setLaunchApps((prev) => {
      const exists = prev.some((item) => normalizeLaunchKey(item) === key);
      if (exists) {
        return prev.filter((item) => normalizeLaunchKey(item) !== key);
      }
      return [...prev, toLaunchValue(appId)];
    });
  };

  const toggleKillProcess = (processName: string) => {
    const key = processName.toLowerCase();
    setKillProcesses((prev) => {
      const exists = prev.some((item) => item.toLowerCase() === key);
      if (exists) {
        return prev.filter((item) => item.toLowerCase() !== key);
      }
      return [...prev, processName];
    });
  };

  // Combine StartApps with any custom saved entries not in StartApps
  const mergedInstalled = useMemo(() => {
    const q = query.trim().toLowerCase();
    const knownKeys = new Set(
      installedApps.map((a) => normalizeLaunchKey(a.app_id))
    );
    const extras: InstalledApp[] = launchApps
      .filter((entry) => !knownKeys.has(normalizeLaunchKey(entry)))
      .map((entry) => {
        const clean = entry.replace(/^shell:appsFolder\\/i, "");
        const parts = clean.split(/[\\/]/);
        return {
          name: parts[parts.length - 1] || clean,
          app_id: clean,
        };
      });

    const combined = [...extras, ...installedApps];
    const filtered = q
      ? combined.filter(
          (a) =>
            a.name.toLowerCase().includes(q) ||
            a.app_id.toLowerCase().includes(q)
        )
      : combined;

    // Selected items pinned to top for quick review
    return [...filtered].sort((a, b) => {
      const aSel = selectedLaunchSet.has(normalizeLaunchKey(a.app_id)) ? 0 : 1;
      const bSel = selectedLaunchSet.has(normalizeLaunchKey(b.app_id)) ? 0 : 1;
      if (aSel !== bSel) return aSel - bSel;
      return a.name.toLowerCase().localeCompare(b.name.toLowerCase());
    });
  }, [installedApps, launchApps, query, selectedLaunchSet]);

  // Combine running user-facing apps with any saved kill_processes not currently open
  const mergedKillList = useMemo(() => {
    const q = query.trim().toLowerCase();
    const runningMap = new Map(
      runningApps.map((r) => [r.process_name.toLowerCase(), r])
    );

    const savedOnly: RunningApp[] = killProcesses
      .filter((proc) => !runningMap.has(proc.toLowerCase()))
      .map((proc) => ({
        process_name: proc,
        display_name: proc.replace(/\.exe$/i, ""),
        window_title: "Not currently running",
        exe_path: null,
        count: 0,
      }));

    const combined = [...runningApps, ...savedOnly];
    const filtered = q
      ? combined.filter(
          (r) =>
            r.display_name.toLowerCase().includes(q) ||
            r.process_name.toLowerCase().includes(q)
        )
      : combined;

    return [...filtered].sort((a, b) => {
      const aSel = selectedKillSet.has(a.process_name.toLowerCase()) ? 0 : 1;
      const bSel = selectedKillSet.has(b.process_name.toLowerCase()) ? 0 : 1;
      if (aSel !== bSel) return aSel - bSel;
      if (a.count > 0 && b.count === 0) return -1;
      if (a.count === 0 && b.count > 0) return 1;
      return a.display_name.toLowerCase().localeCompare(b.display_name.toLowerCase());
    });
  }, [runningApps, killProcesses, query, selectedKillSet]);

  const handleSave = () => {
    onSave({
      ...mode,
      power_plan: powerPlan,
      launch_apps: launchApps,
      kill_processes: killProcesses,
    });
  };

  return (
    <div className="flex-1 flex flex-col min-h-0 overflow-hidden">
      {/* Editor Top Bar */}
      <div className="flex items-center justify-between px-3.5 py-2.5 border-b border-white/[0.06]">
        <button
          type="button"
          onClick={onBack}
          className="h-7 px-2 -ml-1 rounded-lg flex items-center gap-1 text-[12px] font-medium text-zinc-300 hover:text-white hover:bg-white/[0.07] transition-colors cursor-pointer"
        >
          <ChevronLeft className="h-3.5 w-3.5" />
          <span className="truncate max-w-[140px]">{mode.name}</span>
        </button>

        <button
          type="button"
          onClick={handleSave}
          disabled={isSaving}
          className={`h-7 px-3 rounded-full text-[11px] font-semibold border transition-all cursor-pointer disabled:opacity-50 ${palette.badge} hover:brightness-110`}
        >
          {isSaving ? "Saving…" : "Save"}
        </button>
      </div>

      {/* Capture Current Setup + Power Plan */}
      <div className="px-3.5 pt-2.5 pb-2 space-y-2 border-b border-white/[0.05]">
        <button
          type="button"
          onClick={onCaptureCurrent}
          disabled={isCapturing}
          className="w-full h-8 rounded-[10px] bg-white/[0.05] hover:bg-white/[0.09] border border-white/[0.09] text-[11.5px] font-medium text-zinc-100 flex items-center justify-center gap-1.5 transition-all active:scale-[0.985] disabled:opacity-50 cursor-pointer"
        >
          {isCapturing ? (
            <RefreshCw className="h-3.5 w-3.5 animate-spin text-zinc-300" />
          ) : (
            <Camera className={`h-3.5 w-3.5 ${palette.text}`} />
          )}
          <span>
            {isCapturing ? "Capturing open apps…" : "Capture Current Setup"}
          </span>
        </button>

        <div className="flex items-center gap-1 p-0.5 rounded-lg bg-black/25 border border-white/[0.06]">
          {POWER_OPTIONS.map((opt) => {
            const active = powerPlan === opt.key;
            return (
              <button
                key={opt.key}
                type="button"
                onClick={() => setPowerPlan(opt.key)}
                className={`flex-1 h-6 rounded-md text-[10.5px] font-medium transition-all cursor-pointer ${
                  active
                    ? "bg-white/[0.12] text-white shadow-sm"
                    : "text-zinc-400 hover:text-zinc-200"
                }`}
              >
                {opt.label}
              </button>
            );
          })}
        </div>
      </div>

      {/* Segmented Tabs + Search */}
      <div className="px-3.5 pt-2 pb-1.5 space-y-1.5">
        <div className="flex items-center gap-1">
          <button
            type="button"
            onClick={() => {
              setTab("open");
              setQuery("");
            }}
            className={`flex-1 h-7 rounded-lg text-[11px] font-medium border transition-all cursor-pointer tabular-nums ${
              tab === "open"
                ? `${palette.activeBg} ${palette.activeBorder} text-white`
                : "bg-white/[0.02] border-white/[0.06] text-zinc-400 hover:text-zinc-200"
            }`}
          >
            Open ({launchApps.length})
          </button>
          <button
            type="button"
            onClick={() => {
              setTab("close");
              setQuery("");
            }}
            className={`flex-1 h-7 rounded-lg text-[11px] font-medium border transition-all cursor-pointer tabular-nums ${
              tab === "close"
                ? `${palette.activeBg} ${palette.activeBorder} text-white`
                : "bg-white/[0.02] border-white/[0.06] text-zinc-400 hover:text-zinc-200"
            }`}
          >
            Close ({killProcesses.length})
          </button>
        </div>

        <div className="relative flex items-center gap-1.5">
          <div className="relative flex-1">
            <Search className="h-3 w-3 text-zinc-500 absolute left-2.5 top-1/2 -translate-y-1/2 pointer-events-none" />
            <input
              type="text"
              value={query}
              onChange={(e) => setQuery(e.target.value)}
              placeholder={
                tab === "open"
                  ? "Search installed apps…"
                  : "Filter running apps…"
              }
              className="w-full h-7 pl-7 pr-2.5 rounded-lg bg-black/30 border border-white/[0.08] text-[11.5px] text-zinc-100 placeholder:text-zinc-500 focus:outline-none focus:border-white/25"
            />
          </div>
          {tab === "close" && (
            <button
              type="button"
              onClick={onRefreshRunning}
              disabled={isScanningRunning}
              title="Re-scan running apps"
              className="h-7 w-7 shrink-0 rounded-lg bg-white/[0.04] hover:bg-white/[0.09] border border-white/[0.08] flex items-center justify-center text-zinc-400 hover:text-zinc-100 transition-colors cursor-pointer disabled:opacity-50"
            >
              <RefreshCw
                className={`h-3 w-3 ${isScanningRunning ? "animate-spin" : ""}`}
              />
            </button>
          )}
        </div>
      </div>

      {/* Scrollable Checklist */}
      <div className="flex-1 overflow-y-auto px-3.5 pb-2 space-y-1">
        {tab === "open" ? (
          isScanningInstalled && installedApps.length === 0 ? (
            <div className="h-full flex flex-col items-center justify-center gap-1.5 text-zinc-500 text-[11px]">
              <Sparkles className="h-4 w-4 animate-pulse" />
              <span>Scanning installed apps…</span>
            </div>
          ) : mergedInstalled.length === 0 ? (
            <div className="h-full flex items-center justify-center text-zinc-500 text-[11px]">
              No matching apps found
            </div>
          ) : (
            mergedInstalled.map((app) => {
              const checked = selectedLaunchSet.has(
                normalizeLaunchKey(app.app_id)
              );
              return (
                <button
                  key={app.app_id}
                  type="button"
                  onClick={() => toggleLaunchApp(app.app_id)}
                  className={`w-full flex items-center gap-2.5 px-2.5 py-1.5 rounded-lg border text-left transition-all cursor-pointer ${
                    checked
                      ? `${palette.activeBg} ${palette.activeBorder} text-white`
                      : "bg-white/[0.02] border-transparent hover:bg-white/[0.05] text-zinc-300"
                  }`}
                >
                  <span
                    className={`h-4 w-4 rounded-[5px] flex items-center justify-center shrink-0 border transition-colors ${
                      checked
                        ? `${palette.badge}`
                        : "border-white/20 bg-black/20"
                    }`}
                  >
                    {checked && <Check className="h-2.5 w-2.5" strokeWidth={2.75} />}
                  </span>
                  <span className="text-[11.5px] font-medium truncate flex-1">
                    {app.name}
                  </span>
                </button>
              );
            })
          )
        ) : isScanningRunning && runningApps.length === 0 ? (
          <div className="h-full flex flex-col items-center justify-center gap-1.5 text-zinc-500 text-[11px]">
            <RefreshCw className="h-4 w-4 animate-spin" />
            <span>Scanning open desktop apps…</span>
          </div>
        ) : mergedKillList.length === 0 ? (
          <div className="h-full flex items-center justify-center text-zinc-500 text-[11px]">
            No desktop apps detected
          </div>
        ) : (
          mergedKillList.map((proc) => {
            const checked = selectedKillSet.has(
              proc.process_name.toLowerCase()
            );
            return (
              <button
                key={proc.process_name}
                type="button"
                onClick={() => toggleKillProcess(proc.process_name)}
                className={`w-full flex items-center gap-2.5 px-2.5 py-1.5 rounded-lg border text-left transition-all cursor-pointer ${
                  checked
                    ? `${palette.activeBg} ${palette.activeBorder} text-white`
                    : "bg-white/[0.02] border-transparent hover:bg-white/[0.05] text-zinc-300"
                }`}
              >
                <span
                  className={`h-4 w-4 rounded-[5px] flex items-center justify-center shrink-0 border transition-colors ${
                    checked
                      ? `${palette.badge}`
                      : "border-white/20 bg-black/20"
                  }`}
                >
                  {checked && <Check className="h-2.5 w-2.5" strokeWidth={2.75} />}
                </span>
                <div className="min-w-0 flex-1">
                  <div className="flex items-center justify-between gap-2">
                    <span className="text-[11.5px] font-medium truncate">
                      {proc.display_name}
                    </span>
                    {proc.count > 0 && (
                      <span className="text-[9.5px] text-emerald-400/80 shrink-0 tabular-nums">
                        open{proc.count > 1 ? ` ×${proc.count}` : ""}
                      </span>
                    )}
                  </div>
                  <div className="text-[9.5px] text-zinc-500 truncate">
                    {proc.process_name}
                  </div>
                </div>
              </button>
            );
          })
        )}
      </div>
    </div>
  );
}
