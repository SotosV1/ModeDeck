export interface AccentPalette {
  dot: string;
  text: string;
  iconBg: string;
  activeBorder: string;
  activeBg: string;
  activeGlow: string;
  badge: string;
  spinner: string;
}

const EMERALD: AccentPalette = {
  dot: "bg-emerald-400 shadow-[0_0_8px_rgba(52,211,153,0.75)]",
  text: "text-emerald-400",
  iconBg: "bg-emerald-500/15 text-emerald-400 ring-1 ring-emerald-400/25",
  activeBorder: "border-emerald-400/40",
  activeBg: "bg-emerald-500/[0.08]",
  activeGlow: "shadow-[inset_0_1px_0_0_rgba(52,211,153,0.18),0_0_24px_-12px_rgba(16,185,129,0.55)]",
  badge: "bg-emerald-500/15 text-emerald-300 border-emerald-400/25",
  spinner: "border-emerald-400/30 border-t-emerald-400",
};

const CYAN: AccentPalette = {
  dot: "bg-cyan-400 shadow-[0_0_8px_rgba(34,211,238,0.75)]",
  text: "text-cyan-400",
  iconBg: "bg-cyan-500/15 text-cyan-400 ring-1 ring-cyan-400/25",
  activeBorder: "border-cyan-400/40",
  activeBg: "bg-cyan-500/[0.08]",
  activeGlow: "shadow-[inset_0_1px_0_0_rgba(34,211,238,0.18),0_0_24px_-12px_rgba(6,182,212,0.55)]",
  badge: "bg-cyan-500/15 text-cyan-300 border-cyan-400/25",
  spinner: "border-cyan-400/30 border-t-cyan-400",
};

const AMBER: AccentPalette = {
  dot: "bg-amber-400 shadow-[0_0_8px_rgba(251,191,36,0.75)]",
  text: "text-amber-400",
  iconBg: "bg-amber-500/15 text-amber-400 ring-1 ring-amber-400/25",
  activeBorder: "border-amber-400/40",
  activeBg: "bg-amber-500/[0.08]",
  activeGlow: "shadow-[inset_0_1px_0_0_rgba(251,191,36,0.18),0_0_24px_-12px_rgba(245,158,11,0.55)]",
  badge: "bg-amber-500/15 text-amber-300 border-amber-400/25",
  spinner: "border-amber-400/30 border-t-amber-400",
};

export function getAccentPalette(accent: string): AccentPalette {
  const key = accent.trim().toLowerCase();
  if (key.includes("emerald") || key.includes("green") || key === "gaming") {
    return EMERALD;
  }
  if (key.includes("amber") || key.includes("orange") || key.includes("yellow") || key === "chill") {
    return AMBER;
  }
  return CYAN;
}
