import { AnimatePresence, motion } from "framer-motion";
import { AlertCircle } from "lucide-react";

export interface StatusMessage {
  key: string;
  text: string;
  warnings?: string[];
  tone?: "neutral" | "error";
}

interface StatusFooterProps {
  status: StatusMessage;
}

export function StatusFooter({ status }: StatusFooterProps) {
  const hasWarnings = Boolean(status.warnings && status.warnings.length > 0);
  const tooltip = hasWarnings ? status.warnings!.join("\n") : status.text;

  return (
    <footer
      className="px-4 py-2.5 border-t border-white/[0.06] bg-black/20 flex items-center gap-2 min-h-[36px]"
      title={tooltip}
    >
      <AnimatePresence mode="wait">
        <motion.div
          key={status.key}
          initial={{ opacity: 0, y: 3 }}
          animate={{ opacity: 1, y: 0 }}
          exit={{ opacity: 0, y: -3 }}
          transition={{ duration: 0.16, ease: "easeOut" }}
          className="flex items-center gap-1.5 w-full min-w-0"
        >
          {(hasWarnings || status.tone === "error") && (
            <AlertCircle
              className={`h-3 w-3 shrink-0 ${
                status.tone === "error" ? "text-rose-400" : "text-amber-400"
              }`}
              strokeWidth={2}
            />
          )}
          <span
            className={`text-[10.5px] leading-none truncate tabular-nums ${
              status.tone === "error" ? "text-rose-300" : "text-zinc-400"
            }`}
          >
            {status.text}
          </span>
        </motion.div>
      </AnimatePresence>
    </footer>
  );
}
