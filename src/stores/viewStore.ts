import { useEffect, useState } from "react";
import type { ViewMode } from "../types";

const KEY = "lan-explorer:view-mode";

/** Mode d'affichage (grille / liste) mémorisé entre deux lancements. */
export function useViewMode(): [ViewMode, (mode: ViewMode) => void] {
  const [mode, setMode] = useState<ViewMode>(() => {
    try {
      return localStorage.getItem(KEY) === "list" ? "list" : "grid";
    } catch {
      return "grid";
    }
  });

  useEffect(() => {
    try {
      localStorage.setItem(KEY, mode);
    } catch {
      /* stockage indisponible : on ignore */
    }
  }, [mode]);

  return [mode, setMode];
}
