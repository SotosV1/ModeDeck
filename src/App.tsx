import { useCallback, useEffect, useMemo, useState } from "react";
import { Header } from "./components/Header";
import { ModeCard } from "./components/ModeCard";
import { ModeEditor } from "./components/ModeEditor";
import { QuickActions } from "./components/QuickActions";
import { StatusFooter, type StatusMessage } from "./components/StatusFooter";
import { getAccentPalette } from "./lib/accent";
import {
  applyMode,
  captureCurrentSetup,
  fetchConfig,
  fetchInstalledApps,
  fetchLastReport,
  fetchRunningApps,
  hideWindow,
  isTauriRuntime,
  onConfigReloaded,
  onModeSwitched,
  onPowerRestored,
  openConfigFile,
  reloadConfigFromDisk,
  resetToSmartDefaults,
  restoreBalancedPower,
  saveAppConfig,
  setEditingSettings,
} from "./lib/tauri";
import type {
  AppConfig,
  InstalledApp,
  ModeConfig,
  PowerRestoreReport,
  RunningApp,
  SwitchReport,
} from "./types";

function formatReport(report: SwitchReport): StatusMessage {
  const powerShort = report.power_plan_changed
    ? report.power_plan_target.replace("High Performance", "High Perf")
    : "unchanged";
  return {
    key: `switch-${report.timestamp_ms}`,
    text: `Closed ${report.processes_closed} · Power: ${powerShort} · Launched ${report.apps_launched} · ${report.duration_ms}ms`,
    warnings: report.warnings,
    tone: "neutral",
  };
}

function formatPowerRestore(report: PowerRestoreReport): StatusMessage {
  const label = report.power_plan_changed
    ? "Balanced restored"
    : "Already Balanced";
  return {
    key: `power-${report.timestamp_ms}`,
    text: `${label} · ${report.duration_ms}ms`,
    warnings: report.warnings,
    tone: "neutral",
  };
}

export default function App() {
  const [config, setConfig] = useState<AppConfig | null>(null);
  const [editingModeId, setEditingModeId] = useState<string | null>(null);
  const [installedApps, setInstalledApps] = useState<InstalledApp[]>([]);
  const [runningApps, setRunningApps] = useState<RunningApp[]>([]);
  const [isScanningInstalled, setIsScanningInstalled] = useState(false);
  const [isScanningRunning, setIsScanningRunning] = useState(false);
  const [isCapturing, setIsCapturing] = useState(false);
  const [isSaving, setIsSaving] = useState(false);
  const [loadingModeId, setLoadingModeId] = useState<string | null>(null);
  const [isReloading, setIsReloading] = useState(false);
  const [isRestoringPower, setIsRestoringPower] = useState(false);
  const [isResettingDefaults, setIsResettingDefaults] = useState(false);
  const [status, setStatus] = useState<StatusMessage>({
    key: "ready",
    text: "Ready · Select an environment",
    tone: "neutral",
  });

  const activeMode = useMemo(
    () => config?.modes.find((m) => m.id === config.active_mode) ?? null,
    [config]
  );

  const editingMode = useMemo(
    () => config?.modes.find((m) => m.id === editingModeId) ?? null,
    [config, editingModeId]
  );

  const activeAccent = useMemo(
    () => (activeMode ? getAccentPalette(activeMode.accent) : null),
    [activeMode]
  );

  useEffect(() => {
    if (!isTauriRuntime()) {
      setStatus({
        key: "no-tauri",
        text: "Run via Tauri desktop shell for OS control",
        tone: "error",
      });
      return;
    }

    let mounted = true;
    const unlisteners: Array<() => void> = [];

    (async () => {
      try {
        const [loadedCfg, lastReport] = await Promise.all([
          fetchConfig(),
          fetchLastReport(),
        ]);
        if (!mounted) return;
        setConfig(loadedCfg);
        if (lastReport) {
          setStatus(formatReport(lastReport));
        }
      } catch (err) {
        if (!mounted) return;
        setStatus({
          key: `init-err-${Date.now()}`,
          text: String(err),
          tone: "error",
        });
      }

      const u1 = await onModeSwitched((report) => {
        if (!mounted) return;
        setConfig((prev) =>
          prev ? { ...prev, active_mode: report.mode_id } : prev
        );
        setStatus(formatReport(report));
      });
      const u2 = await onConfigReloaded((cfg) => {
        if (!mounted) return;
        setConfig(cfg);
      });
      const u3 = await onPowerRestored((report) => {
        if (!mounted) return;
        setStatus(formatPowerRestore(report));
      });

      unlisteners.push(u1, u2, u3);
    })();

    return () => {
      mounted = false;
      unlisteners.forEach((fn) => fn());
    };
  }, []);

  const refreshRunningApps = useCallback(async () => {
    if (!isTauriRuntime()) return;
    setIsScanningRunning(true);
    try {
      const list = await fetchRunningApps();
      setRunningApps(list);
    } finally {
      setIsScanningRunning(false);
    }
  }, []);

  const handleOpenEditor = useCallback(
    async (modeId: string) => {
      if (!isTauriRuntime()) return;
      setEditingModeId(modeId);
      await setEditingSettings(true);

      // Scan installed apps once (or if empty) + fresh scan of running apps
      if (installedApps.length === 0) {
        setIsScanningInstalled(true);
        fetchInstalledApps()
          .then((list) => setInstalledApps(list))
          .finally(() => setIsScanningInstalled(false));
      }
      void refreshRunningApps();
    },
    [installedApps.length, refreshRunningApps]
  );

  const handleCloseEditor = useCallback(() => {
    setEditingModeId(null);
    if (isTauriRuntime()) {
      void setEditingSettings(false);
    }
  }, []);

  const handleSaveMode = useCallback(
    async (updatedMode: ModeConfig) => {
      if (!config || !isTauriRuntime()) return;
      setIsSaving(true);
      try {
        const nextCfg: AppConfig = {
          ...config,
          modes: config.modes.map((m) =>
            m.id === updatedMode.id ? updatedMode : m
          ),
        };
        const saved = await saveAppConfig(nextCfg);
        setConfig(saved);
        setEditingModeId(null);
        void setEditingSettings(false);
        setStatus({
          key: `saved-${Date.now()}`,
          text: `Saved ${updatedMode.name} · ${updatedMode.launch_apps.length} open · ${updatedMode.kill_processes.length} close`,
          tone: "neutral",
        });
      } catch (err) {
        setStatus({
          key: `save-err-${Date.now()}`,
          text: `Save failed: ${String(err)}`,
          tone: "error",
        });
      } finally {
        setIsSaving(false);
      }
    },
    [config]
  );

  const handleCaptureCurrent = useCallback(async () => {
    if (!editingModeId || !isTauriRuntime() || isCapturing) return;
    setIsCapturing(true);
    try {
      const updatedCfg = await captureCurrentSetup(editingModeId);
      setConfig(updatedCfg);
      const updatedMode = updatedCfg.modes.find((m) => m.id === editingModeId);
      void refreshRunningApps();
      setStatus({
        key: `capture-${Date.now()}`,
        text: `Captured ${updatedMode?.launch_apps.length ?? 0} open apps + ${
          updatedMode?.power_plan.replace("_", " ") ?? "power plan"
        }`,
        tone: "neutral",
      });
    } catch (err) {
      setStatus({
        key: `capture-err-${Date.now()}`,
        text: `Capture failed: ${String(err)}`,
        tone: "error",
      });
    } finally {
      setIsCapturing(false);
    }
  }, [editingModeId, isCapturing, refreshRunningApps]);

  const handleSelectMode = useCallback(
    async (modeId: string) => {
      if (!isTauriRuntime() || loadingModeId) return;
      setLoadingModeId(modeId);
      try {
        const report = await applyMode(modeId);
        setConfig((prev) =>
          prev ? { ...prev, active_mode: report.mode_id } : prev
        );
        setStatus(formatReport(report));
      } catch (err) {
        setStatus({
          key: `err-${Date.now()}`,
          text: `Switch failed: ${String(err)}`,
          tone: "error",
        });
      } finally {
        setLoadingModeId(null);
      }
    },
    [loadingModeId]
  );

  const handleReload = useCallback(async () => {
    if (!isTauriRuntime() || isReloading) return;
    setIsReloading(true);
    try {
      const cfg = await reloadConfigFromDisk();
      setConfig(cfg);
      setStatus({
        key: `reloaded-${Date.now()}`,
        text: `Config reloaded · ${cfg.modes.length} modes`,
        tone: "neutral",
      });
    } catch (err) {
      setStatus({
        key: `reload-err-${Date.now()}`,
        text: `Reload failed: ${String(err)}`,
        tone: "error",
      });
    } finally {
      setIsReloading(false);
    }
  }, [isReloading]);

  const handleRestoreBalanced = useCallback(async () => {
    if (!isTauriRuntime() || isRestoringPower) return;
    setIsRestoringPower(true);
    try {
      const report = await restoreBalancedPower();
      setStatus(formatPowerRestore(report));
    } catch (err) {
      setStatus({
        key: `power-err-${Date.now()}`,
        text: `Power restore failed: ${String(err)}`,
        tone: "error",
      });
    } finally {
      setIsRestoringPower(false);
    }
  }, [isRestoringPower]);

  const handleResetDefaults = useCallback(async () => {
    if (!isTauriRuntime() || isResettingDefaults) return;
    setIsResettingDefaults(true);
    try {
      const cfg = await resetToSmartDefaults();
      setConfig(cfg);
      const totalOpen = cfg.modes.reduce((s, m) => s + m.launch_apps.length, 0);
      setStatus({
        key: `defaults-${Date.now()}`,
        text: `Smart defaults applied · ${totalOpen} apps matched`,
        tone: "neutral",
      });
    } catch (err) {
      setStatus({
        key: `defaults-err-${Date.now()}`,
        text: `Reset failed: ${String(err)}`,
        tone: "error",
      });
    } finally {
      setIsResettingDefaults(false);
    }
  }, [isResettingDefaults]);

  const handleOpenConfig = useCallback(async () => {
    if (!isTauriRuntime()) return;
    try {
      await setEditingSettings(true);
      await openConfigFile();
      setStatus({
        key: `opened-${Date.now()}`,
        text: "Opened config.json in default editor",
        tone: "neutral",
      });
      setTimeout(() => {
        if (!editingModeId) {
          void setEditingSettings(false);
        }
      }, 2000);
    } catch (err) {
      if (!editingModeId) {
        void setEditingSettings(false);
      }
      setStatus({
        key: `open-err-${Date.now()}`,
        text: `Could not open config: ${String(err)}`,
        tone: "error",
      });
    }
  }, [editingModeId]);

  const handleHide = useCallback(() => {
    if (!isTauriRuntime()) return;
    setEditingModeId(null);
    void setEditingSettings(false);
    void hideWindow();
  }, []);

  const isBusy = Boolean(loadingModeId);

  return (
    <main className="glass-shell w-[340px] h-[480px] rounded-[20px] flex flex-col overflow-hidden text-zinc-100">
      <Header
        activeAccent={activeAccent}
        activeModeName={activeMode?.name ?? null}
        hotkey={config?.hotkey ?? "Ctrl+Shift+M"}
        onOpenConfig={handleOpenConfig}
        onHide={handleHide}
      />

      {editingMode ? (
        <ModeEditor
          mode={editingMode}
          installedApps={installedApps}
          runningApps={runningApps}
          isScanningInstalled={isScanningInstalled}
          isScanningRunning={isScanningRunning}
          isCapturing={isCapturing}
          isSaving={isSaving}
          onBack={handleCloseEditor}
          onSave={handleSaveMode}
          onCaptureCurrent={handleCaptureCurrent}
          onRefreshRunning={refreshRunningApps}
        />
      ) : (
        <>
          <section
            aria-label="Environments"
            className="flex-1 flex flex-col justify-center gap-2.5 px-4 py-3 overflow-y-auto"
          >
            {config ? (
              config.modes.map((mode) => (
                <ModeCard
                  key={mode.id}
                  mode={mode}
                  isActive={config.active_mode === mode.id}
                  isLoading={loadingModeId === mode.id}
                  isDisabled={isBusy}
                  onSelect={handleSelectMode}
                  onEdit={handleOpenEditor}
                />
              ))
            ) : (
              <div className="flex flex-col gap-2.5">
                {[0, 1, 2].map((i) => (
                  <div
                    key={i}
                    className="h-[88px] rounded-[14px] bg-white/[0.03] border border-white/[0.06] animate-pulse"
                  />
                ))}
              </div>
            )}
          </section>

          <QuickActions
            isReloading={isReloading}
            isRestoringPower={isRestoringPower}
            isResettingDefaults={isResettingDefaults}
            disabled={isBusy}
            onReload={handleReload}
            onRestoreBalanced={handleRestoreBalanced}
            onResetDefaults={handleResetDefaults}
          />
        </>
      )}

      <StatusFooter status={status} />
    </main>
  );
}
